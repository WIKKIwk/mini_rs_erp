use super::*;

#[tokio::test]
async fn scoped_progress_qr_lookup_accepts_assigned_alternative_without_claiming() {
    let mut state = test_state();
    state.gscale = GscaleService::new().with_driver(Arc::new(FakeProgressDriver {
        requests: Arc::new(Mutex::new(Vec::new())),
        fail: false,
    }));
    let lam1 = "apparatus:default:asset-007";
    let lam2 = "apparatus:default:asset-008";
    let print = "apparatus:default:bosma_7";
    let order = "zakaz-scoped-qr";
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "lam1-qr-worker".into(),
            role_id: "aparatchi".into(),
            assigned_apparatus: vec![lam1.into()],
            assigned_item_groups: vec![],
        })
        .await
        .unwrap();
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "print-qr-worker".into(),
            role_id: "aparatchi".into(),
            assigned_apparatus: vec![print.into()],
            assigned_item_groups: vec![],
        })
        .await
        .unwrap();
    let admin = session(&state, PrincipalRole::Admin).await;
    let worker = session_for(&state, PrincipalRole::Aparatchi, "lam1-qr-worker").await;
    let printer = session_for(&state, PrincipalRole::Aparatchi, "print-qr-worker").await;
    let roll_service = state.production_maps.clone();
    let router = build_router(state);
    let mut map: serde_json::Value = serde_json::from_str(&two_apparatus_order_map_json(
        order,
        "Alternative QR",
        "9409",
        print,
        lam2,
    ))
    .unwrap();
    map["nodes"][2]["alternative_group_id"] = serde_json::json!("lam-stage");
    map["nodes"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "id":"peer", "kind":"apparatus", "title":"Lam1", "apparatus_id":lam1,
            "alternative_group_id":"lam-stage"
        }));
    map["edges"].as_array_mut().unwrap().extend([
        serde_json::json!({"from":"first", "to":"peer"}),
        serde_json::json!({"from":"peer", "to":"end"}),
    ]);
    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin,
            &map.to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(saved.status(), StatusCode::OK, "{}", json_body(saved).await);
    provision_test_qolip(&router, &admin, order).await;
    let started = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &printer,
            &with_test_qolip(
                &serde_json::json!({"apparatus":print,"order_id":order,"action":"start"})
                    .to_string(),
                order,
            ),
        ))
        .await
        .unwrap();
    assert_eq!(
        started.status(),
        StatusCode::OK,
        "{}",
        json_body(started).await
    );
    let detached = router.clone().oneshot(roll_request(&roll_service, &printer,
        &serde_json::json!({"apparatus":print,"order_id":order,"action":"pause","produced_qty":9900,"uom":"m"}).to_string()).await).await.unwrap();
    assert_eq!(detached.status(), StatusCode::OK);
    let batch = json_body(detached).await["progress_batch"].clone();
    assert_eq!(batch["next_apparatus"], lam2);
    for (machine, target_order, expected) in [
        (lam1, order, StatusCode::OK),
        (lam2, order, StatusCode::FORBIDDEN),
        (lam1, "", StatusCode::BAD_REQUEST),
        (lam1, "other-order", StatusCode::NOT_FOUND),
        (lam1, order, StatusCode::OK),
    ] {
        let response = router.clone().oneshot(request_with_body("POST", "/v1/mobile/admin/production-maps/progress-qr/lookup", &worker,
            &serde_json::json!({"qr_payload":batch["qr_payload"], "apparatus":machine, "order_id":target_order}).to_string())).await.unwrap();
        let status = response.status();
        let body = json_body(response).await;
        assert_eq!(status, expected, "{machine} {target_order}: {body}");
        if status == StatusCode::OK {
            assert_eq!(body["validated_apparatus"], lam1);
            assert_eq!(body["validated_order_id"], order);
            assert_eq!(body["batch"]["wip_status"], "waiting");
            assert_eq!(body["batch"]["next_apparatus"], lam2);
        }
    }
    let start = router.clone().oneshot(request_with_body("POST", "/v1/mobile/admin/production-maps/queue-action", &worker,
        &serde_json::json!({"apparatus":lam1,"order_id":order,"action":"start","qr_payload":batch["qr_payload"]}).to_string())).await.unwrap();
    assert_eq!(start.status(), StatusCode::OK, "{}", json_body(start).await);
    // An unscoped scan identifies the actual consumer, not the printed
    // destination. The scanner and the consumer can have the same name.
    for (viewer, code) in [(&worker, "progress_batch_in_use"), (&printer, "progress_batch_other_worker")] {
        let lookup = router.clone().oneshot(request_with_body(
            "POST", "/v1/mobile/admin/production-maps/progress-qr/lookup", viewer,
            &serde_json::json!({"qr_payload":batch["qr_payload"],"require_active_order":true}).to_string(),
        )).await.unwrap();
        assert_eq!(lookup.status(), StatusCode::OK);
        let body = json_body(lookup).await;
        assert_eq!(body["batch"]["wip_status"], "in_use");
        assert_eq!(body["batch"]["used_by_apparatus"], lam1);
        assert_eq!(body["batch"]["wip_usage"]["diagnostic_code"], code);
        for key in ["input_route", "input_route_error"] {
            assert!(body.get(key).is_some_and(serde_json::Value::is_null));
        }
    }
    let claimed = router.oneshot(request_with_body("POST", "/v1/mobile/admin/production-maps/progress-qr/lookup", &admin,
        &serde_json::json!({"qr_payload":batch["qr_payload"],"apparatus":lam2,"order_id":order}).to_string())).await.unwrap();
    assert_eq!(claimed.status(), StatusCode::BAD_REQUEST);
    let claimed_body = json_body(claimed).await;
    assert_eq!(claimed_body["error"], "progress_batch_in_use");
    assert_eq!(claimed_body["apparatus_name"], "Lam1");
    assert_eq!(claimed_body["wip_usage"]["worker_name"], "Admin");
    assert_eq!(claimed_body["wip_usage"]["status"], "in_use");
    assert!(claimed_body["wip_usage"]["at_unix"].as_i64().unwrap() > 0);
}

#[tokio::test]
async fn wip_batches_endpoint_lists_waiting_and_in_use_batches() {
    let print_requests = Arc::new(Mutex::new(Vec::<ScaleDriverPrintRequest>::new()));
    let mut state = test_state();
    state.gscale = GscaleService::new().with_driver(Arc::new(FakeProgressDriver {
        requests: print_requests,
        fail: false,
    }));
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "worker-wip-route".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec![
                "apparatus:default:bosma_7".to_string(),
                "apparatus:default:asset-007".to_string(),
            ],
            assigned_item_groups: Vec::new(),
        })
        .await
        .expect("assignment");
    let admin_token = session(&state, PrincipalRole::Admin).await;
    let worker_token = session_for(&state, PrincipalRole::Aparatchi, "worker-wip-route").await;
    let roll_service = state.production_maps.clone();
    let router = build_router(state);

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin_token,
            &two_apparatus_order_map_json(
                "zakaz-wip-route",
                "WIP route order",
                "9401",
                "apparatus:default:bosma_7",
                "apparatus:default:asset-007",
            ),
        ))
        .await
        .expect("save map");
    assert_eq!(saved.status(), StatusCode::OK);

    provision_test_qolip(&router, &admin_token, "zakaz-wip-route").await;

    let started = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &with_test_qolip(
                r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_id":"zakaz-wip-route",
                "action":"start"
            }"#,
                "zakaz-wip-route",
            ),
        ))
        .await
        .expect("start first");
    assert_eq!(started.status(), StatusCode::OK);

    let paused = router
        .clone()
        .oneshot(roll_request(&roll_service, &worker_token,
            r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_id":"zakaz-wip-route",
                "action":"pause",
                "produced_qty":100,
                "uom":"kg"
            }"#,
        ).await)
        .await
        .expect("pause first");
    assert_eq!(paused.status(), StatusCode::OK);
    let paused_body = json_body(paused).await;
    let qr_payload = paused_body["progress_batch"]["qr_payload"]
        .as_str()
        .expect("qr payload")
        .to_string();

    let waiting = router
        .clone()
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/wip-batches?apparatus=apparatus%3Adefault%3Abosma_7&status=waiting",
            &admin_token,
        ))
        .await
        .expect("waiting wip");
    let waiting_body = json_body(waiting).await;
    assert_eq!(waiting_body["batches"][0]["qr_payload"], qr_payload);
    assert_eq!(waiting_body["batches"][0]["wip_status"], "waiting");
    assert_eq!(
        waiting_body["batches"][0]["current_apparatus"],
        "apparatus:default:bosma_7"
    );
    assert_eq!(
        waiting_body["batches"][0]["current_location"],
        "apparatus:default:bosma_7 chiqim"
    );

    let waiting_by_location = router
        .clone()
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/wip-batches?current_location=apparatus%3Adefault%3Abosma_7%20chiqim&status=waiting",
            &admin_token,
        ))
        .await
        .expect("waiting wip by location");
    let waiting_by_location_body = json_body(waiting_by_location).await;
    assert_eq!(
        waiting_by_location_body["batches"][0]["qr_payload"],
        qr_payload
    );
    assert_eq!(
        waiting_by_location_body["batches"][0]["current_location"],
        "apparatus:default:bosma_7 chiqim"
    );

    let second_started = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"apparatus:default:asset-007",
                    "order_id":"zakaz-wip-route",
                    "action":"start",
                    "qr_payload":"{qr_payload}"
                }}"#
            ),
        ))
        .await
        .expect("start second");
    assert_eq!(second_started.status(), StatusCode::OK);

    let in_use = router
        .clone()
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/wip-batches?apparatus=apparatus%3Adefault%3Aasset-007&status=in_use",
            &admin_token,
        ))
        .await
        .expect("in-use wip");
    let in_use_body = json_body(in_use).await;
    assert_eq!(in_use_body["batches"][0]["qr_payload"], qr_payload);
    assert_eq!(in_use_body["batches"][0]["wip_status"], "in_use");
    assert_eq!(
        in_use_body["batches"][0]["current_apparatus"],
        "apparatus:default:asset-007"
    );
    assert_eq!(
        in_use_body["batches"][0]["used_by_apparatus"],
        "apparatus:default:asset-007"
    );

    let all_for_next = router
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/wip-batches?apparatus=apparatus%3Adefault%3Abosma_7&next_apparatus=apparatus%3Adefault%3Aasset-007&status=all",
            &worker_token,
        ))
        .await
        .expect("all wip for next apparatus");
    let all_for_next_body = json_body(all_for_next).await;
    assert_eq!(all_for_next_body["batches"][0]["qr_payload"], qr_payload);
    assert_eq!(all_for_next_body["batches"][0]["wip_status"], "in_use");
}

#[tokio::test]
async fn wip_batches_endpoint_lists_batches_for_assigned_next_apparatus() {
    let print_requests = Arc::new(Mutex::new(Vec::<ScaleDriverPrintRequest>::new()));
    let mut state = test_state();
    state.gscale = GscaleService::new().with_driver(Arc::new(FakeProgressDriver {
        requests: print_requests,
        fail: false,
    }));
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "worker-wip-next".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec!["apparatus:default:asset-007".to_string()],
            assigned_item_groups: Vec::new(),
        })
        .await
        .expect("assignment");
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "worker-wip-first".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec!["apparatus:default:bosma_7".to_string()],
            assigned_item_groups: Vec::new(),
        })
        .await
        .expect("first assignment");
    let admin_token = session(&state, PrincipalRole::Admin).await;
    let lamin_token = session_for(&state, PrincipalRole::Aparatchi, "worker-wip-next").await;
    let first_token = session_for(&state, PrincipalRole::Aparatchi, "worker-wip-first").await;
    let roll_service = state.production_maps.clone();
    let router = build_router(state);

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin_token,
            &two_apparatus_order_map_json(
                "zakaz-wip-next",
                "WIP next order",
                "9406",
                "apparatus:default:bosma_7",
                "apparatus:default:asset-007",
            ),
        ))
        .await
        .expect("save map");
    assert_eq!(saved.status(), StatusCode::OK);

    provision_test_qolip(&router, &admin_token, "zakaz-wip-next").await;

    let started = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &first_token,
            &with_test_qolip(
                r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_id":"zakaz-wip-next",
                "action":"start"
            }"#,
                "zakaz-wip-next",
            ),
        ))
        .await
        .expect("start first");
    assert_eq!(started.status(), StatusCode::OK);

    let paused = router
        .clone()
        .oneshot(roll_request(&roll_service, &first_token,
            r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_id":"zakaz-wip-next",
                "action":"pause",
                "produced_qty":100,
                "uom":"kg"
            }"#,
        ).await)
        .await
        .expect("pause first");
    assert_eq!(paused.status(), StatusCode::OK);
    let paused_body = json_body(paused).await;
    let qr_payload = paused_body["progress_batch"]["qr_payload"]
        .as_str()
        .expect("qr payload")
        .to_string();

    let listed = router
        .clone()
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/wip-batches?apparatus=apparatus%3Adefault%3Abosma_7&next_apparatus=apparatus%3Adefault%3Aasset-007&order_id=zakaz-wip-next&status=waiting",
            &lamin_token,
        ))
        .await
        .expect("list next apparatus wip");
    let listed_status = listed.status();
    let listed_body = json_body(listed).await;
    assert_eq!(listed_status, StatusCode::OK, "{listed_body:?}");
    assert_eq!(listed_body["batches"][0]["qr_payload"], qr_payload);
    assert_eq!(
        listed_body["batches"][0]["next_apparatus"],
        "apparatus:default:asset-007"
    );
}

#[tokio::test]
async fn complete_after_wip_start_does_not_reuse_input_qr_as_output_qr() {
    let print_requests = Arc::new(Mutex::new(Vec::<ScaleDriverPrintRequest>::new()));
    let mut state = test_state();
    state.gscale = GscaleService::new().with_driver(Arc::new(FakeProgressDriver {
        requests: print_requests,
        fail: false,
    }));
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "worker-wip-complete-qr".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec![
                "apparatus:default:bosma_7".to_string(),
                "apparatus:default:asset-007".to_string(),
            ],
            assigned_item_groups: Vec::new(),
        })
        .await
        .expect("assignment");
    let admin_token = session(&state, PrincipalRole::Admin).await;
    let worker_token =
        session_for(&state, PrincipalRole::Aparatchi, "worker-wip-complete-qr").await;
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "print-history-viewer".into(),
            role_id: "aparatchi".into(),
            assigned_apparatus: vec!["apparatus:default:bosma_7".into()],
            assigned_item_groups: vec![],
        })
        .await
        .unwrap();
    let viewer = session_for(&state, PrincipalRole::Aparatchi, "print-history-viewer").await;
    let roll_service = state.production_maps.clone();
    let router = build_router(state);

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin_token,
            &two_apparatus_order_map_json(
                "zakaz-wip-complete-qr",
                "WIP complete QR",
                "9405",
                "apparatus:default:bosma_7",
                "apparatus:default:asset-007",
            ),
        ))
        .await
        .expect("save map");
    assert_eq!(saved.status(), StatusCode::OK);

    provision_test_qolip(&router, &admin_token, "zakaz-wip-complete-qr").await;

    let started = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &with_test_qolip(
                r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_id":"zakaz-wip-complete-qr",
                "action":"start"
            }"#,
                "zakaz-wip-complete-qr",
            ),
        ))
        .await
        .expect("start first");
    assert_eq!(started.status(), StatusCode::OK);

    let paused = router
        .clone()
        .oneshot(roll_request(&roll_service, &worker_token,
            r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_id":"zakaz-wip-complete-qr",
                "action":"pause",
                "produced_qty":100,
                "uom":"kg"
            }"#,
        ).await)
        .await
        .expect("pause first");
    assert_eq!(paused.status(), StatusCode::OK);
    let paused_body = json_body(paused).await;
    let input_qr = paused_body["progress_batch"]["qr_payload"]
        .as_str()
        .expect("qr payload")
        .to_string();

    let second_started = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"apparatus:default:asset-007",
                    "order_id":"zakaz-wip-complete-qr",
                    "action":"start",
                    "qr_payload":"{input_qr}"
                }}"#
            ),
        ))
        .await
        .expect("start second");
    assert_eq!(second_started.status(), StatusCode::OK);

    let completed = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"apparatus:default:asset-007",
                    "order_id":"zakaz-wip-complete-qr",
                    "action":"complete",
                    "qr_payload":"{input_qr}",
                    "lamination_film_leftover_rolls":1,
                    "total_waste":1,
                    "finished_goods_kg":9,
                    "finished_goods_meter":90,
                    "printer":"zebra",
                    "print_mode":"rfid"
                }}"#
            ),
        ))
        .await
        .expect("complete second");
    let completed_status = completed.status();
    let completed_body = json_body(completed).await;
    assert_eq!(completed_status, StatusCode::OK, "{completed_body:?}");
    assert_eq!(completed_body["states"]["zakaz-wip-complete-qr"], "pending");
    assert_ne!(completed_body["progress_batch"]["qr_payload"], input_qr);

    for (path, key) in [("lookup", "batch"), ("report", "scanned_batch")] {
        let result = router.clone().oneshot(request_with_body(
            "POST", &format!("/v1/mobile/admin/production-maps/progress-qr/{path}"),
            &worker_token, &serde_json::json!({"qr_payload": input_qr}).to_string(),
        )).await.unwrap();
        assert_eq!(result.status(), StatusCode::OK);
        let result = json_body(result).await;
        let usage = &result[key]["wip_usage"];
        assert_eq!(usage["status"], "processed");
        assert_eq!(usage["worker_name"], "Admin");
        assert!(!usage["apparatus_name"].as_str().unwrap().is_empty());
        assert_eq!(usage["at_unix"], result[key]["payload_json"]["wip_processed_at_unix"]);
    }

    // The print-only viewer may read every stage of this order, including
    // processed print output, and reprint its QR without operating the other stage.
    for _ in 0..2 {
        let history = router.clone().oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/wip-batches?order_id=zakaz-wip-complete-qr&status=all",
            &viewer,
        )).await.unwrap();
        assert_eq!(history.status(), StatusCode::OK);
        let history = json_body(history).await;
        let batches = history["batches"].as_array().unwrap();
        assert_eq!(batches.len(), 2);
        assert!(
            batches
                .iter()
                .any(|b| b["qr_payload"] == input_qr && b["wip_status"] == "processed")
        );
        assert!(
            batches
                .iter()
                .any(|b| b["qr_payload"] == completed_body["progress_batch"]["qr_payload"])
        );
    }
    let reprint = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/progress-qr/reprint",
            &viewer,
            &serde_json::json!({"qr_payload": completed_body["progress_batch"]["qr_payload"]})
                .to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(reprint.status(), StatusCode::OK);
    assert_eq!(json_body(reprint).await["batch"]["qr_payload"], completed_body["progress_batch"]["qr_payload"]);
    let action = router.oneshot(request_with_body(
        "POST", "/v1/mobile/admin/production-maps/queue-action", &viewer,
        r#"{"apparatus":"apparatus:default:asset-007","order_id":"zakaz-wip-complete-qr","action":"start"}"#,
    )).await.unwrap();
    assert_eq!(action.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(action).await["error"], "apparatus_not_assigned");
}

#[tokio::test]
async fn wip_batches_endpoint_forbids_worker_unassigned_or_unscoped_listing() {
    let print_requests = Arc::new(Mutex::new(Vec::<ScaleDriverPrintRequest>::new()));
    let mut state = test_state();
    state.gscale = GscaleService::new().with_driver(Arc::new(FakeProgressDriver {
        requests: print_requests,
        fail: false,
    }));
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "worker-wip-scope".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec!["apparatus:default:bosma_7".to_string()],
            assigned_item_groups: Vec::new(),
        })
        .await
        .expect("assignment");
    let admin_token = session(&state, PrincipalRole::Admin).await;
    let worker_token = session_for(&state, PrincipalRole::Aparatchi, "worker-wip-scope").await;
    let roll_service = state.production_maps.clone();
    let router = build_router(state);

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin_token,
            &two_apparatus_order_map_json(
                "zakaz-wip-scope",
                "WIP scope order",
                "9402",
                "apparatus:default:bosma_7",
                "apparatus:default:asset-007",
            ),
        ))
        .await
        .expect("save map");
    assert_eq!(saved.status(), StatusCode::OK);

    provision_test_qolip(&router, &admin_token, "zakaz-wip-scope").await;

    let started = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &with_test_qolip(
                r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_id":"zakaz-wip-scope",
                "action":"start"
            }"#,
                "zakaz-wip-scope",
            ),
        ))
        .await
        .expect("start first");
    assert_eq!(started.status(), StatusCode::OK);

    let paused = router
        .clone()
        .oneshot(roll_request(&roll_service, &worker_token,
            r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_id":"zakaz-wip-scope",
                "action":"pause",
                "produced_qty":100,
                "uom":"kg"
            }"#,
        ).await)
        .await
        .expect("pause first");
    assert_eq!(paused.status(), StatusCode::OK);

    let unscoped = router
        .clone()
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/wip-batches?status=waiting",
            &worker_token,
        ))
        .await
        .expect("unscoped wip");
    assert_eq!(unscoped.status(), StatusCode::FORBIDDEN);

    let unassigned = router
        .clone()
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/wip-batches?apparatus=apparatus%3Adefault%3Aasset-007&status=waiting",
            &worker_token,
        ))
        .await
        .expect("unassigned wip");
    assert_eq!(unassigned.status(), StatusCode::FORBIDDEN);

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin_token,
            &two_apparatus_order_map_json(
                "zakaz-other-wip",
                "Other order",
                "9410",
                "apparatus:default:bosma_9",
                "apparatus:default:asset-007",
            ),
        ))
        .await
        .unwrap();
    assert_eq!(saved.status(), StatusCode::OK);
    for endpoint in ["wip-batches", "opening-wip"] {
        for (order, expected) in [
            ("zakaz-wip-scope", StatusCode::OK),
            ("zakaz-other-wip", StatusCode::FORBIDDEN),
            ("missing-order", StatusCode::FORBIDDEN),
            ("", StatusCode::FORBIDDEN),
        ] {
            let response = router
                .clone()
                .oneshot(request(
                    "GET",
                    &format!(
                        "/v1/mobile/admin/production-maps/{endpoint}?status=all&order_id={order}"
                    ),
                    &worker_token,
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), expected, "{endpoint}: {order}");
        }
    }
    for method in ["POST", "DELETE"] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                method,
                "/v1/mobile/admin/production-maps/opening-wip",
                &worker_token,
                r#"{"order_id":"zakaz-wip-scope"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn producer_history_pages_owned_output_and_keeps_order_read_authorization() {
    use crate::core::production_map::{OrderProgressBatch, ProductionMapStorePort};
    let mut state = test_state();
    let store = Arc::new(MemoryProductionMapStore::new());
    state.production_maps = production_map_service_with_store(&state, store.clone());
    let producer = "apparatus:default:bosma_7";
    let downstream = "apparatus:default:asset-007";
    let worker_ref = "producer-history-worker";
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: worker_ref.into(),
            role_id: "aparatchi".into(),
            assigned_apparatus: vec![producer.into()],
            assigned_item_groups: vec![],
        })
        .await
        .unwrap();
    let order = "zakaz-producer-history-route";
    state
        .production_maps
        .upsert_map(
            serde_json::from_str(&two_apparatus_order_map_json(
                order,
                "Producer history",
                "9450",
                producer,
                downstream,
            ))
            .unwrap(),
        )
        .await
        .unwrap();
    for (id, apparatus, owner) in [
        ("b-owned", producer, worker_ref),
        ("a-owned-free", producer, worker_ref),
        ("z-other-stage", downstream, worker_ref),
        ("z-other-worker", producer, "someone-else"),
    ] {
        let batch: OrderProgressBatch = serde_json::from_value(serde_json::json!({
            "batch_id":id,"session_id":"history-run","apparatus":apparatus,"order_id":order,
            "action":"complete","status":"completed","produced_qty":10,"uom":"m",
        "started_at_unix":1,"completed_at_unix":2,"label_item_code":"HISTORY",
        "label_item_name":"History","executor_name":"Worker","worker_display_name":"Worker",
        "payload_json":{},
            "qr_payload":format!("qr-{id}"),"worker_ref":owner,"worker_role":"aparatchi",
            "wip_status":if id == "a-owned-free" {"waiting"} else {"processed"},
            "current_apparatus":downstream,"next_apparatus":downstream,
        }))
        .unwrap();
        store.put_order_progress_batch(batch).await.unwrap();
    }
    let token = session_for(&state, PrincipalRole::Aparatchi, worker_ref).await;
    let router = build_router(state);
    let base = format!(
        "/v1/mobile/admin/production-maps/wip-batches?order_id={order}&producer_apparatus={producer}&own_worker=true&status=all&limit=1"
    );
    let response = router
        .clone()
        .oneshot(request("GET", &base, &token))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let first = json_body(response).await;
    assert_eq!(first["batches"].as_array().unwrap().len(), 1);
    assert_eq!(first["batches"][0]["batch_id"], "b-owned");
    assert_eq!(first["batches"][0]["current_apparatus"], downstream);
    assert_eq!(first["next_before_batch_id"], "b-owned");
    let response = router
        .clone()
        .oneshot(request(
            "GET",
            &format!("{base}&before_batch_id=b-owned"),
            &token,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let second = json_body(response).await;
    assert_eq!(second["batches"][0]["batch_id"], "a-owned-free");
    let shared = base.replace("&own_worker=true", "").replace("&limit=1", "&limit=20");
    let response = router.clone().oneshot(request("GET", &shared, &token)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let shared = json_body(response).await;
    let shared = shared["batches"].as_array().unwrap();
    assert_eq!(shared.len(), 3);
    assert!(shared.iter().any(|batch| batch["worker_ref"] == "someone-else"));
    assert!(shared.iter().all(|batch| batch["apparatus"] == producer));
    // Neither a caller-supplied worker ref nor the cursor can widen ownership.
    let response = router
        .clone()
        .oneshot(request(
            "GET",
            &format!("{base}&worker_ref=someone-else"),
            &token,
        ))
        .await
        .unwrap();
    assert_eq!(
        json_body(response).await["batches"][0]["worker_ref"],
        worker_ref
    );
    let forbidden = base.replace(order, "unknown-order");
    let response = router
        .clone()
        .oneshot(request("GET", &forbidden, &token))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let unscoped = format!(
        "/v1/mobile/admin/production-maps/wip-batches?producer_apparatus={producer}&own_worker=true&status=all"
    );
    let response = router
        .oneshot(request("GET", &unscoped, &token))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn completed_history_uses_assigned_apparatus_not_original_worker() {
    use crate::core::production_map::{
        ApparatusQueueActionEvent, ApparatusQueuePolicy, ProductionMapStorePort, QueueActionActor,
        queue_state::{ApparatusQueueAction as Action, ApparatusQueueOrderState as State},
    };
    let mut state = test_state();
    let store = Arc::new(MemoryProductionMapStore::new());
    state.production_maps = production_map_service_with_store(&state, store.clone());
    let assigned = "apparatus:default:asset-007";
    let foreign = "apparatus:default:asset-010";
    let worker = "next-shift-history-worker";
    state.admin.upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
        principal_role: PrincipalRole::Aparatchi, principal_ref: worker.into(),
        role_id: "aparatchi".into(), assigned_apparatus: vec![assigned.into()],
        assigned_item_groups: vec![],
    }).await.unwrap();
    for (apparatus, owner) in [(assigned, "previous-shift"), (foreign, worker)] {
        store.append_apparatus_queue_action_event(ApparatusQueueActionEvent {
            event_id: format!("history-{apparatus}"), apparatus: apparatus.into(),
            order_id: "zakaz-shared-history".into(), stage_node_id: "history-stage".into(),
            action: Action::Complete, from_state: State::InProgress, to_state: State::Completed,
            policy: ApparatusQueuePolicy::FreePick,
            actor: QueueActionActor { role: "aparatchi".into(), ref_: owner.into(), display_name: owner.into() },
            assigned_apparatus: vec![apparatus.into()], payload_json: serde_json::json!({}),
        }).await.unwrap();
    }
    let token = session_for(&state, PrincipalRole::Aparatchi, worker).await;
    let response = build_router(state).oneshot(request(
        "GET", "/v1/mobile/admin/production-maps/completed-orders", &token,
    )).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    let orders = body["completed_orders"].as_array().unwrap();
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0]["apparatus"], assigned);
    assert_eq!(orders[0]["order_id"], "zakaz-shared-history");
}
