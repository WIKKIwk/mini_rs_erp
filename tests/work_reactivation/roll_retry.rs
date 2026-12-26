use super::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires isolated REACTIVATION_TEST_DATABASE_URL"]
async fn roll_output_retry_after_handoff() {
    cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", |pool| async move {
        for station in [PRESS, LAM, CUT] {
            exercise(pool.clone(), station, QueueDiscipline::FreePick).await;
        }
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires isolated REACTIVATION_TEST_DATABASE_URL"]
async fn roll_output_retry_strict_queue() {
    cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", |pool| async move {
        for station in [PRESS, LAM, CUT] {
            exercise(pool.clone(), station, QueueDiscipline::StrictSequence).await;
        }
    })
    .await;
}

async fn exercise(pool: sqlx::PgPool, station: &str, queue: QueueDiscipline) {
    let cat = postgres::canonical_apparatus_service(pool.clone());
    let id = ApparatusId::new(station).unwrap();
    let current = cat.current_configuration(&id).await.unwrap().unwrap();
    cat.patch(
        id,
        current.runtime.source_revision,
        CanonicalApparatusPatch {
            policies: Some(ApparatusOperationalPolicies {
                queue,
                material: MaterialExecutionPolicy::NotRequired {
                    item_group_ids: vec![],
                },
                tooling: ToolingExecutionPolicy::NotRequired,
                worker_material_assignment_allowed: false,
            }),
            ..Default::default()
        },
        CanonicalCommandMetadata::new("test", format!("output-{station}")),
    )
    .await
    .unwrap();
    let order = format!("zakaz-output-{}", station.replace(':', "-"));
    let store = PostgresProductionMapStore::new(pool.clone());
    let service = || {
        ProductionMapService::new(
            Arc::new(store.clone()),
            Arc::new(CanonicalServiceApparatusResolver::new(
                postgres::canonical_apparatus_service(pool.clone()),
            )),
        )
    };
    let svc = service();
    let number = match station {
        PRESS => "2112",
        LAM => "2113",
        _ => "2114",
    };
    svc.upsert_map(serde_json::from_value(json!({
        "id":order,"title":"Roll","order_number":number,"product_code":"TEST",
        "nodes":[
            {"id":"start","title":"Start","kind":"start"},
            {"id":"work","title":"Test","kind":"apparatus","apparatus_id":station,"rezka_kadr_count":1},
            {"id":"end","kind":"end","title":"End"}
        ],
        "edges":[{"from":"start","to":"work"},{"from":"work","to":"end"}]
    })).unwrap()).await.unwrap();
    store
        .put_apparatus_sequence(station, vec![order.clone()])
        .await
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::from_env().unwrap();
    cfg.session_store_path = dir.path().join("sessions");
    cfg.profile_store_path = dir.path().join("profiles");
    cfg.push_token_store_path = dir.path().join("push");
    let mut state = AppState::verification(cfg);
    state.apparatus = cat;
    state.production_maps = svc.clone();
    let a = worker(&state, "ali", station).await;
    let b = worker(&state, "vali", station).await;
    let router = build_router(state.clone());
    let action = |name: &str| json!({"apparatus":station,"order_id":order,"action":name,"include_control":true});
    let (status, start) = call(&router, &a, "queue-action", action("start")).await;
    assert_eq!(status, StatusCode::OK, "{start}");
    let cycle = || async {
        let controls = svc.queue_action_controls().await.unwrap();
        json!(controls[station][&order])["roll_cycle_id"].clone()
    };
    let mut req = action("pause");
    req["roll_cycle_id"] = start["control_state"]["control"]["roll_cycle_id"].clone();
    assert_eq!(req["roll_cycle_id"], cycle().await, "{start}");
    req["operation_id"] = json!("roll-test-1");
    req["produced_qty"] = json!(25.0);
    req["finished_goods_meter"] = json!(25.0);
    req["finished_goods_kg"] = json!(2.5);
    req["bobina_kg"] = json!(0.5);
    req["printer"] = json!("zebra");
    req["print_transport"] = json!("offline");
    req["uom"] = json!("m");
    if station == CUT {
        req["gross_qty"] = json!(2.5);
        req["diameter"] = json!(45.0);
    }
    // Reject a late batch write after the event INSERT. The operation ID
    // must remain retryable, with neither receipt nor output committed.
    let started = cross_role_db::execution_rows(&pool, &order).await;
    sqlx::query("ALTER TABLE mini_progress_batches ADD CONSTRAINT simulate_failed_roll CHECK (false) NOT VALID")
        .execute(&pool).await.unwrap();
    let (failure, _) = call(&router, &a, "queue-action", req.clone()).await;
    assert!(!failure.is_success());
    sqlx::query("ALTER TABLE mini_progress_batches DROP CONSTRAINT simulate_failed_roll")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(started, cross_role_db::execution_rows(&pool, &order).await);
    let (code, first) = call(&router, &a, "queue-action", req.clone()).await;
    assert_eq!(code, StatusCode::OK, "{first}");
    let (code, resumed) = call(&router, &b, "queue-action", action("resume")).await;
    assert_eq!(code, StatusCode::OK, "{resumed}");
    let before = cross_role_db::execution_rows(&pool, &order).await;
    state.production_maps = service();
    let other = build_router(state.clone());
    let (code, replay) = call(&other, &a, "queue-action", req.clone()).await;
    assert_eq!(code, StatusCode::OK, "{replay}");
    assert_eq!(
        before,
        cross_role_db::execution_rows(&pool, &order).await,
        "replay mutated {station}"
    );
    assert_eq!(replay["roll_result"], "already_saved");
    let initial = store.progress_batches_for_order(&order).await.unwrap();
    assert_eq!(initial.len(), 1);
    assert_eq!(first["progress_batch"]["produced_qty"], 25.0);
    assert_eq!(
        replay["roll_receipt"]["batch_ids"][0],
        first["progress_batch"]["batch_id"]
    );
    assert!(replay["print"].is_null() && replay["progress_batch"].is_null());
    assert_eq!(replay["states"][&order], "in_progress");
    assert!(req["roll_cycle_id"].is_string());
    let next = cycle().await;
    assert_ne!(next, req["roll_cycle_id"]);
    let mut late = req.clone();
    late["operation_id"] = json!("roll-test-2");
    let mut changed = req.clone();
    changed["finished_goods_meter"] = json!(99);
    let mut reused = req.clone();
    reused["roll_cycle_id"] = next.clone();
    let mut legacy = req.clone();
    for key in ["operation_id", "roll_cycle_id"] {
        legacy.as_object_mut().unwrap().remove(key);
    }
    for (who, body) in [
        (&a, late),
        (&b, req.clone()),
        (&a, changed),
        (&a, reused),
        (&a, legacy),
    ] {
        let (status, r) = call(&other, who, "queue-action", body).await;
        assert!(status.is_client_error(), "{station} {r}");
    }
    assert_eq!(before, cross_role_db::execution_rows(&pool, &order).await);
    let mut next_req = req.clone();
    next_req["roll_cycle_id"] = next;
    next_req["operation_id"] = json!("roll-test-2");
    next_req["action"] = json!("detach_roll");
    let mut jobs = tokio::task::JoinSet::new();
    let gate = Arc::new(tokio::sync::Barrier::new(10));
    for _ in 0..10 {
        state.production_maps = service();
        let (r, t, q, g) = (
            build_router(state.clone()),
            b.clone(),
            next_req.clone(),
            gate.clone(),
        );
        jobs.spawn(async move {
            g.wait().await;
            call(&r, &t, "queue-action", q).await
        });
    }
    let mut printed = 0;
    while let Some(done) = jobs.join_next().await {
        let (status, out) = done.unwrap();
        assert_eq!(status, StatusCode::OK, "{station} {out}");
        assert_eq!(
            out["roll_result"] == "created",
            out["print"].is_object(),
            "{station} {out}"
        );
        printed += usize::from(out["print"].is_object());
    }
    assert_eq!(printed, 1, "parallel labels for {station}");
    let batches = store.progress_batches_for_order(&order).await.unwrap();
    assert_eq!(batches.len(), 2);
    assert_ne!(batches[0].qr_payload, batches[1].qr_payload);
    let after = cross_role_db::execution_rows(&pool, &order).await;
    for _ in 0..100 {
        let (code, r) = call(&other, &a, "queue-action", req.clone()).await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(r["roll_result"], "already_saved");
        assert!(r["print"].is_null());
    }
    assert_eq!(after, cross_role_db::execution_rows(&pool, &order).await);
    // Distinct operation IDs and different authorized workers still compete
    // for the same physical roll. Exactly one may produce it.
    let (status, _) = call(&other, &a, "queue-action", action("resume")).await;
    assert_eq!(status, StatusCode::OK);
    let resumed = cross_role_db::execution_rows(&pool, &order).await;
    next_req["printer"] = json!("alternate");
    next_req["include_control"] = json!(false);
    let (status, retry) = call(&router, &b, "queue-action", next_req).await;
    assert_eq!(status, StatusCode::OK, "{station} {retry}");
    assert_eq!(retry["roll_result"], "already_saved");
    assert!(retry["print"].is_null());
    assert_eq!(resumed, cross_role_db::execution_rows(&pool, &order).await);
    let mut left = req;
    left["roll_cycle_id"] = cycle().await;
    left["operation_id"] = json!("left");
    let mut right = left.clone();
    right["operation_id"] = json!("right");
    let (x, y) = tokio::join!(
        call(&router, &a, "queue-action", left),
        call(&other, &b, "queue-action", right)
    );
    assert_eq!(
        usize::from(x.0.is_success()) + usize::from(y.0.is_success()),
        1
    );
    assert!(x.0.is_client_error() || y.0.is_client_error());
    assert_eq!(
        store
            .progress_batches_for_order(&order)
            .await
            .unwrap()
            .len(),
        3
    );
}
