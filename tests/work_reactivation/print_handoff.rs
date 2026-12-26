use super::*;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use mini_rs_erp::{
    app::AppState,
    config::AppConfig,
    core::{
        apparatus_standard::{
            ApparatusId, ApparatusOperationalPolicies, CanonicalApparatusPatch,
            CanonicalCommandMetadata, MaterialExecutionPolicy, QueueDiscipline,
            ToolingExecutionPolicy,
        },
        auth::models::{Principal, PrincipalRole},
        authz::RoleAssignmentUpsert,
        qolip::{QolipService, QolipStorePort},
    },
    db::postgres_qolip::PostgresQolipStore,
    http::router::build_router,
};
use serde_json::Value;
use tower::ServiceExt;

async fn worker(state: &AppState, name: &str, machine: &str) -> String {
    state
        .admin
        .upsert_role_assignment(RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: name.into(),
            role_id: "aparatchi".into(),
            assigned_apparatus: vec![machine.into()],
            assigned_item_groups: vec![],
        })
        .await
        .unwrap();
    state
        .sessions
        .create(Principal {
            role: PrincipalRole::Aparatchi,
            ref_: name.into(),
            display_name: name.into(),
            legal_name: String::new(),
            avatar_url: String::new(),
            phone: String::new(),
        })
        .await
        .unwrap()
}

async fn call(router: &Router, token: &str, path: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(if body.is_null() { "GET" } else { "POST" })
        .uri(format!("/v1/mobile/admin/production-maps/{path}"))
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .body(if body.is_null() {
            Body::empty()
        } else {
            Body::from(body.to_string())
        })
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let data = to_bytes(res.into_body(), 4 * 1024 * 1024).await.unwrap();
    (status, serde_json::from_slice(&data).unwrap())
}

async fn receive_extra_roll(f: &Fixture, receiver: &str) {
    sqlx::raw_sql(r#"
        INSERT INTO mini_item_groups(name,parent_item_group,is_group) VALUES ('Film','All Item Groups',false);
        INSERT INTO mini_items(code,name,item_group,uom) VALUES ('FILM','Film','Film','kg');
        INSERT INTO mini_raw_material_stock(id,warehouse,item_code,item_name,barcode,qty,uom,status,source_receipt_id)
        VALUES ('film-1','Raw','FILM','Film','PRINT-ROLL',11,'kg','available','receipt-1');
    "#).execute(&f.pool).await.unwrap();
    receive_assigned_roll(f, receiver, "PRINT-ROLL").await;
}

async fn receive_assigned_roll(f: &Fixture, receiver: &str, barcode: &str) {
    let input = RawMaterialAssignmentInput {
        order_id: f.order.clone(),
        apparatus: f.apparatus.into(),
        barcode: barcode.into(),
        item_code: "FILM".into(),
        item_name: "Film".into(),
        item_group: "Film".into(),
        ..Default::default()
    };
    f.service
        .assign_raw_material_to_order(
            input.clone(),
            &QueueActionActor {
                role: "material_taminotchi".into(),
                ref_: "supplier".into(),
                display_name: "Supplier".into(),
            },
        )
        .await
        .unwrap();
    f.service
        .receive_raw_material_for_active_order(
            input,
            &[f.apparatus.into()],
            &QueueActionActor {
                role: "aparatchi".into(),
                ref_: receiver.into(),
                display_name: "next-operator".into(),
            },
        )
        .await
        .unwrap();
    let paused = f
        .store
        .active_order_run_session(f.apparatus, &f.order)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(paused.worker_ref, actor().ref_);
    assert_eq!(
        paused.payload_json["start_resources"]["raw_materials"][0]["barcode"],
        "PRINT-ROLL"
    );
}

#[tokio::test]
#[ignore = "isolated REACTIVATION_TEST_DATABASE_URL required"]
async fn reopened_print_http_first_resume_hands_off_once() {
    cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", check_print_handoff).await;
}

async fn check_print_handoff(pool: sqlx::PgPool) {
    let canonical = postgres::canonical_apparatus_service(pool.clone());
    let id = ApparatusId::new(PRESS).unwrap();
    let current = canonical.current_configuration(&id).await.unwrap().unwrap();
    canonical
        .patch(
            id,
            current.runtime.source_revision,
            CanonicalApparatusPatch {
                policies: Some(ApparatusOperationalPolicies {
                    worker_material_assignment_allowed: false,
                    queue: QueueDiscipline::StrictSequence,
                    material: MaterialExecutionPolicy::AllRequired {
                        item_group_ids: vec!["Film".into()],
                    },
                    tooling: ToolingExecutionPolicy::QolipScanRequired {
                        tooling_class_id: "tooling-class:qolip".into(),
                    },
                }),
                ..Default::default()
            },
            CanonicalCommandMetadata::new("test", "print-handoff"),
        )
        .await
        .unwrap();
    let f = Fixture::with_seed_pool(pool.clone(), PRESS, false, actor()).await;
    let dir = tempfile::tempdir().unwrap();
    let mut config = AppConfig::from_env().unwrap();
    config.session_store_path = dir.path().join("sessions");
    config.profile_store_path = dir.path().join("profiles");
    config.push_token_store_path = dir.path().join("push");
    let mut state = AppState::verification(config);
    state.apparatus = postgres::canonical_apparatus_service(pool.clone());
    state.production_maps = f.service.clone();
    let molds = Arc::new(PostgresQolipStore::new(pool.clone()));
    state.qolip = QolipService::new(molds.clone());
    let a = worker(&state, &actor().ref_, PRESS).await;
    let b = worker(&state, "next-operator", PRESS).await;
    let other = worker(&state, "other-machine", LAM).await;
    let router = build_router(state);

    // Existing completed work has one real 100 m output and one physical mold.
    sqlx::raw_sql(r#"
            INSERT INTO mini_item_groups (name) VALUES ('All Item Groups') ON CONFLICT DO NOTHING;
            INSERT INTO mini_item_groups (name,parent_item_group) VALUES ('Tayyor mahsulot','All Item Groups') ON CONFLICT DO NOTHING;
            INSERT INTO mini_items (code,name,item_group) VALUES ('REOPEN','Reactivation fixture','Tayyor mahsulot');
            INSERT INTO mini_qolip_product_specs (item_code,item_name,item_group,qolip_code,size,payload_json)
            VALUES ('REOPEN','Reactivation fixture','Tayyor mahsulot','PRINT-1',40,
                    '{"warehouse":"Molds","qolip_set_id":"950100000001"}');
            INSERT INTO mini_qolip_locations (id,block,warehouse,item_code,item_name,qolip_code,size,quantity,created_by_role,created_by_ref)
            VALUES ('print-bin','A','Molds','REOPEN','Reactivation fixture','PRINT-1',40,1,'qolipchi','warehouse');
        "#).execute(&pool).await.unwrap();
    let mut source = f
        .store
        .order_run_session(&f.source_session)
        .await
        .unwrap()
        .unwrap();
    source.payload_json["qolip_codes"] = json!(["PRINT-1"]);
    f.store.put_order_run_session(source.clone()).await.unwrap();
    let outputs = f.store.progress_batches_for_order(&f.order).await.unwrap();
    assert_eq!(outputs[0].produced_qty, 100.0);
    let (status, preview) = call(&router, &a, "reactivation/preview", json!(f.selector())).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["available"], true, "{preview}");
    let (status, opened) = call(&router, &a, "reactivation", preview["target"].clone()).await;
    assert_eq!(status, StatusCode::OK, "{opened}");
    let close = f.reclose_target().await;
    let checkout: String = sqlx::query_scalar(
        "SELECT id FROM mini_qolip_checkouts WHERE status='open' AND qolip_code='PRINT-1'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    // A paused order at the queue head still holds the tooling. Put another
    // job first while the warehouse takes the mold back between shifts.
    let mut next = f.service.raw_map(&f.order).await.unwrap().unwrap();
    next.id = "zakaz-other-print".into();
    let other_order = next.id.clone();
    f.service.upsert_map(next).await.unwrap();
    f.store
        .put_apparatus_sequence(PRESS, vec![other_order.clone(), f.order.clone()])
        .await
        .unwrap();
    molds
        .return_checkout(&checkout, "A", Some(1))
        .await
        .unwrap();
    f.store
        .put_apparatus_sequence(PRESS, vec![f.order.clone(), other_order])
        .await
        .unwrap();
    receive_extra_roll(&f, "next-operator").await;
    f.service
        .update_qolip_start_settings(
            true,
            &QueueActionActor {
                role: "admin".into(),
                ref_: "admin".into(),
                display_name: "Admin".into(),
            },
        )
        .await
        .unwrap();
    let path = format!(
        "order-scan-bootstrap?apparatus={PRESS}&order_id={}&automatic_qolip_confirmation=true",
        f.order
    );
    let (status, detail) = call(&router, &b, &path, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    let control = &detail["control_state"]["control"];
    assert!(
        control["allowed_actions"]
            .as_array()
            .unwrap()
            .contains(&json!("resume"))
    );
    assert_eq!(control["interaction"]["resume_input_required"], false);
    let tooling = &detail["sections"]["qolips"]["data"]["qolip"];
    let set = &tooling["sets"][0];
    assert!(set["fingerprint"].is_string(), "{}", detail["sections"]);
    let resume = json!({"pause_id":control["pause_id"],"operation_id":"resume-press","order_id":f.order,"apparatus":PRESS,"action":"resume","include_control":true,
            "qolip_confirmation":{"method":"automatic","set_id":set["set_id"],"fingerprint":set["fingerprint"],
                "policy_revision":tooling["policy_revision"]}});
    let before = cross_role_db::execution_rows(&pool, &f.order).await;
    let (status, error) = call(&router, &other, "queue-action", resume.clone()).await;
    assert!(status.is_client_error(), "{error}");
    assert_eq!(error["error"], "apparatus_not_assigned");
    assert_eq!(cross_role_db::execution_rows(&pool, &f.order).await, before);

    let mut stale = resume.clone();
    stale["qolip_confirmation"]["policy_revision"] = json!(999999);
    let (status, error) = call(&router, &b, "queue-action", stale).await;
    assert!(status.is_client_error(), "{error}");
    assert_eq!(error["error"], "qolip_policy_changed");
    assert_eq!(cross_role_db::execution_rows(&pool, &f.order).await, before);
    let mut competing = resume.clone();
    competing["operation_id"] = json!("resume-press-second");
    let (one, two) = tokio::join!(
        call(&router, &b, "queue-action", competing),
        call(&router, &b, "queue-action", resume),
    );
    let (accepted, denied) = if one.0.is_success() {
        (one, two)
    } else {
        (two, one)
    };
    assert_eq!(accepted.0, StatusCode::OK, "{accepted:?}, {denied:?}");
    assert!(denied.0.is_client_error(), "{denied:?}");
    assert_eq!(accepted.1["states"][&f.order], "in_progress");
    let after = cross_role_db::execution_rows(&pool, &f.order).await;
    let (status, _) = call(&router, &a, "reactivation/reclose", json!(close)).await;
    assert!(status.is_client_error());
    assert_eq!(cross_role_db::execution_rows(&pool, &f.order).await, after);
    let active = f
        .store
        .active_order_run_session(PRESS, &f.order)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(active.session_id, close.session_id);
    assert_eq!(active.worker_ref, "next-operator");
    assert_eq!(
        active.payload_json["start_resources"]["raw_materials"][0]["barcode"],
        "PRINT-ROLL"
    );
    assert_eq!(after["materials"], before["materials"]);
    let stock: (String, f64) =
        sqlx::query_as("SELECT status,qty::float8 FROM mini_raw_material_stock WHERE id='film-1'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stock, ("in_use".into(), 11.0));
    assert_eq!(active.status, OrderRunStatus::Active);
    assert_eq!(active.payload_json["_reactivation_started"], true);
    assert!(active.payload_json.get("_reactivation_reclose").is_none());
    assert_eq!(
        f.store
            .order_run_session(&f.source_session)
            .await
            .unwrap()
            .unwrap(),
        source
    );
    assert_eq!(
        f.store.progress_batches_for_order(&f.order).await.unwrap(),
        outputs
    );
    assert_eq!(
        after["history"].as_array().unwrap().len(),
        before["history"].as_array().unwrap().len() + 1
    );
    let issued: Vec<String> = sqlx::query_scalar("SELECT issued_to_ref FROM mini_qolip_checkouts WHERE status='open' AND qolip_code='PRINT-1'")
            .fetch_all(&pool).await.unwrap();
    assert_eq!(issued, ["next-operator"]);
}

#[path = "material_returns.rs"]
mod material_returns;

#[path = "rezka_cards.rs"]
mod rezka_cards;

#[path = "roll_retry.rs"]
mod roll_retry;
