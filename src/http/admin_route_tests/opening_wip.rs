use super::*;

const LAMINATION_ID: &str = "apparatus:default:asset-007";

#[tokio::test]
async fn opening_wip_admin_delete_requires_confirmation_and_audits_exactly_once() {
    let state = test_state();
    let admin_token = session(&state, PrincipalRole::Admin).await;
    let worker = session_for(&state, PrincipalRole::Aparatchi, "worker").await;
    let login = state.sessions.get(&admin_token).await.unwrap();
    state
        .sessions
        .update_with_device(
            &admin_token,
            login,
            Some(crate::core::session::models::DeviceInfo {
                id: "device_01020304050607080910".into(),
                model: "Galaxy A55".into(),
                os: "Android 15".into(),
                app_version: "2.8".into(),
                ..Default::default()
            }),
        )
        .await
        .unwrap();
    let router = build_router(state);
    let order_id = "zakaz-opening-wip-query-delete";

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin_token,
            &laminatsiya_order_map_json(order_id, 900.0),
        ))
        .await
        .expect("save map");
    assert_eq!(saved.status(), StatusCode::OK);

    let created = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip",
            &admin_token,
            &format!(
                r#"{{
                    "idempotency_key":"opening-wip-query-delete-request",
                    "order_id":"{order_id}",
                    "entry_apparatus":"{LAMINATION_ID}",
                    "current_location":"{LAMINATION_ID}",
                    "batches":[{{
                        "quantity_basis":"measured",
                        "finished_goods_meter":100.0,
                        "finished_goods_kg":12.0,
                        "bobina_kg":1.0
                    }}]
                }}"#
            ),
        ))
        .await
        .expect("create Opening WIP");
    let created_status = created.status();
    let created_body = json_body(created).await;
    assert_eq!(created_status, StatusCode::OK, "{created_body:?}");
    let batch_id = created_body["record"]["batches"][0]["batch_id"]
        .as_str()
        .expect("batch id");
    let delete_uri = format!("/v1/mobile/admin/production-maps/opening-wip?batch_id={batch_id}");

    let qr = &created_body["record"]["batches"][0]["qr_payload"];
    let input = serde_json::json!({"order_id":order_id,"qr_payload":qr,"reason":"Wrong weight",
        "confirmed":true,"source":"long_press"});
    let audit_uri = "/v1/mobile/admin/production-maps/opening-wip/audit";
    let devices = router
        .clone()
        .oneshot(request("GET", "/v1/mobile/auth/devices", &admin_token))
        .await
        .unwrap();
    let device_id = json_body(devices).await["sessions"][0]["device_id"].clone();
    let rename = |name: &str| {
        request_with_body(
            "POST",
            "/v1/mobile/auth/devices",
            &admin_token,
            &serde_json::json!({"action":"rename","name":name,"device_id":device_id}).to_string(),
        )
    };
    assert_eq!(
        router
            .clone()
            .oneshot(rename("Doston"))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    let cancel = |body: &serde_json::Value| {
        let mut req = request_with_body("DELETE", &delete_uri, &admin_token, &body.to_string());
        req.extensions_mut()
            .insert("192.0.2.44:3241".parse::<std::net::SocketAddr>().unwrap());
        req.headers_mut()
            .insert("idempotency-key", "test-cancel-001".parse().unwrap());
        req.headers_mut()
            .insert("x-forwarded-for", "192.0.2.45".parse().unwrap());
        req
    };
    let bare = router
        .clone()
        .oneshot(request("DELETE", &delete_uri, &admin_token))
        .await
        .unwrap();
    assert_eq!(bare.status(), StatusCode::BAD_REQUEST);
    for (key, value) in [
        ("confirmed", serde_json::json!(false)),
        ("reason", serde_json::json!("  ")),
        ("batch_id", serde_json::json!("other")),
        ("actor_ref", serde_json::json!("spoofed")),
        ("order_id", serde_json::json!("other")),
        ("qr_payload", serde_json::json!("wrong")),
    ] {
        let mut bad = input.clone();
        bad[key] = value;
        let response = router.clone().oneshot(cancel(&bad)).await.unwrap();
        assert!(response.status().is_client_error(), "{key}");
    }
    for method in ["GET", "DELETE"] {
        let req = if method == "GET" {
            request(method, audit_uri, &worker)
        } else {
            request_with_body(method, &delete_uri, &worker, &input.to_string())
        };
        assert_eq!(
            router.clone().oneshot(req).await.unwrap().status(),
            StatusCode::FORBIDDEN
        );
    }
    let before = router
        .clone()
        .oneshot(request("GET", audit_uri, &admin_token))
        .await
        .unwrap();
    assert_eq!(json_body(before).await["records"], serde_json::json!([]));
    let (deleted, repeated) = tokio::join!(
        router.clone().oneshot(cancel(&input)),
        router.clone().oneshot(cancel(&input))
    );
    let deleted = deleted.unwrap();
    let deleted_status = deleted.status();
    let deleted_body = json_body(deleted).await;
    assert_eq!(deleted_status, StatusCode::OK, "{deleted_body:?}");
    assert_eq!(deleted_body["batch"]["wip_status"], "void");
    assert_eq!(deleted_body["intake"]["status"], "cancelled");
    assert_eq!(repeated.unwrap().status(), StatusCode::OK);
    assert_eq!(
        router
            .clone()
            .oneshot(rename("New name"))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    let after = router
        .clone()
        .oneshot(request("GET", audit_uri, &admin_token))
        .await
        .unwrap();
    let audit = json_body(after).await;
    assert_eq!(audit["records"].as_array().unwrap().len(), 1);
    let row = &audit["records"][0];
    for (key, value) in [
        ("action_type", "opening_wip_cancel"),
        ("batch_id", batch_id),
        ("order_id", order_id),
        ("request_id", "test-cancel-001"),
        ("actor_ref", "admin"),
        ("actor_role", "admin"),
        ("actor_display_name", "Admin"),
        ("reason", "Wrong weight"),
        ("source", "long_press"),
        ("device_name", "Doston"),
        ("device_model", "Galaxy A55"),
        ("app_version", "2.8"),
        ("platform", "android"),
        ("ip_address", "192.0.2.44"),
        ("previous_status", "waiting"),
        ("new_status", "void"),
    ] {
        assert_eq!(row[key], value, "{key}");
    }
    assert_eq!(row["qr_payload"], *qr);
    assert_eq!(row["confirmed"], true);
    assert_eq!(row["created_at"], deleted_body["batch"]["updated_at_unix"]);
    assert!(!audit.to_string().contains(&admin_token));
    assert!(!audit.to_string().contains("device_01020304050607080910"));
    assert!(row["action_id"].as_str().unwrap().len() >= 16);
    let devices = router
        .clone()
        .oneshot(request("GET", "/v1/mobile/auth/devices", &admin_token))
        .await
        .unwrap();
    let devices = json_body(devices).await;
    for key in ["device_id", "session_id"] {
        assert!(row[key].is_string());
        assert_eq!(row[key], devices["sessions"][0][key]);
    }
    let earlier = router
        .clone()
        .oneshot(request(
            "GET",
            &format!("{audit_uri}?before={}", row["sequence"]),
            &admin_token,
        ))
        .await
        .unwrap();
    assert_eq!(json_body(earlier).await["records"], serde_json::json!([]));

    let scan = serde_json::json!({"qr_payload":qr, "batch_id":batch_id,
        "apparatus":LAMINATION_ID, "order_id":order_id});
    for endpoint in ["qr/report", "lookup"] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                "POST",
                &format!("/v1/mobile/admin/production-maps/opening-wip/{endpoint}"),
                &admin_token,
                &scan.to_string(),
            ))
            .await
            .unwrap();
        let status = response.status();
        let body = json_body(response).await;
        assert_eq!(status, StatusCode::CONFLICT, "{endpoint}: {body}");
        assert_eq!(body["error"], "opening_wip_void");
        let detail = &body["opening_wip_void"];
        assert_eq!(detail["order_id"], order_id);
        assert_eq!(detail["finished_goods_meter"], 100.0);
        assert_eq!(detail["net_kg"], 11.0);
        assert_eq!(
            detail["voided_at_unix"],
            deleted_body["batch"]["updated_at_unix"]
        );
        assert!(detail["voided_at_unix"].as_i64().unwrap() > 0);
        assert_eq!(detail["voided_by_display_name"], "Admin");
        assert_eq!(detail["voided_by_role"], "admin");
        assert!(detail.get("voided_by_ref").is_none());
        for key in ["reason", "device_id", "session_id", "ip_address"] {
            assert!(detail.get(key).is_none());
        }
        assert!(body.get("record").is_none() && body.get("batch").is_none());
    }
    for (endpoint, request_body, code) in [
        (
            "qr/report",
            serde_json::json!({"qr_payload":"UNKNOWN"}),
            "opening_wip_qr_not_found",
        ),
        (
            "lookup",
            serde_json::json!({"qr_payload":qr, "batch_id":"other",
            "apparatus":LAMINATION_ID, "order_id":order_id}),
            "opening_wip_qr_mismatch",
        ),
        ("print", scan, "progress_batch_not_found"),
    ] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                "POST",
                &format!("/v1/mobile/admin/production-maps/opening-wip/{endpoint}"),
                &admin_token,
                &request_body.to_string(),
            ))
            .await
            .unwrap();
        assert!(response.status().is_client_error());
        let body = json_body(response).await;
        assert_eq!(body["error"], code, "{body}");
        assert!(body.get("opening_wip_void").is_none());
    }
}

#[tokio::test]
async fn opening_wip_qr_report_finds_batch_without_apparatus_or_order() {
    let state = test_state();
    let admin_token = session(&state, PrincipalRole::Admin).await;
    let router = build_router(state);
    let order_id = "zakaz-opening-wip-qr-report";

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin_token,
            &laminatsiya_order_map_json(order_id, 900.0),
        ))
        .await
        .expect("save map");
    assert_eq!(saved.status(), StatusCode::OK);

    let created = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip",
            &admin_token,
            &format!(
                r#"{{
                    "idempotency_key":"opening-wip-qr-report-request",
                    "order_id":"{order_id}",
                    "entry_apparatus":"{LAMINATION_ID}",
                    "current_location":"{LAMINATION_ID}",
                    "batches":[{{
                        "quantity_basis":"measured",
                        "finished_goods_meter":100.0,
                        "finished_goods_kg":12.0,
                        "bobina_kg":1.0
                    }}]
                }}"#
            ),
        ))
        .await
        .expect("create Opening WIP");
    let created_status = created.status();
    let created_body = json_body(created).await;
    assert_eq!(created_status, StatusCode::OK, "{created_body:?}");
    let qr_payload = created_body["record"]["batches"][0]["qr_payload"]
        .as_str()
        .expect("Opening WIP QR")
        .to_string();

    let report = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip/qr/report",
            &admin_token,
            &format!(r#"{{"qr_payload":"{qr_payload}"}}"#),
        ))
        .await
        .expect("Opening WIP QR report");
    let report_status = report.status();
    let report_body = json_body(report).await;
    assert_eq!(report_status, StatusCode::OK, "{report_body:?}");
    assert_eq!(report_body["ok"], true);
    assert_eq!(report_body["record"]["intake"]["order_id"], order_id);
    assert_eq!(
        report_body["record"]["batches"][0]["qr_payload"],
        qr_payload
    );
    assert_eq!(report_body["record"]["batches"][0]["wip_status"], "waiting");
    assert!(report_body["record"]["batches"][0]["wip_usage"].is_null());
}

#[tokio::test]
async fn opening_wip_worker_lookup_is_qr_exact_and_apparatus_scoped() {
    let state = test_state();
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "opening-wip-worker".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec![LAMINATION_ID.to_string()],
            assigned_item_groups: Vec::new(),
        })
        .await
        .expect("worker assignment");
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "opening-wip-other-worker".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec!["apparatus:default:bosma_7".to_string()],
            assigned_item_groups: Vec::new(),
        })
        .await
        .expect("other worker assignment");
    let admin_token = session(&state, PrincipalRole::Admin).await;
    let worker_token = session_for(&state, PrincipalRole::Aparatchi, "opening-wip-worker").await;
    let other_worker_token =
        session_for(&state, PrincipalRole::Aparatchi, "opening-wip-other-worker").await;
    let router = build_router(state);
    let order_id = "zakaz-opening-wip-worker-lookup";

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin_token,
            &pechat_order_map_json_with_dims(
                order_id,
                "Opening WIP worker lookup",
                "OWIP-LOOKUP",
                LAMINATION_ID,
                1,
                900.0,
            ),
        ))
        .await
        .expect("save map");
    assert_eq!(saved.status(), StatusCode::OK);

    let mismatched_location = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip",
            &admin_token,
            &format!(
                r#"{{
                    "idempotency_key":"opening-wip-location-mismatch",
                    "order_id":"{order_id}",
                    "entry_apparatus":"{LAMINATION_ID}",
                    "current_location":"apparatus:default:asset-008",
                    "batches":[{{
                        "quantity_basis":"measured",
                        "finished_goods_meter":100.0,
                        "finished_goods_kg":12.0,
                        "bobina_kg":1.0
                    }}]
                }}"#
            ),
        ))
        .await
        .expect("reject mismatched Opening WIP location");
    assert_eq!(mismatched_location.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(mismatched_location).await["error"],
        "opening_wip_location_mismatch"
    );

    let created = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip",
            &admin_token,
            &format!(
                r#"{{
                    "idempotency_key":"opening-wip-worker-lookup-request",
                    "order_id":"{order_id}",
                    "entry_apparatus":"{LAMINATION_ID}",
                    "current_location":"{LAMINATION_ID}",
                    "batches":[{{
                        "quantity_basis":"measured",
                        "finished_goods_meter":100.0,
                        "finished_goods_kg":12.0,
                        "bobina_kg":1.0
                    }}]
                }}"#
            ),
        ))
        .await
        .expect("create Opening WIP");
    let created_status = created.status();
    let created_body = json_body(created).await;
    assert_eq!(created_status, StatusCode::OK, "{created_body:?}");
    let batch_id = created_body["record"]["batches"][0]["batch_id"]
        .as_str()
        .expect("batch id");
    let qr_payload = created_body["record"]["batches"][0]["qr_payload"]
        .as_str()
        .expect("qr payload");
    for (id, qr, expected) in [
        (batch_id, "wrong-qr", StatusCode::NOT_FOUND),
        ("wrong-id", qr_payload, StatusCode::NOT_FOUND),
        (batch_id, qr_payload, StatusCode::OK),
    ] {
        let body = serde_json::json!({
            "batch_id": id,
            "qr_payload": qr,
            "print_transport": "offline",
            "printer": "godex",
            "print_mode": "label"
        });
        let print = router
            .clone()
            .oneshot(request_with_body(
                "POST",
                "/v1/mobile/admin/production-maps/opening-wip/print",
                &admin_token,
                &body.to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(print.status(), expected);
        let response = json_body(print).await;
        if expected == StatusCode::OK {
            assert_eq!(response["batch"]["batch_id"], batch_id);
            assert_eq!(response["print"]["qr_payload"], qr_payload);
        } else {
            assert_eq!(response["error"], "progress_batch_not_found");
            assert!(response.get("print").is_none());
        }
    }

    let lookup_body = format!(
        r#"{{
            "apparatus":"{LAMINATION_ID}",
            "order_id":"{order_id}",
            "batch_id":"{batch_id}",
            "qr_payload":"{qr_payload}"
        }}"#
    );

    let history_url =
        format!("/v1/mobile/admin/production-maps/opening-wip?order_id={order_id}&status=all");
    let history = router
        .clone()
        .oneshot(request("GET", &history_url, &worker_token))
        .await
        .unwrap();
    assert_eq!(history.status(), StatusCode::OK);
    assert_eq!(
        json_body(history).await["records"][0]["batches"][0]["qr_payload"],
        qr_payload
    );
    let denied = router
        .clone()
        .oneshot(request("GET", &history_url, &other_worker_token))
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);

    let candidates = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip/lookup",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"{LAMINATION_ID}",
                    "order_id":"{order_id}",
                    "qr_payload":""
                }}"#
            ),
        ))
        .await
        .expect("worker candidates");
    let candidates_status = candidates.status();
    let candidates_response = json_body(candidates).await;
    assert_eq!(candidates_status, StatusCode::OK, "{candidates_response:?}");
    assert_eq!(
        candidates_response["batches"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(candidates_response["batches"][0]["batch_id"], batch_id);
    assert_eq!(candidates_response["batches"][0]["qr_payload"], qr_payload);

    let lookup = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip/lookup",
            &worker_token,
            &lookup_body,
        ))
        .await
        .expect("worker lookup");
    let lookup_status = lookup.status();
    let lookup_response = json_body(lookup).await;
    assert_eq!(lookup_status, StatusCode::OK, "{lookup_response:?}");
    assert_eq!(lookup_response["batch"]["batch_id"], batch_id);
    assert_eq!(lookup_response["batch"]["qr_payload"], qr_payload);

    let wrong_order = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip/lookup",
            &worker_token,
            &lookup_body.replace(order_id, "zakaz-other"),
        ))
        .await
        .expect("wrong order lookup");
    assert_eq!(wrong_order.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(wrong_order).await["error"],
        "opening_wip_qr_mismatch"
    );

    let wrong_worker = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip/lookup",
            &other_worker_token,
            &lookup_body,
        ))
        .await
        .expect("unassigned worker lookup");
    assert_eq!(wrong_worker.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(wrong_worker).await["error"],
        "apparatus_not_assigned"
    );

    let list = router
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/opening-wip?status=waiting",
            &worker_token,
        ))
        .await
        .expect("unscoped worker list denied");
    assert_eq!(list.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn opening_wip_from_print_source_reopens_completed_lamination() {
    let state = test_state();
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "opening-wip-source-worker".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec![LAMINATION_ID.to_string()],
            assigned_item_groups: Vec::new(),
        })
        .await
        .expect("lamination worker assignment");
    let admin_token = session(&state, PrincipalRole::Admin).await;
    let worker_token = session_for(
        &state,
        PrincipalRole::Aparatchi,
        "opening-wip-source-worker",
    )
    .await;
    let router = build_router(state);
    let order_id = "zakaz-opening-wip-print-source";

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &admin_token,
            &two_apparatus_order_map_json(
                order_id,
                "Opening WIP print to lamination",
                "OWIP-SOURCE",
                "apparatus:default:bosma_7",
                LAMINATION_ID,
            ),
        ))
        .await
        .expect("save print to lamination map");
    assert_eq!(saved.status(), StatusCode::OK);

    let sequence = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/sequence",
            &admin_token,
            &format!(
                r#"{{
                    "apparatus":"{LAMINATION_ID}",
                    "order_ids":["{order_id}"]
                }}"#
            ),
        ))
        .await
        .expect("set lamination sequence");
    assert_eq!(sequence.status(), StatusCode::OK);

    let created = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip",
            &admin_token,
            &format!(
                r#"{{
                    "idempotency_key":"opening-wip-print-source-request",
                    "order_id":"{order_id}",
                    "source_apparatus":"apparatus:default:bosma_7",
                    "source_stage_node_id":"first",
                    "batches":[{{
                        "quantity_basis":"measured",
                        "finished_goods_meter":100.0,
                        "finished_goods_kg":12.0,
                        "bobina_kg":1.0
                    }}]
                }}"#
            ),
        ))
        .await
        .expect("create Opening WIP from print source");
    let created_status = created.status();
    let created_body = json_body(created).await;
    assert_eq!(created_status, StatusCode::OK, "{created_body:?}");
    let intake = &created_body["record"]["intake"];
    assert_eq!(intake["entry_apparatus"], "apparatus:default:bosma_7");
    assert_eq!(intake["source_apparatus"], "apparatus:default:bosma_7");
    assert_eq!(intake["source_operation"], "print");
    assert_eq!(intake["current_location"], "");
    assert_eq!(intake["resume_apparatus"], "");
    assert_eq!(intake["resume_stage_node_id"], "first");
    let batch_id = created_body["record"]["batches"][0]["batch_id"]
        .as_str()
        .expect("Opening WIP batch ID");
    let qr_payload = created_body["record"]["batches"][0]["qr_payload"]
        .as_str()
        .expect("Opening WIP QR");

    let snapshot = router
        .clone()
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/sequence",
            &worker_token,
        ))
        .await
        .expect("lamination queue snapshot");
    let snapshot_status = snapshot.status();
    let snapshot_body = json_body(snapshot).await;
    assert_eq!(snapshot_status, StatusCode::OK, "{snapshot_body:?}");
    let control = &snapshot_body["queue_action_controls"][LAMINATION_ID][order_id];
    assert_eq!(control["interaction"]["opening_wip_mode"], "scan_required");
    assert_eq!(control["interaction"]["previous_wip_mode"], "not_required");
    assert!(
        control["allowed_actions"]
            .as_array()
            .expect("allowed actions")
            .iter()
            .any(|action| action == "start")
    );

    let lookup = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip/lookup",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"{LAMINATION_ID}",
                    "order_id":"{order_id}",
                    "batch_id":"{batch_id}",
                    "qr_payload":"{qr_payload}"
                }}"#
            ),
        ))
        .await
        .expect("lookup print-source QR at lamination");
    let lookup_status = lookup.status();
    let lookup_body = json_body(lookup).await;
    assert_eq!(lookup_status, StatusCode::OK, "{lookup_body:?}");
    assert_eq!(lookup_body["batch"]["batch_id"], batch_id);
    assert_eq!(lookup_body["batch"]["qr_payload"], qr_payload);

    let start_without_qr = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"{LAMINATION_ID}",
                    "order_id":"{order_id}",
                    "action":"start"
                }}"#
            ),
        ))
        .await
        .expect("reject unscanned Opening WIP start");
    let start_without_qr_status = start_without_qr.status();
    let start_without_qr_body = json_body(start_without_qr).await;
    assert_eq!(
        start_without_qr_status,
        StatusCode::BAD_REQUEST,
        "{start_without_qr_body:?}"
    );
    assert_eq!(start_without_qr_body["error"], "progress_qr_required");

    let started = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"{LAMINATION_ID}",
                    "order_id":"{order_id}",
                    "action":"start",
                    "qr_payload":"{qr_payload}"
                }}"#
            ),
        ))
        .await
        .expect("start lamination from Opening WIP QR");
    let started_status = started.status();
    let started_body = json_body(started).await;
    assert_eq!(started_status, StatusCode::OK, "{started_body:?}");
    assert_eq!(started_body["states"][order_id], "in_progress");
    assert_eq!(started_body["work_activity"]["worker_role"], "aparatchi");
    assert_eq!(started_body["work_activity"]["worker_ref"], started_body["session"]["worker_ref"]);
    assert_eq!(started_body["work_activity"]["state"], "in_progress");
    let scan = router.clone().oneshot(request_with_body(
        "POST", "/v1/mobile/admin/production-maps/opening-wip/qr/report", &worker_token,
        &serde_json::json!({"qr_payload": qr_payload}).to_string(),
    )).await.unwrap();
    assert_eq!(scan.status(), StatusCode::OK);
    let scan = json_body(scan).await;
    let usage = &scan["record"]["batches"][0]["wip_usage"];
    assert_eq!(usage["status"], "in_use");
    assert_eq!(usage["worker_name"], "Admin");
    assert!(!usage["apparatus_name"].as_str().unwrap().is_empty());
    assert!(usage["at_unix"].as_i64().unwrap() > 0);

    let activity_snapshot = router.clone().oneshot(request(
        "GET", "/v1/mobile/admin/production-maps/sequence", &admin_token,
    )).await.expect("worker activity in shared snapshot");
    assert_eq!(activity_snapshot.status(), StatusCode::OK);
    let activity_snapshot = json_body(activity_snapshot).await;
    assert_eq!(activity_snapshot["queue_action_controls"][LAMINATION_ID][order_id]["work_activity"],
        started_body["work_activity"], "mutation and cached REST snapshot must agree for every viewer");

    let in_use = router
        .clone()
        .oneshot(request(
            "GET",
            &format!(
                "/v1/mobile/admin/production-maps/opening-wip?order_id={order_id}&status=in_use"
            ),
            &admin_token,
        ))
        .await
        .expect("Opening WIP in-use state");
    let in_use_status = in_use.status();
    let in_use_body = json_body(in_use).await;
    assert_eq!(in_use_status, StatusCode::OK, "{in_use_body:?}");
    assert_eq!(
        in_use_body["records"][0]["batches"][0]["wip_status"],
        "in_use"
    );
    assert_eq!(
        in_use_body["records"][0]["batches"][0]["used_by_apparatus"],
        LAMINATION_ID
    );

    let completed = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"{LAMINATION_ID}",
                    "order_id":"{order_id}",
                    "action":"complete",
                    "finished_goods_meter":100.0,
                    "finished_goods_kg":12.0,
                    "lamination_print_leftover_rolls":0.5,
                    "lamination_film_leftover_rolls":0.5,
                    "total_waste":0.5,
                    "uom":"m"
                }}"#
            ),
        ))
        .await
        .expect("complete lamination from Opening WIP QR");
    let completed_status = completed.status();
    let completed_body = json_body(completed).await;
    assert_eq!(completed_status, StatusCode::OK, "{completed_body:?}");
    assert_eq!(completed_body["states"][order_id], "completed");

    let scan = router.clone().oneshot(request_with_body(
        "POST", "/v1/mobile/admin/production-maps/opening-wip/qr/report", &worker_token,
        &serde_json::json!({"qr_payload": qr_payload}).to_string(),
    )).await.unwrap();
    assert_eq!(scan.status(), StatusCode::OK);
    let scan = json_body(scan).await;
    let usage = &scan["record"]["batches"][0]["wip_usage"];
    assert_eq!(usage["status"], "processed");
    assert_eq!(usage["worker_name"], "Admin");
    assert!(!usage["apparatus_name"].as_str().unwrap().is_empty());
    assert!(usage["at_unix"].as_i64().unwrap() > 0);

    let repeated = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/opening-wip",
            &admin_token,
            &format!(
                r#"{{
                    "idempotency_key":"opening-wip-print-source-request-again",
                    "order_id":"{order_id}",
                    "source_apparatus":"apparatus:default:bosma_7",
                    "source_stage_node_id":"first",
                    "batches":[{{
                        "quantity_basis":"measured",
                        "finished_goods_meter":100.0,
                        "finished_goods_kg":12.0,
                        "bobina_kg":1.0
                    }}]
                }}"#
            ),
        ))
        .await
        .expect("create another Opening WIP from the same print source");
    let repeated_status = repeated.status();
    let repeated_body = json_body(repeated).await;
    assert_eq!(repeated_status, StatusCode::OK, "{repeated_body:?}");
    let repeated_qr = repeated_body["record"]["batches"][0]["qr_payload"]
        .as_str()
        .expect("repeated Opening WIP QR");

    let reopened_snapshot = router
        .clone()
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/sequence",
            &worker_token,
        ))
        .await
        .expect("reopened lamination queue snapshot");
    let reopened_snapshot_status = reopened_snapshot.status();
    let reopened_snapshot_body = json_body(reopened_snapshot).await;
    assert_eq!(
        reopened_snapshot_status,
        StatusCode::OK,
        "{reopened_snapshot_body:?}"
    );
    let reopened_control =
        &reopened_snapshot_body["queue_action_controls"][LAMINATION_ID][order_id];
    assert_eq!(reopened_control["state"], "pending");
    assert_eq!(
        reopened_control["interaction"]["opening_wip_mode"],
        "scan_required"
    );

    let restarted = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"{LAMINATION_ID}",
                    "order_id":"{order_id}",
                    "action":"start",
                    "qr_payload":"{repeated_qr}"
                }}"#
            ),
        ))
        .await
        .expect("restart completed lamination from repeated Opening WIP QR");
    let restarted_status = restarted.status();
    let restarted_body = json_body(restarted).await;
    assert_eq!(restarted_status, StatusCode::OK, "{restarted_body:?}");
    assert_eq!(restarted_body["states"][order_id], "in_progress");

    let recompleted = router
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &format!(
                r#"{{
                    "apparatus":"{LAMINATION_ID}",
                    "order_id":"{order_id}",
                    "action":"complete",
                    "finished_goods_meter":100.0,
                    "finished_goods_kg":12.0,
                    "lamination_print_leftover_rolls":0.5,
                    "lamination_film_leftover_rolls":0.5,
                    "total_waste":0.5,
                    "uom":"m"
                }}"#
            ),
        ))
        .await
        .expect("complete reopened lamination");
    let recompleted_status = recompleted.status();
    let recompleted_body = json_body(recompleted).await;
    assert_eq!(recompleted_status, StatusCode::OK, "{recompleted_body:?}");
    assert_eq!(recompleted_body["states"][order_id], "completed");
}
