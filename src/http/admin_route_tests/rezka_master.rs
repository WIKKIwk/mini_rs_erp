use super::*;
use crate::core::production_map::{OrderRunSession, OrderRunStatus, ProductionMapStorePort};

const CUT: &str = "apparatus:default:asset-010";
const CUT_TWO: &str = "apparatus:default:asset-011";
const CUT_FOUR: &str = "apparatus:default:asset-013";
const PRINT: &str = "apparatus:default:bosma_7";
const MAPS: &str = "/v1/mobile/admin/production-maps";
const WORKERS: &str = "/v1/mobile/rezka-master/workers";
const ADMIN_ASSIGNMENTS: &str = "/v1/mobile/admin/role-assignments";
const SETTINGS: &str = "/v1/mobile/rezka-master/order-settings";

#[tokio::test]
async fn rezka_master_daily_history_is_scoped_by_producer_date_and_cursor() {
    let mut state = test_state();
    state.apparatus.bootstrap_factory_defaults().await.unwrap();
    let store = Arc::new(MemoryProductionMapStore::new());
    state.production_maps = production_map_service_with_store(&state, store.clone());
    for (id, producer, worker, start, end, payload) in [
        ("z-print", PRINT, "anis", 105, 110, serde_json::json!({})),
        ("z-outside", CUT, "anis", 200, 210, serde_json::json!({})),
        ("z-remainder", CUT, "anis", 105, 110, serde_json::json!({"origin":"layer_remainder"})),
        ("b-anis", CUT_FOUR, "anis", 0, 110, serde_json::json!({})),
        ("a-other", CUT, "abdusamad", 95, 100, serde_json::json!({})),
    ] {
        store.put_order_progress_batch(serde_json::from_value(serde_json::json!({
            "batch_id":id,"session_id":"daily-work","apparatus":producer,"order_id":"zakaz-daily-work",
            "action":"complete","status":"completed","produced_qty":10,"uom":"m",
            "started_at_unix":start,"completed_at_unix":end,"qr_payload":format!("qr-{id}"),
            "label_item_code":"DAILY","label_item_name":"Daily work","executor_name":worker,
            "worker_role":"aparatchi","worker_ref":worker,"worker_display_name":worker,
            "wip_status":"processed","current_apparatus":if producer == PRINT {CUT} else {PRINT},
            "payload_json":payload
        })).unwrap()).await.unwrap();
    }
    let master = session_for(&state, PrincipalRole::RezkaMaster, "rezka-master-daily").await;
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "anis".into(),
            role_id: "aparatchi".into(),
            assigned_apparatus: vec![CUT_FOUR.into()],
            assigned_item_groups: Vec::new(),
        })
        .await
        .unwrap();
    let worker = session_for(&state, PrincipalRole::Aparatchi, "anis").await;
    let router = build_router(state);
    let base = format!("{MAPS}/progress-qr/history");
    let team = format!("{base}?rezka_team=true&from_unix=100&until_unix=200&limit=1");
    let first = router.clone().oneshot(request("GET", &team, &master)).await.unwrap();
    assert_eq!(first.status(), StatusCode::OK);
    let first = json_body(first).await;
    assert_eq!(first["batches"][0]["batch_id"], "b-anis");
    assert_eq!(first["next_before_batch_id"], "b-anis");
    let second = router.clone().oneshot(request(
        "GET", &format!("{team}&before_batch_id=b-anis"), &master,
    )).await.unwrap();
    assert_eq!(second.status(), StatusCode::OK);
    let second = json_body(second).await;
    assert_eq!(second["batches"][0]["batch_id"], "a-other");
    assert!(second["next_before_batch_id"].is_null());
    let denied = router.clone().oneshot(request("GET", &team, &worker)).await.unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    // Personal history spans the worker's production machines and cannot
    // be redirected to a teammate by supplying their worker_ref.
    let own_day = format!("{base}?from_unix=100&until_unix=200&worker_ref=abdusamad&limit=1");
    let first = router.clone().oneshot(request("GET", &own_day, &worker)).await.unwrap();
    assert_eq!(first.status(), StatusCode::OK);
    let first = json_body(first).await;
    assert_eq!(first["batches"][0]["batch_id"], "z-print");
    assert_eq!(first["next_before_batch_id"], "z-print");
    let next = router.clone().oneshot(request(
        "GET", &format!("{own_day}&before_batch_id=z-print"), &worker,
    )).await.unwrap();
    let next = json_body(next).await;
    assert_eq!(next["batches"][0]["batch_id"], "b-anis");
    assert!(next["next_before_batch_id"].is_null());
    let invalid = router.clone().oneshot(request(
        "GET", &format!("{base}?from_unix=200&until_unix=100"), &worker,
    )).await.unwrap();
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    let personal = router.oneshot(request("GET", &base, &master)).await.unwrap();
    assert_eq!(personal.status(), StatusCode::OK);
    assert_eq!(json_body(personal).await["batches"], serde_json::json!([]));
}

#[tokio::test]
async fn rezka_master_login_grants_only_cut_apparatus_and_scoped_routes() {
    let mut state = test_state();
    state.worker_show_all_apparatus_tabs = true;
    let admin = session(&state, PrincipalRole::Admin).await;
    let router = build_router(state);
    let created = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/system-users",
            &admin,
            r#"{"role":"rezka_master","name":"Rezka Master","phone":"+998907771145"}"#,
        ))
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::OK);
    let created = json_body(created).await;
    let id = created["id"].as_str().unwrap();
    assert!(id.starts_with("rezka_master_"));
    let code = router
        .clone()
        .oneshot(request(
            "POST",
            &format!("/v1/mobile/admin/system-users/code/regenerate?id={id}"),
            &admin,
        ))
        .await
        .unwrap();
    assert_eq!(code.status(), StatusCode::OK);
    let code = json_body(code).await;
    assert!(code["code"].as_str().unwrap().starts_with("94"));
    let login = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/auth/login",
            "",
            &serde_json::json!({"phone":"+998907771145","code":code["code"]}).to_string(),
        ))
        .await
        .unwrap();
    let status = login.status();
    let body = json_body(login).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["profile"]["role"], "rezka_master");
    assert_eq!(body["assigned_apparatus"], serde_json::json!([CUT]));
    assert!(
        !body["capabilities"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("admin.access"))
    );
    let token = body["token"].as_str().unwrap();
    for path in [
        "/v1/mobile/admin/settings",
        "/v1/mobile/admin/role-assignments",
        &format!("{MAPS}/sequence"),
    ] {
        let denied = router
            .clone()
            .oneshot(request("GET", path, token))
            .await
            .unwrap();
        assert_eq!(denied.status(), StatusCode::FORBIDDEN, "{path}");
    }
    let seq = router
        .oneshot(request(
            "GET",
            &format!("{MAPS}/sequence?worker_scope=true"),
            token,
        ))
        .await
        .unwrap();
    assert_eq!(seq.status(), StatusCode::OK);
    assert_eq!(
        json_body(seq).await["worker_show_all_apparatus_tabs"],
        false
    );
}

#[tokio::test]
async fn rezka_master_changes_only_cut_worker_access_and_detects_stale_choices() {
    let state = test_state();
    state.apparatus.bootstrap_factory_defaults().await.unwrap();
    let master = session_for(&state, PrincipalRole::RezkaMaster, "rezka-master-test").await;
    let admin = session(&state, PrincipalRole::Admin).await;
    let router = build_router(state.clone());
    let id = "worker-mixed";
    for worker_id in [id, "worker-print", "worker-group", "worker-unassigned"] {
        let worker = router
            .clone()
            .oneshot(request_with_body(
                "POST",
                "/v1/mobile/admin/workers",
                &admin,
                &serde_json::json!({"id": worker_id, "name": worker_id, "level": "Master"})
                    .to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(
            worker.status(),
            StatusCode::OK,
            "{}",
            json_body(worker).await
        );
    }
    for (worker_id, apparatus_ids) in [(id, vec![CUT, PRINT]), ("worker-print", vec![PRINT])] {
        let assignment = router
            .clone()
            .oneshot(request_with_body(
                "PUT",
                ADMIN_ASSIGNMENTS,
                &admin,
                &serde_json::json!({
                    "principal_role": "aparatchi",
                    "principal_ref": worker_id,
                    "role_id": "aparatchi",
                    "assigned_apparatus": apparatus_ids,
                    "assigned_item_groups": ["FILM"],
                })
                .to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(
            assignment.status(),
            StatusCode::OK,
            "{}",
            json_body(assignment).await
        );
    }
    let group = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/worker-groups",
            &admin,
            &serde_json::json!({
                "apparatus_id": CUT, "group_code": "A", "shift": "kunduz",
                "start_time": "08:00", "end_time": "17:00", "start_day": "monday",
                "worker_ids": ["worker-group"],
            })
            .to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(group.status(), StatusCode::OK, "{}", json_body(group).await);
    let list = router
        .clone()
        .oneshot(request("GET", WORKERS, &master))
        .await
        .unwrap();
    assert_eq!(list.status(), StatusCode::OK);
    let list = json_body(list).await;
    assert_eq!(list["workers"].as_array().unwrap().len(), 1);
    assert_eq!(list["workers"][0]["id"], id);
    assert_eq!(list["assignments"].as_array().unwrap().len(), 1);
    assert_eq!(
        list["assignments"][0]["assigned_apparatus"],
        serde_json::json!([CUT])
    );
    for (worker_id, next, previous, status, error) in [
        (
            "worker-print",
            vec![CUT],
            vec![],
            StatusCode::NOT_FOUND,
            "worker_not_found",
        ),
        (
            "worker-group",
            vec![CUT],
            vec![],
            StatusCode::NOT_FOUND,
            "worker_not_found",
        ),
        (
            "worker-unassigned",
            vec![CUT],
            vec![],
            StatusCode::NOT_FOUND,
            "worker_not_found",
        ),
        (
            id,
            vec![PRINT],
            vec![CUT],
            StatusCode::BAD_REQUEST,
            "rezka_apparatus_required",
        ),
        (
            id,
            vec![],
            vec![CUT],
            StatusCode::BAD_REQUEST,
            "rezka_apparatus_required",
        ),
        (
            id,
            vec![CUT_TWO],
            vec![],
            StatusCode::CONFLICT,
            "rezka_assignment_changed",
        ),
        (id, vec![CUT_TWO], vec![CUT], StatusCode::OK, ""),
        (id, vec![CUT, CUT_TWO], vec![CUT_TWO], StatusCode::OK, ""),
        (id, vec![CUT_TWO], vec![CUT, CUT_TWO], StatusCode::OK, ""),
        (
            id,
            vec![],
            vec![CUT_TWO],
            StatusCode::BAD_REQUEST,
            "rezka_apparatus_required",
        ),
    ] {
        let result = router.clone().oneshot(request_with_body(
            "PUT", WORKERS, &master,
            &serde_json::json!({"worker_id":worker_id,"apparatus_ids":next,"previous_apparatus_ids":previous}).to_string(),
        )).await.unwrap();
        let actual_status = result.status();
        let body = json_body(result).await;
        assert_eq!(actual_status, status, "{body}");
        if !error.is_empty() {
            assert_eq!(body["error"], error);
        }
    }
    let assignment = state
        .admin
        .role_assignments()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.principal_ref == id)
        .unwrap();
    assert_eq!(assignment.assigned_apparatus, vec![CUT_TWO, PRINT]);
    assert_eq!(assignment.assigned_item_groups, vec!["FILM"]);
    let list = router
        .clone()
        .oneshot(request("GET", WORKERS, &master))
        .await
        .unwrap();
    assert_eq!(list.status(), StatusCode::OK);
    let list = json_body(list).await;
    assert_eq!(list["workers"][0]["id"], id);
    assert_eq!(
        list["assignments"][0]["assigned_apparatus"],
        serde_json::json!([CUT_TWO])
    );

    let cleared = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            ADMIN_ASSIGNMENTS,
            &admin,
            &serde_json::json!({
                "principal_role": "aparatchi", "principal_ref": id,
                "role_id": "aparatchi", "assigned_apparatus": [PRINT],
            })
            .to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(cleared.status(), StatusCode::OK);
    let list = router
        .oneshot(request("GET", WORKERS, &master))
        .await
        .unwrap();
    assert_eq!(list.status(), StatusCode::OK);
    assert_eq!(json_body(list).await["workers"], serde_json::json!([]));
}

#[tokio::test]
async fn reassignment_blocks_only_running_work_for_that_worker_on_removed_machines() {
    let mut state = test_state();
    state.apparatus.bootstrap_factory_defaults().await.unwrap();
    let store = Arc::new(MemoryProductionMapStore::new());
    state.production_maps = production_map_service_with_store(&state, store.clone());
    let master = session_for(&state, PrincipalRole::RezkaMaster, "rezka-master-test").await;

    for worker in ["cut-worker", "print-worker"] {
        state
            .workers
            .upsert_worker(WorkerUpsert {
                id: worker.into(),
                name: worker.into(),
                phone: String::new(),
                level: "Master".into(),
            })
            .await
            .unwrap();
        state
            .admin
            .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
                principal_role: PrincipalRole::Aparatchi,
                principal_ref: worker.into(),
                role_id: "aparatchi".into(),
                assigned_apparatus: [CUT, CUT_TWO, CUT_FOUR, PRINT].map(String::from).to_vec(),
                assigned_item_groups: vec![],
            })
            .await
            .unwrap();
    }
    for (order, worker, apparatus, status) in [
        ("zakaz-0055", "cut-worker", CUT, OrderRunStatus::Paused),
        ("zakaz-frozen", "cut-worker", CUT, OrderRunStatus::Frozen),
        ("zakaz-detached", "cut-worker", CUT, OrderRunStatus::RollDetached),
        ("zakaz-other", "other-worker", CUT, OrderRunStatus::Active),
        ("zakaz-0133", "cut-worker", CUT_TWO, OrderRunStatus::Active),
        ("zakaz-0243", "cut-worker", CUT_FOUR, OrderRunStatus::Active),
        ("zakaz-0190", "print-worker", PRINT, OrderRunStatus::Active),
    ] {
        store
            .put_order_run_session(OrderRunSession {
                session_id: order.into(),
                apparatus: apparatus.into(),
                order_id: order.into(),
                stage_node_id: String::new(),
                status,
                worker_role: "aparatchi".into(),
                worker_ref: worker.into(),
                worker_display_name: worker.into(),
                started_at_unix: 1,
                updated_at_unix: 1,
                payload_json: serde_json::json!({}),
            })
            .await
            .unwrap();
    }

    let router = build_router(state.clone());
    for (worker, selected, previous, expected) in [
        (
            "cut-worker",
            vec![CUT_TWO, CUT_FOUR],
            vec![CUT, CUT_TWO, CUT_FOUR],
            StatusCode::OK,
        ),
        (
            "cut-worker",
            vec![CUT_FOUR],
            vec![CUT_TWO, CUT_FOUR],
            StatusCode::CONFLICT,
        ),
        (
            "print-worker",
            vec![CUT_FOUR],
            vec![CUT, CUT_TWO, CUT_FOUR],
            StatusCode::OK,
        ),
    ] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                "PUT",
                WORKERS,
                &master,
                &serde_json::json!({
                    "worker_id": worker,
                    "apparatus_ids": selected,
                    "previous_apparatus_ids": previous,
                })
                .to_string(),
            ))
            .await
            .unwrap();
        let status = response.status();
        let body = json_body(response).await;
        assert_eq!(status, expected, "{body}");
        if expected == StatusCode::CONFLICT {
            assert_eq!(body["error"], "rezka_worker_has_open_run");
            assert_eq!(body["blocked_apparatus_ids"], serde_json::json!([CUT_TWO]));
        }
    }
    let assignments = state.admin.role_assignments().await.unwrap();
    assert_eq!(
        assignments
            .iter()
            .find(|row| row.principal_ref == "print-worker")
            .unwrap()
            .assigned_apparatus,
        vec![CUT_FOUR, PRINT]
    );
}

#[tokio::test]
async fn rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope() {
    let state = test_state();
    let token = session_for(&state, PrincipalRole::RezkaMaster, "rezka-master-test").await;
    for (id, number, apparatus) in [("zakaz-cut", "9915", CUT), ("zakaz-print", "9916", PRINT)] {
        let map = serde_json::from_str(&pechat_order_map_json(id, id, number, apparatus)).unwrap();
        state.production_maps.upsert_map(map).await.unwrap();
    }
    let router = build_router(state.clone());
    for (id, expected) in [
        ("zakaz-print", StatusCode::NOT_FOUND),
        ("zakaz-cut", StatusCode::OK),
    ] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                "PUT",
                SETTINGS,
                &token,
                &serde_json::json!({
                    "order_id":id,"duplicate_rezka_labels":true,"include_bobina_in_net":true,
                    "previous_duplicate_rezka_labels":false,"previous_include_bobina_in_net":false,
                })
                .to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), expected, "{}", json_body(response).await);
    }
    let map = state
        .production_maps
        .raw_map("zakaz-cut")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(map.duplicate_rezka_labels, Some(true));
    assert_eq!(map.include_bobina_in_net, Some(true));
    for (apparatus, expected) in [(PRINT, StatusCode::FORBIDDEN), (CUT, StatusCode::OK)] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                "POST",
                &format!("{MAPS}/queue-action"),
                &token,
                &serde_json::json!({"order_id":"zakaz-cut","apparatus":apparatus,"action":"start"})
                    .to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), expected, "{}", json_body(response).await);
    }
    for (enabled, previous) in [(false, true), (true, false)] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                "PUT",
                SETTINGS,
                &token,
                &serde_json::json!({
                    "order_id":"zakaz-cut",
                    "duplicate_rezka_labels":enabled,
                    "include_bobina_in_net":enabled,
                    "previous_duplicate_rezka_labels":previous,
                    "previous_include_bobina_in_net":previous,
                })
                .to_string(),
            ))
            .await
            .unwrap();
        let status = response.status();
        let body = json_body(response).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["map"]["duplicate_rezka_labels"], enabled);
        assert_eq!(body["map"]["include_bobina_in_net"], enabled);
    }
    let completed = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            &format!("{MAPS}/queue-action"),
            &token,
            &serde_json::json!({
                "order_id":"zakaz-cut", "apparatus": CUT, "action":"complete",
                "produced_qty": 32, "gross_qty": 32, "uom": "kg",
                "rezka_bosma_waste": 1.25, "diameter": 45.5,
            })
            .to_string(),
        ))
        .await
        .unwrap();
    let status = completed.status();
    let completed = json_body(completed).await;
    assert_eq!(status, StatusCode::OK, "{completed}");
    assert_eq!(
        completed["order_status"]["lifecycle_status"],
        "production_completed"
    );
    let after_completion = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            SETTINGS,
            &token,
            r#"{
          "order_id":"zakaz-cut","duplicate_rezka_labels":false,"include_bobina_in_net":false,
          "previous_duplicate_rezka_labels":true,"previous_include_bobina_in_net":true
        }"#,
        ))
        .await
        .unwrap();
    assert_eq!(after_completion.status(), StatusCode::CONFLICT);
    assert_eq!(
        json_body(after_completion).await["error"],
        "rezka_order_settings_order_finished"
    );
    let settings = router.clone().oneshot(request(
        "GET", &format!("{SETTINGS}?order_id=zakaz-cut"), &token,
    )).await.unwrap();
    assert_eq!(settings.status(), StatusCode::OK);
    assert_eq!(json_body(settings).await.get("standard_print_side"), Some(&serde_json::Value::Null));
    let select_standard = r#"{"order_id":"zakaz-cut","standard_print_side":true,
        "previous_standard_print_side":null}"#;
    let side_update = router.clone().oneshot(request_with_body(
        "PUT", "/v1/mobile/rezka-master/print-side", &token, select_standard,
    )).await.unwrap();
    assert_eq!(side_update.status(), StatusCode::OK);
    assert_eq!(json_body(side_update).await["standard_print_side"], true);
    let stale_body = select_standard.replace("\"standard_print_side\":true", "\"standard_print_side\":false");
    let stale = router.clone().oneshot(request_with_body(
        "PUT", "/v1/mobile/rezka-master/print-side", &token, &stale_body,
    )).await.unwrap();
    assert_eq!(stale.status(), StatusCode::CONFLICT);
    assert_eq!(json_body(stale).await["error"], "print_side_changed");
    let body = r#"{"order_id":"zakaz-cut","standard_print_side":false,
        "previous_standard_print_side":true}"#;
    let side_update = router.clone().oneshot(request_with_body(
        "PUT", "/v1/mobile/rezka-master/print-side", &token, body,
    )).await.unwrap();
    assert_eq!(side_update.status(), StatusCode::OK);
    assert_eq!(json_body(side_update).await["standard_print_side"], false);
    let saved = state.production_maps.raw_map("zakaz-cut").await.unwrap().unwrap();
    assert_eq!(saved.standard_print_side, Some(false));
    assert_eq!(saved.include_bobina_in_net, Some(true));
    assert_eq!(saved.duplicate_rezka_labels, Some(true));
    assert_eq!(
        state.production_maps.production_order_lifecycle("zakaz-cut").await.unwrap().status,
        crate::core::production_map::ProductionOrderLifecycleStatus::ProductionCompleted,
    );
    let foreign = router.clone().oneshot(request_with_body(
        "PUT", "/v1/mobile/rezka-master/print-side", &token,
        &body.replace("zakaz-cut", "zakaz-print"),
    )).await.unwrap();
    assert_eq!(foreign.status(), StatusCode::NOT_FOUND);
    let worker = session(&state, PrincipalRole::Aparatchi).await;
    let denied = router.clone().oneshot(request_with_body(
        "PUT", "/v1/mobile/rezka-master/print-side", &worker, body,
    )).await.unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);

    let response = router
        .oneshot(request_with_body(
            "PUT",
            &format!("{MAPS}/paddons/management-settings"),
            &token,
            r#"{"worker_visibility_enabled":true}"#,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let settings = json_body(response).await;
    assert_eq!(settings["settings"]["worker_visibility_enabled"], true);
    assert_eq!(settings["settings"]["free_movement_enabled"], false);
}
