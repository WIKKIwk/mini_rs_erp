use super::*;

#[tokio::test]
async fn director_reads_plans_without_operational_or_account_writes() {
    let state = test_state();
    let token = session_for(&state, PrincipalRole::Director, "director_1").await;
    let app = build_router(state.clone());
    for path in ["admin/apparatus", "admin/production-maps/sequence",
        "admin/production-maps/order-page?view=orders&limit=20"] {
        let res = app.clone().oneshot(request("GET", &format!("/v1/mobile/{path}"), &token)).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{path}: {}", json_body(res).await);
    }
    for path in ["admin/users/list?role=worker", "qolip/blocks", "qolip/locations?block=A"] {
        let res = app.clone().oneshot(request("GET", &format!("/v1/mobile/{path}"), &token)).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{path}: {}", json_body(res).await);
    }
    let before = state.production_maps.live_snapshot_shared().await.unwrap();
    for (method, path) in [
        ("POST", "admin/production-maps/queue-action"), ("PUT", "admin/production-maps"),
        ("GET", "admin/roles"), ("POST", "admin/system-users"),
        ("POST", "admin/workers/code/regenerate"), ("PUT", "admin/warehouses"),
        ("POST", "qolip/locations"), ("POST", "preparation/production/order/note"),
        ("GET", "admin/users/list?role=customer"),
    ] {
        let res = app.clone().oneshot(request(method, &format!("/v1/mobile/{path}"), &token)).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "{path}");
    }
    let other = session_for(&state, PrincipalRole::SalesManager, "sales_2").await;
    for path in ["director/stock", "director/preparation?master_ref=other", "preparation/production/orders?master_ref=other"] {
        let res = app.clone().oneshot(request("GET", &format!("/v1/mobile/{path}"), &other)).await.unwrap();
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
    let denied = app.clone().oneshot(request_with_body("POST", users, &brigader, body)).await.unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    let created = app.clone().oneshot(request_with_body("POST", users, &admin, body)).await.unwrap();
    assert_eq!(created.status(), StatusCode::OK);
    let user = json_body(created).await;
    let id = user["id"].as_str().unwrap();
    assert!(id.starts_with("director_"));
    let code_path = format!("{users}/code/regenerate?id={id}");
    for (method, path) in [
        ("POST", code_path.clone()),
        ("GET", format!("{users}/detail?id={id}")),
        ("GET", format!("{users}?role=director")),
        ("POST", format!("/v1/mobile/admin/workers/code/regenerate?id={id}")),
    ] {
        let denied = app.clone().oneshot(request(method, &path, &brigader)).await.unwrap();
        assert_eq!(denied.status(), StatusCode::FORBIDDEN, "{path}");
    }
    let issued = app.clone().oneshot(request("POST", &code_path, &admin)).await.unwrap();
    assert_eq!(issued.status(), StatusCode::OK);
    let issued = json_body(issued).await;
    let code = issued["code"].as_str().unwrap();
    assert!(code.starts_with("98"));
    let login = serde_json::json!({"phone":"+998907771122", "code":code}).to_string();
    let res = app.oneshot(request_with_body("POST", "/v1/mobile/auth/login", "", &login)).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let login = json_body(res).await;
    assert_eq!(login["profile"]["role"], "director");
    assert_eq!(login["profile"]["ref"], id);
    let caps = login["capabilities"].as_array().unwrap();
    assert!(caps.contains(&serde_json::json!("director.access")));
    assert!(!caps.contains(&serde_json::json!("admin.access")));
}
