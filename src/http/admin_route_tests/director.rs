use super::*;

#[tokio::test]
async fn director_reads_plans_without_operational_or_account_writes() {
    let state = test_state();
    let token = session_for(&state, PrincipalRole::Director, "director_1").await;
    let app = build_router(state.clone());
    for path in [
        "admin/apparatus",
        "admin/production-maps/sequence",
        "admin/production-maps/order-page?view=orders&limit=20",
    ] {
        let res = app
            .clone()
            .oneshot(request("GET", &format!("/v1/mobile/{path}"), &token))
            .await
            .unwrap();
        assert_eq!(
            res.status(),
            StatusCode::OK,
            "{path}: {}",
            json_body(res).await
        );
    }
    for path in [
        "admin/users/list?role=worker",
        "qolip/blocks",
        "qolip/locations?block=A",
    ] {
        let res = app
            .clone()
            .oneshot(request("GET", &format!("/v1/mobile/{path}"), &token))
            .await
            .unwrap();
        assert_eq!(
            res.status(),
            StatusCode::OK,
            "{path}: {}",
            json_body(res).await
        );
    }
    let before = state.production_maps.live_snapshot_shared().await.unwrap();
    for (method, path) in [
        ("POST", "admin/production-maps/queue-action"),
        ("PUT", "admin/production-maps"),
        ("GET", "admin/roles"),
        ("POST", "admin/system-users"),
        ("POST", "admin/workers/code/regenerate"),
        ("PUT", "admin/warehouses"),
        ("POST", "qolip/locations"),
        ("POST", "preparation/production/order/note"),
        ("GET", "admin/users/list?role=customer"),
    ] {
        let res = app
            .clone()
            .oneshot(request(method, &format!("/v1/mobile/{path}"), &token))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "{path}");
    }
    let other = session_for(&state, PrincipalRole::SalesManager, "sales_2").await;
    for path in [
        "director/stock",
        "director/preparation?master_ref=other",
        "preparation/production/orders?master_ref=other",
    ] {
        let res = app
            .clone()
            .oneshot(request("GET", &format!("/v1/mobile/{path}"), &other))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "{path}");
    }
    let after = state.production_maps.live_snapshot_shared().await.unwrap();
    assert_eq!(before.queue_states, after.queue_states);
    assert_eq!(before.sequences, after.sequences);
}

#[tokio::test]
async fn director_account_and_code_are_managed_by_admin_only() {
    let state = test_state();
    let admin = session(&state, PrincipalRole::Admin).await;
    let brigader = session_for(&state, PrincipalRole::Brigader, "brigader_1").await;
    let app = build_router(state);
    let body = r#"{"role":"director","name":"Director One","phone":"+998907771122"}"#;
    let users = "/v1/mobile/admin/system-users";
    let denied = app
        .clone()
        .oneshot(request_with_body("POST", users, &brigader, body))
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    let created = app
        .clone()
        .oneshot(request_with_body("POST", users, &admin, body))
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::OK);
    let user = json_body(created).await;
    let id = user["id"].as_str().unwrap();
    assert!(id.starts_with("director_"));
    let code_path = format!("{users}/code/regenerate?id={id}");
    for (method, path) in [
        ("POST", code_path.clone()),
        ("GET", format!("{users}/detail?id={id}")),
        ("GET", format!("{users}?role=director")),
        (
            "POST",
            format!("/v1/mobile/admin/workers/code/regenerate?id={id}"),
        ),
    ] {
        let denied = app
            .clone()
            .oneshot(request(method, &path, &brigader))
            .await
            .unwrap();
        assert_eq!(denied.status(), StatusCode::FORBIDDEN, "{path}");
    }
    let issued = app
        .clone()
        .oneshot(request("POST", &code_path, &admin))
        .await
        .unwrap();
    assert_eq!(issued.status(), StatusCode::OK);
    let issued = json_body(issued).await;
    let code = issued["code"].as_str().unwrap();
    assert!(code.starts_with("98"));
    let login = serde_json::json!({"phone":"+998907771122", "code":code}).to_string();
    let res = app
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/auth/login",
            "",
            &login,
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let login = json_body(res).await;
    assert_eq!(login["profile"]["role"], "director");
    assert_eq!(login["profile"]["ref"], id);
    let caps = login["capabilities"].as_array().unwrap();
    assert!(caps.contains(&serde_json::json!("director.access")));
    assert!(!caps.contains(&serde_json::json!("admin.access")));
}

#[tokio::test]
async fn hr_account_and_code_are_managed_by_admin_only() {
    check_system_account("hr", "99").await;
}

#[tokio::test]
async fn otk_account_and_code_are_managed_by_admin_only() {
    check_system_account("otk", "89").await;
}

async fn check_system_account(role: &str, prefix: &str) {
    let state = test_state();
    let admin = session(&state, PrincipalRole::Admin).await;
    let brigader = session_for(&state, PrincipalRole::Brigader, "brigader_1").await;
    let app = build_router(state);
    let body = serde_json::json!({"role":role,"name":"Test One","phone":"+998907771122"}).to_string();
    let users = "/v1/mobile/admin/system-users";
    let denied = app
        .clone()
        .oneshot(request_with_body("POST", users, &brigader, &body))
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    let created = app
        .clone()
        .oneshot(request_with_body("POST", users, &admin, &body))
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::OK);
    let user = json_body(created).await;
    let id = user["id"].as_str().unwrap();
    assert!(id.starts_with(&format!("{role}_")));
    let code_path = format!("{users}/code/regenerate?id={id}");
    for (method, path) in [
        ("POST", code_path.clone()),
        ("GET", format!("{users}/detail?id={id}")),
        ("GET", format!("{users}?role={role}")),
        (
            "POST",
            format!("/v1/mobile/admin/workers/code/regenerate?id={id}"),
        ),
    ] {
        let denied = app
            .clone()
            .oneshot(request(method, &path, &brigader))
            .await
            .unwrap();
        assert_eq!(denied.status(), StatusCode::FORBIDDEN, "{path}");
    }
    let issued = app
        .clone()
        .oneshot(request("POST", &code_path, &admin))
        .await
        .unwrap();
    assert_eq!(issued.status(), StatusCode::OK);
    let issued = json_body(issued).await;
    let code = issued["code"].as_str().unwrap();
    assert!(code.starts_with(prefix));
    let login = serde_json::json!({"phone":"+998907771122", "code":code}).to_string();
    let res = app
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/auth/login",
            "",
            &login,
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let login = json_body(res).await;
    assert_eq!(login["profile"]["role"], role);
    assert_eq!(login["profile"]["ref"], id);
    let caps = login["capabilities"].as_array().unwrap();
    assert!(caps.contains(&serde_json::json!(format!("{role}.access"))));
    assert!(!caps.contains(&serde_json::json!("admin.access")));
}

#[tokio::test]
async fn hr_and_director_separate_personnel_edits_from_management_reads() {
    let state = test_state();
    let hr = session_for(&state, PrincipalRole::Hr, "hr_1").await;
    let director = session_for(&state, PrincipalRole::Director, "director_1").await;
    let operator = session_for(&state, PrincipalRole::Aparatchi, "worker_1").await;
    let app = build_router(state);
    for (actor, method, resource) in [
        (&director, "POST", "people/card"),
        (&director, "POST", "people/incident"),
        (&hr, "GET", "director/metrics"),
        (&hr, "GET", "admin/users/list"),
        (&hr, "POST", "admin/system-users"),
        (&operator, "GET", "people/staff"),
    ] {
        let res = app
            .clone()
            .oneshot(request(method, &format!("/v1/mobile/{resource}"), actor))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "{resource}");
    }
    for (resource, body) in [
        (
            "card",
            r#"{"id":"a","role":"worker","birth_date":"2025-02-29","revision":0,"area":"qadoq","department":"A","position":"","name":"A","work_date":"2020-01-01","photo":""}"#,
        ),
        (
            "incident",
            r#"{"description":"","place":"A","id":"test-incident","area":"qadoq","occurred_at":"2023-01-01T00:00:00Z","action":""}"#,
        ),
    ] {
        let res = app
            .clone()
            .oneshot(request_with_body(
                "POST",
                &format!("/v1/mobile/people/{resource}"),
                &hr,
                body,
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn director_settings_require_explicit_scope_and_current_director() {
    let state = test_state();
    let director = session_for(&state, PrincipalRole::Director, "director_1").await;
    let master = session_for(&state, PrincipalRole::TayyorlovMasteri, "master_1").await;
    let app = build_router(state);
    let settings = "/v1/mobile/preparation/apparatus-settings";
    let scoped = format!("{settings}?master_ref=master_1&section_id=s");
    for (token, path) in [
        (&director, settings),
        (&master, scoped.as_str()),
        (&director, scoped.as_str()),
    ] {
        for method in ["GET", "PATCH"] {
            let req = if method == "GET" {
                request(method, path, token)
            } else {
                request_with_body(method, path, token, r#"{"worker_required":true}"#)
            };
            assert_eq!(
                app.clone().oneshot(req).await.unwrap().status(),
                StatusCode::FORBIDDEN
            );
        }
    }
    let path = "/v1/mobile/director/sections";
    let invalid = r#"{"name":"  ","masters":[],"materials":[],"locked":false,"archived":false}"#;
    for (token, expected) in [
        (&master, StatusCode::FORBIDDEN),
        (&director, StatusCode::BAD_REQUEST),
    ] {
        let res = app
            .clone()
            .oneshot(request_with_body("POST", path, token, invalid))
            .await
            .unwrap();
        assert_eq!(res.status(), expected);
    }
}

#[tokio::test]
async fn director_workspace_rejects_missing_membership_and_unrelated_actions() {
    let state = test_state();
    let director = session_for(&state, PrincipalRole::Director, "director_1").await;
    let master = session_for(&state, PrincipalRole::TayyorlovMasteri, "master_1").await;
    let app = build_router(state.clone());
    for (token, method, path) in [
        (&director, "GET", "preparation/snapshot"),
        (&director, "POST", "preparation/receipts"),
        (&director, "GET", "admin/inventory/transfers"),
        (&director, "POST", "preparation/opening-wip"),
        (&director, "POST", "admin/system-users"),
        (&master, "GET", "preparation/snapshot"),
    ] {
        let mut req = request_with_body(method, &format!("/v1/mobile/{path}"), token,
            r#"{"request_id":"test-no-access","item_code":"CPP","warehouse":"A","kg":"1"}"#);
        req.headers_mut().insert("x-preparation-section", "missing".parse().unwrap());
        req.headers_mut().insert("x-preparation-master", "master_1".parse().unwrap());
        let response = app.clone().oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{path}");
    }
    assert_eq!(state.sessions.get(&director).await.unwrap().role, PrincipalRole::Director);
}

#[tokio::test]
async fn admin_material_responsibilities_are_read_only() {
    let state = test_state();
    let admin = session(&state, PrincipalRole::Admin).await;
    let app = build_router(state);
    let path = "/v1/mobile/admin/preparation/responsibilities?principal_ref=m&material_id=pe";
    for method in ["POST", "DELETE"] {
        let response = app.clone().oneshot(request_with_body(
            method, path, &admin, r#"{"principal_ref":"m","material_id":"pe"}"#,
        )).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED, "{method}");
    }
    let response = app.oneshot(request_with_body(
        "POST", "/v1/mobile/director/sections", &admin,
        r#"{"name":"CPP","masters":["m"],"materials":["pe"],"locked":false,"archived":false}"#,
    )).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn director_qadoq_reuses_brigader_without_changing_identity() {
    use serde_json::json;
    let state = test_state();
    let token = session_for(&state, PrincipalRole::Director, "director_1").await;
    let worker = session_for(&state, PrincipalRole::Aparatchi, "worker_1").await;
    let app = build_router(state.clone());
    let profile = app
        .clone()
        .oneshot(request("GET", "/v1/mobile/director/qadoq", &token))
        .await
        .unwrap();
    assert_eq!(profile.status(), StatusCode::OK);
    let data = json_body(profile).await;
    assert_eq!(data["ref"], "director_1");
    assert_eq!(
        data["capabilities"],
        json!(crate::core::authz::capability_codes_for_role(
            PrincipalRole::Brigader
        ))
    );

    let path = "/v1/mobile/admin/production-maps/paddons/management-settings";
    let put = |actor: &str| {
        request_with_body(
            "PUT",
            path,
            actor,
            r#"{"free_movement_enabled":true,"worker_visibility_enabled":true}"#,
        )
    };
    let scoped = |mut req: axum::extract::Request| {
        req.headers_mut()
            .insert("x-director-workspace", "qadoq".parse().unwrap());
        app.clone().oneshot(req)
    };
    assert_eq!(
        app.clone().oneshot(put(&token)).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        scoped(put(&worker)).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
    let mut mixed = put(&token);
    mixed
        .headers_mut()
        .insert("x-preparation-master", "m".parse().unwrap());
    assert_eq!(scoped(mixed).await.unwrap().status(), StatusCode::FORBIDDEN);
    for path in [
        "admin/system/monitor",
        "admin/push-config",
        "preparation/orders",
        "director/sections",
    ] {
        let response = scoped(request("GET", &format!("/v1/mobile/{path}"), &token))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{path}");
    }
    assert_eq!(scoped(put(&token)).await.unwrap().status(), StatusCode::OK);
    for path in [
        "admin/users/list?role=customer",
        "admin/apparatus/options",
        "admin/suppliers/summary",
        "admin/production-maps/sequence",
        "admin/production-maps/wip-batches",
        "admin/production-maps/completion-requests",
        "admin/calculate-materials",
        "admin/roles",
        "admin/capabilities",
        "admin/role-assignments",
        "admin/workers",
        "admin/factory-locations",
        "admin/item-groups",
        "admin/items/uoms",
        "admin/warehouses",
        "admin/production-maps/order-page?view=orders&limit=20",
    ] {
        let response = scoped(request("GET", &format!("/v1/mobile/{path}"), &token))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{path}");
    }
    let map: serde_json::Value = serde_json::from_str(&pechat_order_map_json(
        "zakaz-7791",
        "Qadoq order",
        "7791",
        "apparatus:default:bosma_8",
    ))
    .unwrap();
    let body = json!({"map":map,"template":{
        "name":"Qadoq product","product":"Qadoq product","customer":"Customer One",
        "frame_product_size_mm":635,"frame_count":1,"first_layer_material":"pet","first_layer_micron":"12"
    }}).to_string();
    let saved = scoped(request_with_body(
        "PUT",
        "/v1/mobile/admin/production-maps/with-order",
        &token,
        &body,
    ))
    .await
    .unwrap();
    assert_eq!(saved.status(), StatusCode::OK, "{}", json_body(saved).await);
    assert_eq!(
        app.clone().oneshot(put(&token)).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
    let owner = state.sessions.get(&token).await.unwrap();
    assert_eq!(owner.role, PrincipalRole::Director);
    assert_eq!(owner.ref_, "director_1");
}
