use super::*;

fn service(pool: &sqlx::PgPool) -> ProductionMapService {
    ProductionMapService::new(
        Arc::new(PostgresProductionMapStore::new(pool.clone())),
        Arc::new(CanonicalServiceApparatusResolver::new(
            postgres::canonical_apparatus_service(pool.clone()),
        )),
    )
}

// Each router has its own mutation guard. Only the database coordinates writers.
async fn burst(
    clients: &[(Router, String)],
    tokens: &[String],
    input: &Value,
    slots: &[usize],
) -> Vec<(StatusCode, Value)> {
    let mut tasks = tokio::task::JoinSet::new();
    let gate = Arc::new(tokio::sync::Barrier::new(slots.len()));
    for (i, slot) in slots.iter().enumerate() {
        let (router, epoch) = clients[i % clients.len()].clone();
        let token = tokens[i % tokens.len()].clone();
        let mut body = input.clone();
        body["rezka_record_frame_index"] = json!(slot);
        body["rezka_expected_epoch"] = json!(epoch);
        let barrier = gate.clone();
        tasks.spawn(async move {
            barrier.wait().await;
            call(&router, &token, "queue-action", body).await
        });
    }
    let mut replies = Vec::new();
    while let Some(r) = tasks.join_next().await {
        replies.push(r.unwrap());
    }
    replies
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires isolated REACTIVATION_TEST_DATABASE_URL"]
async fn parallel_rezka_cards_and_retries() {
    cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", |pool| {
        scenario(pool, false)
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires isolated REACTIVATION_TEST_DATABASE_URL"]
async fn same_rezka_card_race() {
    cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", |pool| {
        scenario(pool, true)
    })
    .await;
}

async fn scenario(pool: sqlx::PgPool, same_slot: bool) {
    let order = "zakaz-ten-identical";
    let store = PostgresProductionMapStore::new(pool.clone());
    let svc = service(&pool);
    svc.upsert_map(serde_json::from_value(json!({
 "id":order,"product_code":"REZKA","title":"Ten cards","order_number":"0001","nodes":[
 {"id":"start","kind":"start","title":"Start"},{"id":"cut","kind":"apparatus","title":"Cut","apparatus_id":CUT,"rezka_kadr_count":10},{"id":"end","kind":"end","title":"End"}],
 "edges":[{"from":"start","to":"cut"},{"from":"cut","to":"end"}]})).unwrap()).await.unwrap();
    store
        .put_apparatus_sequence(CUT, vec![order.into()])
        .await
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::from_env().unwrap();
    cfg.session_store_path = dir.path().join("sessions");
    cfg.profile_store_path = dir.path().join("profiles");
    cfg.push_token_store_path = dir.path().join("push");
    let mut state = AppState::verification(cfg);
    state.apparatus = postgres::canonical_apparatus_service(pool.clone());
    state.production_maps = svc.clone();
    let master = "cut-master";
    state
        .admin
        .upsert_role_assignment(RoleAssignmentUpsert {
            principal_role: PrincipalRole::RezkaMaster,
            principal_ref: master.into(),
            role_id: "rezka_master".into(),
            assigned_apparatus: vec![CUT.into()],
            assigned_item_groups: vec![],
        })
        .await
        .unwrap();
    let master_token = state
        .sessions
        .create(Principal {
            role: PrincipalRole::RezkaMaster,
            ref_: master.into(),
            display_name: master.into(),
            legal_name: String::new(),
            avatar_url: String::new(),
            phone: String::new(),
        })
        .await
        .unwrap();
    let tokens = [worker(&state, "operator", CUT).await, master_token];
    let router = build_router(state.clone());
    let (code, started) = call(
        &router,
        &tokens[0],
        "queue-action",
        json!({"order_id":order,"apparatus":CUT,"action":"start"}),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{started}");
    let input = json!({"apparatus":CUT,"order_id":order,"action":"roll_complete",
 "rezka_output_cycle":started["session"]["session_id"],"rezka_record_frame_index":1,
 "rezka_expected_epoch":svc.snapshot_epoch(),"rezka_expected_kadr_counts":vec![1;10],
 "rezka_frames":[{"produced_qty":25.0,"gross_qty":2.5,"bobina_kg":0.5,"diameter":45.0}],
 "uom":"m","print_transport":"offline","printer":"zebra"});
    let runtime = sqlx::PgPool::connect_with(
        pool.connect_options()
            .as_ref()
            .clone()
            .username("mini_rs_erp"),
    )
    .await
    .unwrap();
    let clients: Vec<_> = (0..10)
        .map(|_| {
            let mut state = state.clone();
            state.production_maps = service(&runtime);
            let epoch = state.production_maps.snapshot_epoch().to_string();
            (build_router(state), epoch)
        })
        .collect();
    let before = cross_role_db::execution_rows(&pool, order).await;
    let slots = if same_slot {
        [1; 10]
    } else {
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
    };
    let expected = if same_slot { 1 } else { 10 };
    let results = burst(&clients, &tokens, &input, &slots).await;
    let mut ids = std::collections::HashSet::new();
    let mut qrs = std::collections::HashSet::new();
    for (code, r) in &results {
        assert_eq!(*code, StatusCode::OK, "{r}");
        if r["rezka_frame_result"] == "already_saved" {
            assert!(
                same_slot
                    && r["progress_event"].is_null()
                    && r["progress_batch"].is_null()
                    && r["print"].is_null()
            );
            continue;
        }
        assert_eq!(r["rezka_frame_result"], "created");
        assert_eq!(r["progress_batch"]["produced_qty"], 25.0);
        assert!(ids.insert(r["progress_batch"]["batch_id"].as_str().unwrap()));
        assert!(qrs.insert(r["progress_batch"]["qr_payload"].as_str().unwrap()));
        assert!(r["print"].is_object(), "{r}");
    }
    assert_eq!(ids.len(), expected);
    assert_eq!(qrs.len(), expected);
    let rows = || cross_role_db::execution_rows(&pool, order);
    let saved = rows().await;
    for k in ["history", "actions", "batches"] {
        assert_eq!(
            saved[k].as_array().unwrap().len(),
            before[k].as_array().map_or(0, Vec::len) + expected,
            "{k}"
        );
    }
    let session = store
        .active_order_run_session(CUT, order)
        .await
        .unwrap()
        .unwrap();
    let report = session.payload_json["rezka_output_report"]
        .as_array()
        .unwrap();
    assert_eq!(report.len(), expected);
    for i in 1..=expected {
        assert!(report.iter().any(|s| s["frame_index"] == i));
    }
    if !same_slot {
        for role in ["aparatchi", "rezka_master"] {
            assert_eq!(
                report
                    .iter()
                    .filter(|slot| results
                        .iter()
                        .any(|(_, r)| r["progress_batch"]["batch_id"] == slot["batch_id"]
                            && r["progress_batch"]["worker_role"] == role))
                    .count(),
                5
            );
        }
    }
    let pause = svc.queue_action_controls().await.unwrap()[CUT][order]
        .temporary_pause
        .clone()
        .unwrap();
    let rev = svc.snapshot_revision();
    let mut bad = input.clone();
    bad["rezka_frames"][0]["gross_qty"] = json!(8.0);
    let (code, error) = call(&router, &tokens[1], "queue-action", bad).await;
    assert_eq!(code, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"], "rezka_output_cycle_conflict");
    assert!(saved == rows().await);
    for (code, r) in burst(&clients, &tokens, &input, &[1; 100]).await {
        assert_eq!(code, StatusCode::OK, "{r}");
        assert!(
            r["print"].is_null() && r["progress_batch"].is_null() && r["progress_event"].is_null()
        );
        assert_eq!(r["rezka_frame_result"], "already_saved");
        assert_eq!(r["session"]["worker_ref"], session.worker_ref);
        assert_eq!(r["session"]["payload_json"], session.payload_json);
    }
    assert!(saved == rows().await, "retry changed production records");

    let (code, replay) = call(&router, &tokens[0], "queue-action", input.clone()).await;
    assert_eq!(code, StatusCode::OK, "{replay}");
    assert_eq!(svc.snapshot_revision(), rev);
    let owner = if session.worker_ref == "operator" {
        0
    } else {
        1
    };
    let (code, response) = call(
        &router,
        &tokens[owner],
        "temporary-pause",
        json!({"order_id":order,"apparatus":CUT,"session_id":pause.session_id,"token":pause.token}),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{response}");
    let paused = rows().await;
    let (code, _) = call(&router, &tokens[0], "queue-action", input).await;
    assert!(code.is_client_error());
    assert!(paused == rows().await);
    runtime.close().await;
}
