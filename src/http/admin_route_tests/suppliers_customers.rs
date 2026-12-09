use super::*;

#[tokio::test]
async fn item_cover_upload_checks_permissions_and_payload() {
    let state = test_state();
    let admin = session(&state, PrincipalRole::Admin).await;
    let sales = session(&state, PrincipalRole::SalesManager).await;
    let app = build_router(state);
    let uri = "/v1/mobile/admin/items/image?code=ITEM-001&expected_image_id=";
    for (token, status) in [
        (&sales, StatusCode::FORBIDDEN),
        (&admin, StatusCode::BAD_REQUEST),
    ] {
        let mut req = request("PUT", uri, token);
        *req.body_mut() = Body::from("not an image");
        let response = app.clone().oneshot(req).await.unwrap();
        assert_eq!(response.status(), status);
        if status == StatusCode::BAD_REQUEST {
            assert_eq!(json_body(response).await["error"], "item_cover_invalid_image");
        }
    }
    let mut large = request("PUT", uri, &admin);
    *large.body_mut() = Body::from(vec![0; 6 * 1024 * 1024 + 1]);
    let response = app.oneshot(large).await.unwrap();
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn admin_suppliers_page_filters_removed_and_counts_blocked_like_go() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let response = build_router(state)
        .oneshot(request("GET", "/v1/mobile/admin/suppliers", &token))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let value = json_body(response).await;
    assert_eq!(value["summary"]["total_suppliers"], 3);
    assert_eq!(value["summary"]["active_suppliers"], 1);
    assert_eq!(value["summary"]["blocked_suppliers"], 2);
    assert_eq!(value["suppliers"].as_array().expect("suppliers").len(), 2);
    assert_eq!(value["suppliers"][0]["ref"], "SUP-001");
    assert_eq!(value["suppliers"][0]["assigned_item_count"], 2);
    assert_eq!(value["customers"][0]["ref"], "CUST-001");
}

#[tokio::test]
async fn admin_supplier_detail_omits_login_code_and_returns_assigned_items() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let response = build_router(state)
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/suppliers/detail?ref=SUP-001",
            &token,
        ))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let value = json_body(response).await;
    assert_eq!(value["ref"], "SUP-001");
    assert!(value.get("code").is_none());
    assert_eq!(value["assigned_items"][0]["code"], "ITEM-001");
}

#[tokio::test]
async fn supplier_directory_read_does_not_disclose_credentials_or_grant_code_management() {
    let mut state = test_state();
    let roles = Arc::new(MemoryRoleDefinitionStore::new());
    roles.put_role_definition(RoleDefinition {
        id: "supplier-reader".into(),
        label: "Supplier directory reader".into(),
        base_role: None,
        system: false,
        capability_codes: vec!["party.supplier.read".into()],
    }).await.unwrap();
    roles.put_role_assignment(RoleAssignment {
        principal_role: PrincipalRole::Brigader,
        principal_ref: "directory-reader".into(),
        role_id: "supplier-reader".into(),
        assigned_apparatus: vec![],
        assigned_item_groups: vec![],
    }).await.unwrap();
    state.admin = state.admin.clone().with_role_store(roles);
    let token = session_for(&state, PrincipalRole::Brigader, "directory-reader").await;
    let app = build_router(state);
    let page = app.clone().oneshot(request("GET", "/v1/mobile/admin/suppliers", &token)).await.unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let value = json_body(page).await;
    let settings = value["settings"].as_object().unwrap();
    assert_eq!(settings.len(), 2);
    assert_eq!(settings["default_target_warehouse"], "Stores - CH");
    assert!(settings["default_uom"].is_string());

    let detail = app.clone().oneshot(request(
        "GET", "/v1/mobile/admin/suppliers/detail?ref=SUP-001", &token,
    )).await.unwrap();
    assert_eq!(detail.status(), StatusCode::OK);
    let detail = json_body(detail).await;
    assert_eq!(detail["ref"], "SUP-001");
    assert!(detail.get("code").is_none());
    let denied = app.oneshot(request(
        "POST", "/v1/mobile/admin/suppliers/code/regenerate?ref=SUP-001", &token,
    )).await.unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn admin_supplier_detail_uses_permission_fallback_like_go() {
    let mut state = test_state();
    state.admin = AdminService::new(&state.config)
        .with_read_port(Arc::new(AssignedItemsErrorReadPort::permission()))
        .with_write_port(Arc::new(FakeAdminReadPort))
        .with_state_port(Arc::new(FakeAdminStatePort::new()));
    let token = session(&state, PrincipalRole::Admin).await;

    let response = build_router(state)
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/suppliers/detail?ref=SUP-001",
            &token,
        ))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let value = json_body(response).await;
    assert_eq!(value["assigned_items"].as_array().expect("items").len(), 2);
    assert_eq!(value["assigned_items"][0]["code"], "ITEM-001");
}

#[tokio::test]
async fn admin_assigned_supplier_items_permission_without_cache_is_empty_like_go() {
    let mut state = test_state();
    state.admin = AdminService::new(&state.config)
        .with_read_port(Arc::new(AssignedItemsErrorReadPort::permission()))
        .with_write_port(Arc::new(FakeAdminReadPort))
        .with_state_port(Arc::new(FakeAdminStatePort::new()));
    let token = session(&state, PrincipalRole::Admin).await;

    let response = build_router(state)
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/suppliers/items/assigned?ref=SUP-002",
            &token,
        ))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        json_body(response)
            .await
            .as_array()
            .expect("items")
            .is_empty()
    );
}

#[tokio::test]
async fn admin_customers_and_items_read_like_go() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let customers = build_router(state.clone())
        .oneshot(request("GET", "/v1/mobile/admin/customers/list", &token))
        .await
        .expect("response");
    assert_eq!(customers.status(), StatusCode::OK);
    assert_eq!(json_body(customers).await[0]["ref"], "CUST-001");

    let items = build_router(state.clone())
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/items?q=rice&limit=5&offset=1",
            &token,
        ))
        .await
        .expect("response");
    assert_eq!(items.status(), StatusCode::OK);
    assert_eq!(json_body(items).await[0]["item_group"], "Products");

    let group_items = build_router(state.clone())
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/items?group=Products&limit=5",
            &token,
        ))
        .await
        .expect("response");
    assert_eq!(group_items.status(), StatusCode::OK);
    let group_items = json_body(group_items).await;
    assert_eq!(group_items[0]["code"], "ITEM-001");
    assert_eq!(group_items[0]["customer_names"][0], "Customer One");

    let groups = build_router(state)
        .oneshot(request("GET", "/v1/mobile/admin/item-groups", &token))
        .await
        .expect("response");
    assert_eq!(groups.status(), StatusCode::OK);
    assert_eq!(json_body(groups).await[0], "All Item Groups");
}

#[tokio::test]
async fn admin_finished_product_search_includes_combos_before_pagination_when_requested() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;
    let app = build_router(state);
    let base = "/v1/mobile/admin/items?group=tayyor%20mahsulot&q=combo-picker-fixture&limit=1";

    for (suffix, expected, cover) in [
        ("", "A-FINISHED", None),
        ("&include_combos=true", "A-FINISHED", None),
        ("&include_combos=true&offset=1", "B-COMBO", None),
        ("&include_images=true", "A-FINISHED", Some("cover-A-FINISHED")),
        (
            "&include_images=true&include_combos=true&offset=1",
            "B-COMBO",
            None,
        ),
    ] {
        let response = app
            .clone()
            .oneshot(request("GET", &format!("{base}{suffix}"), &token))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let items = json_body(response).await;
        assert_eq!(items.as_array().unwrap().len(), 1);
        assert_eq!(items[0]["code"], expected);
        assert_eq!(
            items[0].get("cover_image_id").and_then(|id| id.as_str()),
            cover
        );
    }
}

#[tokio::test]
async fn admin_customer_list_passes_query_to_read_port() {
    let mut state = test_state();
    let seen_query = Arc::new(Mutex::new(String::new()));
    state.admin = AdminService::new(&state.config)
        .with_read_port(Arc::new(QueryCaptureReadPort {
            seen_query: seen_query.clone(),
        }))
        .with_state_port(Arc::new(FakeAdminStatePort::new()));
    let token = session(&state, PrincipalRole::Admin).await;

    let response = build_router(state)
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/customers/list?q=ali&limit=5&offset=2",
            &token,
        ))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await[0]["ref"], "CUST-QUERY");
    assert_eq!(&*seen_query.lock().await, "ali");
}
