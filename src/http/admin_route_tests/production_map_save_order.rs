use super::*;

#[derive(Default)]
struct OrderCreatorSink(Mutex<Vec<crate::core::production_map::QueueActionActor>>);

#[async_trait]
impl MiniOrderSink for OrderCreatorSink {
    fn enabled(&self) -> bool {
        true
    }

    async fn create_order_atomic(
        &self,
        order: &crate::core::mini_orders::NewProductionOrder,
    ) -> Result<Option<CalculateOrderTemplate>, crate::core::production_map::ProductionMapError>
    {
        assert_eq!(order.map.standard_print_side, None);
        assert_eq!(order.document_order_number.as_deref(), Some("0007-AB/26"));
        self.0.lock().await.push(order.created_by.clone());
        Ok(None)
    }

    async fn save_order(
        &self,
        _: &crate::core::production_map::ProductionMapDefinition,
        _: &CalculateOrderTemplate,
    ) -> Result<(), MiniOrderError> {
        unreachable!()
    }
}

#[tokio::test]
async fn order_creator_comes_from_the_authenticated_principal_for_all_creator_roles() {
    for (role, code) in [
        (PrincipalRole::Admin, "admin"),
        (PrincipalRole::Brigader, "brigader"),
        (PrincipalRole::SalesManager, "sales_manager"),
    ] {
        let mut state = test_state();
        let sink = Arc::new(OrderCreatorSink::default());
        state.production_orders = sink.clone();
        let token = session_for(&state, role, "original-user").await;
        let mut map: serde_json::Value = serde_json::from_str(&pechat_order_map_json(
            "zakaz-draft-creator",
            "Creator order",
            "7777",
            "apparatus:default:bosma_8",
        ))
        .unwrap();
        map["standard_print_side"] = false.into();
        let body = serde_json::json!({
            "map": map,
            "document_order_number": " 0007-AB/26 ",
            "created_by": {"role":"admin", "ref":"imposter", "display_name":"Imposter"},
            "template": {
                "name":"Creator order", "product":"Creator order",
                "frame_product_size_mm":635, "frame_count":1,
                "first_layer_material":"pet", "first_layer_micron":"12"
            }
        });
        let response = build_router(state)
            .oneshot(request_with_body(
                "PUT",
                "/v1/mobile/admin/production-maps/with-order",
                &token,
                &body.to_string(),
            ))
            .await
            .unwrap();
        let status = response.status();
        let body = json_body(response).await;
        assert_eq!(status, StatusCode::OK, "{code}: {body}");
        assert!(body["saved"]["map"]["standard_print_side"].is_null());
        assert_eq!(
            *sink.0.lock().await,
            [crate::core::production_map::QueueActionActor {
                role: code.into(),
                ref_: "original-user".into(),
                display_name: "Admin".into(),
            }]
        );
    }
}

#[tokio::test]
async fn production_map_save_with_order_rejects_package_for_rulon_only() {
    for (status, expected) in [
        ("Rulon", StatusCode::BAD_REQUEST),
        (" RULON ", StatusCode::BAD_REQUEST),
        ("Paket", StatusCode::OK),
    ] {
        let state = test_state();
        let token = session(&state, PrincipalRole::Admin).await;
        let map: serde_json::Value = serde_json::from_str(&pechat_order_map_json(
            "zakaz-7788",
            "Order type routing",
            "7788",
            "apparatus:default:paket",
        ))
        .unwrap();
        let body = serde_json::json!({
            "map": map,
            "template": {
                "name": "Order type routing",
                "product": "Order type routing",
                "status": status,
                "frame_product_size_mm": 635,
                "frame_count": 1,
                "first_layer_material": "pet",
                "first_layer_micron": "12"
            }
        });
        let response = build_router(state.clone())
            .oneshot(request_with_body(
                "PUT",
                "/v1/mobile/admin/production-maps/with-order",
                &token,
                &body.to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), expected, "order type: {status}");
        let value = json_body(response).await;
        if expected == StatusCode::BAD_REQUEST {
            assert_eq!(value["error"], "rulon_order_package_not_allowed");
            assert!(
                state.production_maps.raw_map("zakaz-7788").await.unwrap().is_none()
            );
        } else {
            assert_eq!(value["ok"], true);
            assert!(
                state.production_maps.raw_map("zakaz-7788").await.unwrap().is_some()
            );
        }
    }
}

#[tokio::test]
async fn production_map_save_with_order_saves_map_and_template() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let mut map_json: serde_json::Value = serde_json::from_str(&pechat_order_map_json(
        "zakaz-7777",
        "Atomic zakaz",
        "7777",
        "apparatus:default:bosma_8",
    )).unwrap();
    map_json["duplicate_rezka_labels"] = true.into();
    map_json["standard_print_side"] = false.into();
    let body = format!(
        r#"{{
            "map":{map_json},
            "template":{{
                "name":"atomic mahsulot",
                "product":"atomic mahsulot",
                "customer":"555 kukuruz",
                "frame_product_size_mm":635,
                "frame_count":1,
                "waste_percent":5,
                "first_layer_material":"pet",
                "first_layer_micron":"12",
                "second_layer_material":"pe oq",
                "second_layer_micron":"30"
            }}
        }}"#
    );
    let response = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body,
        ))
        .await
        .expect("save with order");
    assert_eq!(response.status(), StatusCode::OK);
    let value = json_body(response).await;
    assert_eq!(value["ok"], true);
    assert_eq!(value["saved"]["map"]["id"], "zakaz-7777");
    assert_eq!(value["saved"]["map"]["customer_name"], "555 kukuruz");
    assert_eq!(value["saved"]["map"]["duplicate_rezka_labels"], true);
    assert_eq!(value["template"]["name"], "atomic mahsulot");
    let template_map_id = value["template"]["source_map_id"].as_str().unwrap();
    assert!(template_map_id.starts_with("template-"));
    assert_ne!(template_map_id, "template-zakaz-7777");
    let template_id = value["template"]["id"]
        .as_str()
        .expect("template id")
        .to_string();
    assert!(!template_id.is_empty());
    assert!(
        value["template"]["code"]
            .as_str()
            .map(|code| !code.trim().is_empty())
            .unwrap_or(false)
    );

    let fetched = build_router(state.clone())
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps?id=zakaz-7777",
            &token,
        ))
        .await
        .expect("fetch map by id");
    assert_eq!(fetched.status(), StatusCode::OK);
    let fetched_value = json_body(fetched).await;
    assert_eq!(fetched_value["map"]["id"], "zakaz-7777");
    assert_eq!(fetched_value["map"]["order_number"], "7777");
    assert_eq!(fetched_value["map"]["customer_name"], "555 kukuruz");
    assert!(fetched_value["map"]["standard_print_side"].is_null());

    let sequence = build_router(state.clone())
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/sequence",
            &token,
        ))
        .await
        .expect("fetch sequence customer");
    assert_eq!(sequence.status(), StatusCode::OK);
    let sequence_value = json_body(sequence).await;
    assert_eq!(
        sequence_value["order_customers"]["zakaz-7777"],
        "555 kukuruz"
    );

    let fetched_template_map = build_router(state.clone())
        .oneshot(request(
            "GET",
            &format!("/v1/mobile/admin/production-maps?id={template_map_id}"),
            &token,
        ))
        .await
        .expect("fetch template map by id");
    assert_eq!(fetched_template_map.status(), StatusCode::OK);
    let fetched_template_value = json_body(fetched_template_map).await;
    assert_eq!(fetched_template_value["map"]["id"], template_map_id);
    assert!(fetched_template_value["map"].get("duplicate_rezka_labels").is_none());
    assert!(fetched_template_value["map"].get("standard_print_side").is_none());
    assert_eq!(
        fetched_template_value["map"]["order_number"]
            .as_str()
            .unwrap_or(""),
        ""
    );

    let mut legacy_map = fetched_value["map"].clone();
    legacy_map.as_object_mut().unwrap().remove("duplicate_rezka_labels");
    legacy_map.as_object_mut().unwrap().remove("standard_print_side");
    let legacy_save = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &token,
            &legacy_map.to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(legacy_save.status(), StatusCode::OK);
    let legacy_value = json_body(legacy_save).await;
    assert_eq!(legacy_value["map"]["duplicate_rezka_labels"], true);
    assert!(legacy_value["map"]["standard_print_side"].is_null());

    let mut edited_template = fetched_template_value["map"].clone();
    edited_template["nodes"][0]["title"] = serde_json::json!("Template v2 start");
    let edited = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &token,
            &edited_template.to_string(),
        ))
        .await
        .expect("edit template independently");
    assert_eq!(edited.status(), StatusCode::OK);
    let order_after_edit = build_router(state.clone())
        .oneshot(request("GET", "/v1/mobile/admin/production-maps?id=zakaz-7777", &token))
        .await
        .expect("order after template edit");
    assert_eq!(json_body(order_after_edit).await["map"], fetched_value["map"]);

    let cleanup_body = format!(r#"{{"id":"{template_id}"}}"#);
    let cleanup = build_router(state)
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/calculate/orders/delete",
            &token,
            &cleanup_body,
        ))
        .await
        .expect("cleanup");
    assert_eq!(cleanup.status(), StatusCode::OK);
}

#[tokio::test]
async fn production_map_auto_open_reuses_automatic_routing_and_saves_order() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;
    let body = serde_json::json!({
        "duplicate_rezka_labels": true,
        "standard_print_side": false,
        "template": {
            "id": "reusable-template",
            "variant_id": "reusable-template",
            "code": "Z-1234",
            "name": "automatic mahsulot",
            "product": "automatic mahsulot",
            "customer": "555 kukuruz",
            "item_code": "AUTO-1",
            "status": "Rulon",
            "frame_product_size_mm": 635,
            "frame_count": 1,
            "waste_percent": 5,
            "roll_count": 7,
            "kg": 120,
            "production_options": {
                "print_method": "metal",
                "cold_glue": false
            },
            "first_layer_material": "pet",
            "first_layer_micron": "12"
        }
    });

    let response = build_router(state.clone())
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/auto-open",
            &token,
            &body.to_string(),
        ))
        .await
        .expect("automatic open");
    let status = response.status();
    let value = json_body(response).await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["ok"], true);
    assert_eq!(value["saved"]["map"]["id"], "zakaz-0001");
    assert_eq!(value["saved"]["map"]["order_number"], "0001");
    assert_eq!(value["saved"]["map"]["duplicate_rezka_labels"], true);
    assert!(value["saved"]["map"]["standard_print_side"].is_null());
    assert_eq!(value["template"]["order_number"], "0001");
    let template_map_id = value["template"]["source_map_id"].as_str().unwrap();
    assert!(template_map_id.starts_with("template-"));
    assert_ne!(template_map_id, "template-zakaz-0001");
    let template_map = state.production_maps.raw_map(template_map_id).await.unwrap().unwrap();
    assert_eq!(template_map.duplicate_rezka_labels, None);
    assert_eq!(template_map.standard_print_side, None);

    let mut next_body = body.clone();
    next_body.as_object_mut().unwrap().remove("duplicate_rezka_labels");
    next_body["standard_print_side"] = true.into();
    let next_response = build_router(state.clone())
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/auto-open",
            &token,
            &next_body.to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(next_response.status(), StatusCode::OK);
    let next = json_body(next_response).await;
    assert_eq!(next["saved"]["map"]["duplicate_rezka_labels"], false);
    assert!(next["saved"]["map"]["standard_print_side"].is_null());
    assert_ne!(next["saved"]["map"]["id"], value["saved"]["map"]["id"]);
    assert_eq!(state.production_maps.raw_map("zakaz-0001").await.unwrap().unwrap().duplicate_rezka_labels, Some(true));

    let nodes = value["saved"]["map"]["nodes"]
        .as_array()
        .expect("automatic map nodes");
    let print_nodes: Vec<_> = nodes
        .iter()
        .filter(|node| node["id"].as_str().unwrap_or("").starts_with("print_"))
        .collect();
    assert!(print_nodes.len() >= 2);
    assert!(print_nodes.iter().all(|node| {
        matches!(
            node["apparatus_id"].as_str(),
            Some("apparatus:default:bosma_7")
                | Some("apparatus:default:bosma_8")
                | Some("apparatus:default:bosma_9")
        )
    }));
    assert!(nodes.iter().any(|node| node["id"] == "final_cut_0"));
    assert!(!nodes.iter().any(|node| node["id"] == "laminate_0"));
}

#[tokio::test]
async fn production_map_save_with_order_accepts_mobile_decimal_roll_count() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;
    let mut map: serde_json::Value = serde_json::from_str(&pechat_order_map_json(
        "zakaz-decimal-roll-count",
        "Decimal roll count",
        "7701",
        "apparatus:default:bosma_8",
    ))
    .expect("map json");
    map["roll_count"] = serde_json::json!(7.0);
    let body = serde_json::json!({
        "map": map,
        "template": {
            "name": "decimal roll mahsulot",
            "product": "decimal roll mahsulot",
            "frame_product_size_mm": 635.0,
            "frame_count": 1.0,
            "waste_percent": 5.0,
            "roll_count": 7.0,
            "first_layer_material": "pet",
            "first_layer_micron": "12",
            "second_layer_material": "pe oq",
            "second_layer_micron": "30"
        }
    });

    let response = build_router(state)
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body.to_string(),
        ))
        .await
        .expect("save with order");
    let status = response.status();
    let value = json_body(response).await;

    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["saved"]["map"]["roll_count"], 7);
    assert_eq!(value["template"]["roll_count"], 7);
}

#[tokio::test]
async fn production_map_save_allocates_order_number_for_direct_and_atomic_saves() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let direct_map: serde_json::Value = serde_json::from_str(&pechat_order_map_json(
        "zakaz-draft-direct",
        "Direct auto zakaz",
        "",
        "apparatus:default:bosma_8",
    ))
    .expect("direct map json");
    let direct = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &token,
            &direct_map.to_string(),
        ))
        .await
        .expect("direct save");
    assert_eq!(direct.status(), StatusCode::OK);
    let direct_value = json_body(direct).await;
    assert_eq!(direct_value["map"]["id"], "zakaz-0001");
    assert_eq!(direct_value["map"]["code"], "0001");
    assert_eq!(direct_value["map"]["order_number"], "0001");

    let with_order_map: serde_json::Value = serde_json::from_str(&pechat_order_map_json(
        "zakaz-draft-with-order",
        "Atomic auto zakaz",
        "",
        "apparatus:default:bosma_8",
    ))
    .expect("with-order map json");
    let body = serde_json::json!({
        "map": with_order_map,
        "template": {
            "name": "atomic auto mahsulot",
            "product": "atomic auto mahsulot",
            "frame_product_size_mm": 635,
            "frame_count": 1,
            "waste_percent": 5,
            "first_layer_material": "pet",
            "first_layer_micron": "12",
            "second_layer_material": "pe oq",
            "second_layer_micron": "30"
        }
    });
    let with_order = build_router(state)
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body.to_string(),
        ))
        .await
        .expect("atomic save");
    assert_eq!(with_order.status(), StatusCode::OK);
    let with_order_value = json_body(with_order).await;
    assert_eq!(with_order_value["saved"]["map"]["id"], "zakaz-0002");
    assert_eq!(with_order_value["saved"]["map"]["code"], "0002");
    assert_eq!(with_order_value["saved"]["map"]["order_number"], "0002");
    assert_eq!(with_order_value["template"]["order_number"], "0002");
}

#[tokio::test]
async fn production_map_save_with_order_snapshots_rezka_frame_count_on_new_order() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;
    let mut map: serde_json::Value = serde_json::from_str(&production_order_map_json_with_product(
        "zakaz-7799",
        "Rezka snapshot order",
        "REZKA-7799",
        "7799",
        "apparatus:default:asset-010",
        7,
        1250.0,
    ))
    .expect("map json");
    map["nodes"][1]["rezka_frame_groups"] = serde_json::json!([1, 6]);
    let mut final_rezka = map["nodes"][1].clone();
    final_rezka["id"] = serde_json::json!("rezka-final");
    final_rezka
        .as_object_mut()
        .expect("final Rezka node")
        .remove("rezka_frame_groups");
    map["nodes"]
        .as_array_mut()
        .expect("nodes")
        .insert(2, final_rezka);
    map["edges"][1]["to"] = serde_json::json!("rezka-final");
    map["edges"]
        .as_array_mut()
        .expect("edges")
        .push(serde_json::json!({"from": "rezka-final", "to": "end"}));
    let template = serde_json::json!({
        "name": "rezka snapshot mahsulot",
        "product": "rezka snapshot mahsulot",
        "frame_product_size_mm": 635,
        "frame_count": 7,
        "waste_percent": 5,
        "first_layer_material": "pet",
        "first_layer_micron": "12",
        "second_layer_material": "pe oq",
        "second_layer_micron": "30"
    });
    let response = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &serde_json::json!({"map": map, "template": template}).to_string(),
        ))
        .await
        .expect("save with order");
    let response_status = response.status();
    let value = json_body(response).await;
    assert!(
        response_status == StatusCode::OK,
        "save with duplicate Rezka failed: {value:?}"
    );
    let rezka_nodes = value["saved"]["map"]["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .filter(|node| node["apparatus_id"] == "apparatus:default:asset-010")
        .collect::<Vec<_>>();
    assert_eq!(rezka_nodes.len(), 2);
    assert!(rezka_nodes.iter().all(|node| node["rezka_kadr_count"] == 7));
    assert_eq!(
        rezka_nodes[0]["rezka_frame_groups"],
        serde_json::json!([1, 6])
    );

    let second_template = serde_json::json!({
        "name": "rezka snapshot mahsulot",
        "product": "rezka snapshot mahsulot",
        "frame_product_size_mm": 635,
        "frame_count": 8,
        "waste_percent": 5,
        "first_layer_material": "pet",
        "first_layer_micron": "12",
        "second_layer_material": "pe oq",
        "second_layer_micron": "30"
    });
    let response = build_router(state)
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &serde_json::json!({
                "map": value["saved"]["map"].clone(),
                "template": second_template
            })
            .to_string(),
        ))
        .await
        .expect("edit order");
    assert_eq!(response.status(), StatusCode::OK);
    let edited = json_body(response).await;
    let edited_rezka_nodes = edited["saved"]["map"]["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .filter(|node| node["apparatus_id"] == "apparatus:default:asset-010")
        .collect::<Vec<_>>();
    assert_eq!(edited_rezka_nodes.len(), 2);
    assert!(
        edited_rezka_nodes
            .iter()
            .all(|node| node["rezka_kadr_count"] == 7)
    );
}

#[tokio::test]
async fn production_map_save_with_order_waits_for_database_and_rejects_failed_creation() {
    let sink = Arc::new(FakeProductionOrderSink::fail_after(Duration::from_millis(
        200,
    )));
    let mut state = test_state();
    state.production_orders = sink.clone();
    let token = session(&state, PrincipalRole::Admin).await;

    let map_json = pechat_order_map_json(
        "zakaz-7799",
        "Catalog zakaz",
        "7799",
        "apparatus:default:bosma_8",
    );
    let body = format!(
        r#"{{
            "map":{map_json},
            "template":{{
                "name":"mini mahsulot",
                "product":"mini mahsulot",
                "item_code":"ITEM-MINI",
                "frame_product_size_mm":635,
                "frame_count":1,
                "waste_percent":5,
                "roll_count":7,
                "first_layer_material":"pet",
                "first_layer_micron":"12",
                "second_layer_material":"pe oq",
                "second_layer_micron":"30",
                "kg":500
            }}
        }}"#
    );

    let response = tokio::time::timeout(
        Duration::from_secs(5),
        build_router(state.clone()).oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body,
        )),
    )
    .await
    .expect("database write must finish within the test deadline")
    .expect("save with order");

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(sink.calls.load(Ordering::SeqCst), 1);
    assert!(state.production_maps.maps().await.unwrap().is_empty());
    assert!(state.calculate_orders.list_all().await.unwrap().is_empty());
}

#[tokio::test]
async fn production_map_save_with_order_requires_calculation_for_persisted_orders() {
    let sink = Arc::new(FakeProductionOrderSink::fail_after(Duration::ZERO));
    let mut state = test_state();
    state.production_orders = sink.clone();
    let token = session(&state, PrincipalRole::Admin).await;
    let map = pechat_order_map_json(
        "zakaz-7798", "No calculation", "7798", "apparatus:default:bosma_8",
    );
    for (path, body) in [
        ("/v1/mobile/admin/production-maps/with-order", format!(r#"{{"map":{map}}}"#)),
        ("/v1/mobile/admin/production-maps", map),
    ] {
        let response = build_router(state.clone())
            .oneshot(request_with_body("PUT", path, &token, &body))
            .await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(json_body(response).await["error"].as_str().unwrap().contains("Calculate"));
    }
    assert_eq!(sink.calls.load(Ordering::SeqCst), 0);
    assert!(state.production_maps.maps().await.unwrap().is_empty());
}

#[tokio::test]
async fn production_map_save_with_order_recalculates_map_fields_from_template() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let mut map: serde_json::Value = serde_json::from_str(&pechat_order_map_json(
        "zakaz-7801",
        "Calculated zakaz",
        "7801",
        "apparatus:default:bosma_8",
    ))
    .expect("map json");
    map["width_mm"] = serde_json::json!(9999.0);
    map["order_kg"] = serde_json::json!(1.0);
    map["base_length"] = serde_json::json!(1.0);
    let body = serde_json::json!({
        "map": map,
        "template": {
            "name": "calculated mahsulot",
            "product": "calculated mahsulot",
            "item_code": "ITEM-CALC",
            "frame_product_size_mm": 635.0,
            "frame_count": 1.0,
            "waste_percent": 11.0,
            "roll_count": 7,
            "first_layer_material": "pet",
            "first_layer_micron": "12",
            "second_layer_material": "pe oq",
            "second_layer_micron": "30",
            "kg": 500.0
        }
    });

    let mut calculate_request = body["template"].clone();
    calculate_request["layers"] = serde_json::json!([
        { "material": "pet", "micron": "12" },
        { "material": "pe oq", "micron": "30" }
    ]);
    let calculated = build_router(state.clone())
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/calculate",
            &token,
            &calculate_request.to_string(),
        ))
        .await
        .expect("calculate with waste");
    let status = calculated.status();
    let calculation = json_body(calculated).await;
    assert_eq!(status, StatusCode::OK, "{calculation}");
    let expected_length = &calculation["results"][0]["rounded_length"];
    assert!(
        expected_length.as_f64().expect("planned length")
            > calculation["results"][0]["base_length"]
                .as_f64()
                .expect("net length")
    );

    let response = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body.to_string(),
        ))
        .await
        .expect("save with order");
    assert_eq!(response.status(), StatusCode::OK);
    let value = json_body(response).await;
    let saved_map = &value["saved"]["map"];
    assert_eq!(saved_map["width_mm"], serde_json::json!(650.0));
    assert_eq!(saved_map["order_kg"], serde_json::json!(500.0));
    assert_eq!(&saved_map["base_length"], expected_length);

    let fetched = build_router(state)
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps?id=zakaz-7801",
            &token,
        ))
        .await
        .expect("fetch map by id");
    assert_eq!(fetched.status(), StatusCode::OK);
    let fetched_value = json_body(fetched).await;
    assert_eq!(fetched_value["map"]["width_mm"], serde_json::json!(650.0));
    assert_eq!(fetched_value["map"]["order_kg"], serde_json::json!(500.0));
    assert_eq!(
        fetched_value["map"]["base_length"],
        saved_map["base_length"]
    );
}

#[tokio::test]
async fn production_map_save_with_order_accepts_flexo_width_with_edge_allowance() {
    let state = test_state();
    let mut flexo = TestApparatusSpec::print(
        "apparatus:default:asset-005",
        "Flexo pechat",
        crate::core::apparatus_standard::ProcessTechnology::Flexographic,
        Some(8),
    );
    flexo.min_web_width_mm = Some(400);
    flexo.max_web_width_mm = Some(800);
    state
        .apparatus
        .seed_for_test(
            ApparatusId::new("apparatus:default:asset-005").expect("Flexo apparatus id"),
            canonical_draft(&flexo),
        )
        .await
        .expect("seed Flexo apparatus");
    let token = session(&state, PrincipalRole::Admin).await;

    let map = pechat_order_map_json(
        "zakaz-flexo-815",
        "Flexo calculated zakaz",
        "7815",
        "apparatus:default:asset-005",
    );
    let body = serde_json::json!({
        "map": serde_json::from_str::<serde_json::Value>(&map).expect("map json"),
        "template": {
            "name": "flexo mahsulot",
            "product": "flexo mahsulot",
            "item_code": "ITEM-FLEXO-815",
            "frame_product_size_mm": 800.0,
            "frame_count": 1.0,
            "edge_allowance_mm": 15.0,
            "waste_percent": 5.0,
            "roll_count": 8,
            "first_layer_material": "pet",
            "first_layer_micron": "12",
            "second_layer_material": "pe oq",
            "second_layer_micron": "30",
            "kg": 500.0
        }
    });

    let response = build_router(state)
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body.to_string(),
        ))
        .await
        .expect("save Flexo map with order");

    let status = response.status();
    let value = json_body(response).await;
    assert_eq!(status, StatusCode::OK, "response body: {value}");
    assert_eq!(value["saved"]["map"]["width_mm"], serde_json::json!(815.0));
}

#[tokio::test]
async fn production_map_save_with_order_does_not_store_cloned_order_as_quick_template() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let map_json = pechat_order_map_json(
        "zakaz-5555",
        "Dolce order",
        "5555",
        "apparatus:default:bosma_8",
    );
    let body = format!(
        r#"{{
            "map":{map_json},
            "template":{{
                "id":"",
                "code":"5555",
                "order_number":"5555",
                "name":"dolce cake",
                "product":"dolce cake",
                "item_code":"DOLCE-001",
                "source_map_id":"quick-dolce-map",
                "frame_product_size_mm":715,
                "frame_count":1,
                "waste_percent":5,
                "roll_count":7,
                "first_layer_material":"pet",
                "first_layer_micron":"12",
                "second_layer_material":"pe oq",
                "second_layer_micron":"50",
                "kg":500
            }}
        }}"#
    );

    let response = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body,
        ))
        .await
        .expect("save with order");

    assert_eq!(response.status(), StatusCode::OK);
    let value = json_body(response).await;
    assert_eq!(value["ok"], true);
    assert_eq!(value["saved"]["map"]["id"], "zakaz-5555");
    assert_eq!(value["saved"]["map"]["title"], "Rice");
    assert!(value["template"].is_null());

    let list_response = build_router(state)
        .oneshot(request("GET", "/v1/mobile/calculate/orders", &token))
        .await
        .expect("list calculate orders");
    assert_eq!(list_response.status(), StatusCode::OK);
    let list_value = json_body(list_response).await;
    let rows = list_value["templates"].as_array().expect("templates array");
    assert!(rows.iter().all(|row| row["code"] != "5555"));
}

#[tokio::test]
async fn production_map_save_with_order_rejects_duplicate_cloned_order_code() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let first_map_json = pechat_order_map_json(
        "zakaz-5555",
        "Dolce order",
        "5555",
        "apparatus:default:bosma_8",
    );
    let first_body = format!(
        r#"{{
            "map":{first_map_json},
            "template":{{
                "id":"",
                "code":"5555",
                "order_number":"5555",
                "name":"dolce cake",
                "product":"dolce cake",
                "item_code":"DOLCE-001",
                "source_map_id":"quick-dolce-map",
                "frame_product_size_mm":715,
                "frame_count":1,
                "waste_percent":5,
                "roll_count":7,
                "first_layer_material":"pet",
                "first_layer_micron":"12",
                "second_layer_material":"pe oq",
                "second_layer_micron":"50",
                "kg":500
            }}
        }}"#
    );

    let first = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &first_body,
        ))
        .await
        .expect("first order save");
    assert_eq!(first.status(), StatusCode::OK);

    let duplicate = build_router(state)
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &first_body,
        ))
        .await
        .expect("duplicate order save");

    assert_eq!(duplicate.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(duplicate).await["error"],
        "duplicate_order_number"
    );
}

#[tokio::test]
async fn production_map_sequence_round_trips_on_server() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;
    let router = build_router(state.clone());

    for (id, order_number) in [("zakaz-1111", "1111"), ("zakaz-2222", "2222")] {
        let saved = router
            .clone()
            .oneshot(request_with_body(
                "PUT",
                "/v1/mobile/admin/production-maps",
                &token,
                &pechat_order_map_json_with_dims(
                    id,
                    id,
                    order_number,
                    "apparatus:default:bosma_8",
                    8,
                    1250.0,
                ),
            ))
            .await
            .expect("save map");
        assert_eq!(saved.status(), StatusCode::OK);
    }

    let put = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/sequence",
            &token,
            r#"{
                "apparatus":"apparatus:default:bosma_8",
                "order_ids":["zakaz-1111","zakaz-2222"," "]
            }"#,
        ))
        .await
        .expect("put sequence");
    assert_eq!(put.status(), StatusCode::OK);

    let get = router
        .oneshot(request(
            "GET",
            "/v1/mobile/admin/production-maps/sequence",
            &token,
        ))
        .await
        .expect("get sequence");
    assert_eq!(get.status(), StatusCode::OK);
    let body = json_body(get).await;
    assert_eq!(
        body["sequences"]["apparatus:default:bosma_8"],
        serde_json::json!(["zakaz-1111", "zakaz-2222"])
    );
}

#[tokio::test]
async fn production_map_sequence_move_versions_retries_and_strict_input() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;
    let router = build_router(state.clone());
    let app = "apparatus:default:bosma_8";
    let path = "/v1/mobile/admin/production-maps/sequence";
    for (id,number) in [("zakaz-1111","1111"),("zakaz-2222","2222")] {
        let saved = router.clone().oneshot(request_with_body("PUT","/v1/mobile/admin/production-maps",&token,
            &pechat_order_map_json_with_dims(id,id,number,app,8,1250.0))).await.unwrap();
        assert_eq!(saved.status(),StatusCode::OK);
    }
    let snapshot = json_body(router.clone().oneshot(request("GET",path,&token)).await.unwrap()).await;
    let sequence = snapshot["sequences"][app].as_array().unwrap();
    let moved = sequence.last().unwrap().as_str().unwrap();
    let anchor = sequence.first().unwrap().as_str().unwrap();
    let command = serde_json::json!({"apparatus":app,"order_id":moved,"before_order_id":anchor,
        "expected_version":snapshot["sequence_versions"][app],"idempotency_key":"http-reorder"});
    let worker = session(&state, PrincipalRole::Aparatchi).await;
    let forbidden = router.clone().oneshot(request_with_body("POST",path,&worker,&command.to_string())).await.unwrap();
    assert_eq!(forbidden.status(),StatusCode::FORBIDDEN);
    let first = router.clone().oneshot(request_with_body("POST",path,&token,&command.to_string())).await.unwrap();
    assert_eq!(first.status(),StatusCode::OK);
    let result = json_body(first).await;
    assert_eq!(result["order_ids"][0],moved);
    let retry = router.clone().oneshot(request_with_body("POST",path,&token,&command.to_string())).await.unwrap();
    assert_eq!(retry.status(),StatusCode::OK);
    assert_eq!(json_body(retry).await,result);
    let mut minimal = request_with_body("POST",path,&token,&command.to_string());
    minimal.headers_mut().insert("Prefer", "return=minimal".parse().unwrap());
    let minimal = router.clone().oneshot(minimal).await.unwrap();
    assert_eq!(minimal.status(), StatusCode::OK);
    assert_eq!(minimal.headers().get("Preference-Applied").unwrap(), "return=minimal");
    let minimal = json_body(minimal).await;
    assert!(minimal.get("order_ids").is_none());
    assert_eq!(minimal["order_count"], result["order_ids"].as_array().unwrap().len());
    assert_eq!(minimal["order_hash"].as_str().unwrap().len(), 16);
    assert_eq!(minimal["base_version"], command["expected_version"]);
    for key in ["version", "adjusted", "revision", "epoch", "ops"] {
        assert_eq!(minimal[key], result[key]);
    }
    let mut stale = command.clone();
    stale["idempotency_key"] = serde_json::json!("stale-client");
    let response = router.clone().oneshot(request_with_body("POST",path,&token,&stale.to_string())).await.unwrap();
    assert_eq!(response.status(),StatusCode::CONFLICT);
    assert_eq!(json_body(response).await["error"],"queue_reorder_conflict");
    let mut ambiguous = command;
    ambiguous["order_ids"] = serde_json::json!([]);
    let response = router.clone().oneshot(request_with_body("POST",path,&token,&ambiguous.to_string())).await.unwrap();
    assert_eq!(response.status(),StatusCode::BAD_REQUEST);
    let current = json_body(router.oneshot(request("GET",path,&token)).await.unwrap()).await;
    assert_eq!(current["sequences"][app],result["order_ids"]);
    assert_eq!(current["sequence_versions"][app],result["version"]);
}

#[tokio::test]
async fn production_map_sequence_rejects_unknown_and_wrong_apparatus_orders() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;
    let router = build_router(state.clone());

    for (id, order_number) in [("zakaz-2222", "2222"), ("zakaz-1111", "1111")] {
        let saved = router
            .clone()
            .oneshot(request_with_body(
                "PUT",
                "/v1/mobile/admin/production-maps",
                &token,
                &pechat_order_map_json(
                    id,
                    "ABCD Family",
                    order_number,
                    "apparatus:default:bosma_7",
                ),
            ))
            .await
            .expect("save current map");
        assert_eq!(saved.status(), StatusCode::OK);
    }

    let unknown = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/sequence",
            &token,
            r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_ids":["e2e-zakaz-old"]
            }"#,
        ))
        .await
        .expect("reject unknown order");
    assert_eq!(unknown.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(unknown).await["error"],
        "queue_sequence_order_not_found"
    );

    let wrong_apparatus = router
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/sequence",
            &token,
            r#"{
                "apparatus":"apparatus:default:asset-007",
                "order_ids":["zakaz-1111"]
            }"#,
        ))
        .await
        .expect("reject wrong apparatus");
    assert_eq!(wrong_apparatus.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(wrong_apparatus).await["error"],
        "queue_sequence_apparatus_mismatch"
    );
}

#[tokio::test]
async fn production_map_sequence_blocks_reorder_before_active_order() {
    let state = test_state();
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "worker-sequence-active".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec!["apparatus:default:bosma_7".to_string()],
            assigned_item_groups: Vec::new(),
        })
        .await
        .expect("assignment");
    let token = session(&state, PrincipalRole::Admin).await;
    let worker_token =
        session_for(&state, PrincipalRole::Aparatchi, "worker-sequence-active").await;
    let router = build_router(state.clone());

    for (id, order_number) in [("zakaz-active-a", "9101"), ("zakaz-active-b", "9102"), ("zakaz-active-c", "9103")] {
        let saved = router
            .clone()
            .oneshot(request_with_body(
                "PUT",
                "/v1/mobile/admin/production-maps",
                &token,
                &pechat_order_map_json(id, id, order_number, "apparatus:default:bosma_7"),
            ))
            .await
            .expect("save map");
        assert_eq!(saved.status(), StatusCode::OK);
    }

    provision_test_qolip(&router, &token, "zakaz-active-a").await;

    let sequence = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/sequence",
            &token,
            r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_ids":["zakaz-active-a","zakaz-active-b","zakaz-active-c"]
            }"#,
        ))
        .await
        .expect("save sequence");
    assert_eq!(sequence.status(), StatusCode::OK);

    let started = router
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/queue-action",
            &worker_token,
            &with_test_qolip(
                r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_id":"zakaz-active-a",
                "action":"start"
            }"#,
                "zakaz-active-a",
            ),
        ))
        .await
        .expect("start order");
    assert_eq!(started.status(), StatusCode::OK);

    let blocked = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/sequence",
            &token,
            r#"{
                "apparatus":"apparatus:default:bosma_7",
                "order_ids":["zakaz-active-b","zakaz-active-a","zakaz-active-c"]
            }"#,
        ))
        .await
        .expect("blocked sequence");
    assert_eq!(blocked.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(blocked).await["error"],
        "queue_action_not_allowed"
    );
    let adjusted = router.clone().oneshot(request_with_body(
        "PUT", "/v1/mobile/admin/production-maps/sequence", &token,
        r#"{"apparatus":"apparatus:default:bosma_7",
            "order_ids":["zakaz-active-c","zakaz-active-a","zakaz-active-b"],
            "moved_order_id":"zakaz-active-c"}"#,
    )).await.unwrap();
    assert_eq!(adjusted.status(), StatusCode::OK);
    let applied = serde_json::json!(["zakaz-active-a", "zakaz-active-c", "zakaz-active-b"]);
    assert_eq!(json_body(adjusted).await["order_ids"], applied);
    let snapshot = router.oneshot(request("GET", "/v1/mobile/admin/production-maps/sequence", &token))
        .await.unwrap();
    assert_eq!(json_body(snapshot).await["sequences"]["apparatus:default:bosma_7"], applied);
}

#[tokio::test]
async fn production_map_calendar_routes_are_removed() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;
    let removed_prefix = ['d', 'a', 'i', 'l', 'y'].iter().collect::<String>();

    for path in [
        format!("/v1/mobile/admin/production-maps/{removed_prefix}-sequence"),
        format!("/v1/mobile/admin/production-maps/{removed_prefix}-apparatus-sequence"),
    ] {
        let response = build_router(state.clone())
            .oneshot(request("GET", &path, &token))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn production_map_save_with_order_rejects_invalid_template_before_saving_map() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let map_json = pechat_order_map_json(
        "zakaz-5555",
        "Invalid template zakaz",
        "5555",
        "apparatus:default:bosma_8",
    );
    let body = format!(r#"{{"map":{map_json},"template":{{"name":"x","product":""}}}}"#);
    let response = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body,
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    // Map must not be saved when the template is invalid.
    let list = build_router(state)
        .oneshot(request("GET", "/v1/mobile/admin/production-maps", &token))
        .await
        .expect("list");
    assert_eq!(
        json_body(list).await.as_array().map(|maps| maps.len()),
        Some(0)
    );
}

#[tokio::test]
async fn production_maps_list_falls_back_to_order_number_as_code() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let save = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &token,
            &pechat_order_map_json(
                "zakaz-3333",
                "Legacy zakaz",
                "3333",
                "apparatus:default:bosma_8",
            ),
        ))
        .await
        .expect("save");
    assert_eq!(save.status(), StatusCode::OK);

    let list = build_router(state)
        .oneshot(request("GET", "/v1/mobile/admin/production-maps", &token))
        .await
        .expect("list");
    let maps = json_body(list).await;
    assert_eq!(maps[0]["map"]["code"], "3333");
}

#[tokio::test]
async fn production_map_order_number_is_immutable_on_update() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    let save = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &token,
            &pechat_order_map_json(
                "zakaz-1234",
                "Locked zakaz",
                "1234",
                "apparatus:default:paket",
            ),
        ))
        .await
        .expect("save");
    assert_eq!(save.status(), StatusCode::OK);

    let mut changed = json_body(save).await["map"].clone();
    changed["order_number"] = serde_json::json!("5678");
    let response = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps",
            &token,
            &changed.to_string(),
        ))
        .await
        .expect("update");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(response).await["error"], "order_number_immutable");

    let list = build_router(state)
        .oneshot(request("GET", "/v1/mobile/admin/production-maps", &token))
        .await
        .expect("list");
    let maps = json_body(list).await;
    assert_eq!(maps[0]["map"]["order_number"], "1234");
}

#[tokio::test]
async fn production_map_save_with_order_rolls_back_map_when_template_store_fails() {
    let state = test_state_with_failing_calculate();
    let token = session(&state, PrincipalRole::Admin).await;

    let map_json = pechat_order_map_json(
        "zakaz-8888",
        "Rollback zakaz",
        "8888",
        "apparatus:default:paket",
    );
    let body = format!(
        r#"{{"map":{map_json},"template":{{
            "name":"rollback mahsulot",
            "product":"rollback mahsulot",
            "frame_product_size_mm":635,
            "frame_count":1,
            "waste_percent":5,
            "first_layer_material":"pet",
            "first_layer_micron":"12",
            "second_layer_material":"pe oq",
            "second_layer_micron":"30"
        }}}}"#
    );
    let response = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body,
        ))
        .await
        .expect("with-order");
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let list = build_router(state)
        .oneshot(request("GET", "/v1/mobile/admin/production-maps", &token))
        .await
        .expect("list");
    assert_eq!(
        json_body(list).await.as_array().map(|maps| maps.len()),
        Some(0)
    );
}

#[tokio::test]
async fn production_map_order_image_view_serves_photo_linked_at_order_open() {
    let state = test_state();
    let token = session(&state, PrincipalRole::Admin).await;

    // 1. Calculate-page photo upload, like the mobile gallery picker.
    let upload = build_router(state.clone())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/mobile/calculate/orders/image")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "image/jpeg")
                .header("x-file-name", "rang.jpg")
                .body(Body::from(sample_camera_jpeg()))
                .expect("upload request"),
        )
        .await
        .expect("upload response");
    assert_eq!(upload.status(), StatusCode::OK);
    let upload_body = json_body(upload).await;
    let image_id = upload_body["image"]["image_id"]
        .as_str()
        .expect("image id")
        .to_string();
    assert!(!image_id.trim().is_empty());

    // 2. Open the order with the photo attached to the template.
    let map_json = pechat_order_map_json(
        "zakaz-photo-1",
        "Photo zakaz",
        "9001",
        "apparatus:default:bosma_8",
    );
    let body = format!(
        r#"{{"map":{map_json},"template":{{"name":"photo mahsulot","product":"photo mahsulot","customer":"mijoz","frame_product_size_mm":635,"frame_count":1,"waste_percent":5,"first_layer_material":"pet","first_layer_micron":"12","second_layer_material":"pe oq","second_layer_micron":"30","image_id":"{image_id}"}}}}"#
    );
    let saved = build_router(state.clone())
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/admin/production-maps/with-order",
            &token,
            &body,
        ))
        .await
        .expect("with-order");
    assert_eq!(saved.status(), StatusCode::OK);
    let saved_body = json_body(saved).await;
    assert_eq!(saved_body["saved"]["map"]["image_id"], image_id);

    // 3. The sheet endpoint serves the photo by order id.
    let view = build_router(state.clone())
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/mobile/admin/production-maps/order-image/view?order_id=zakaz-photo-1")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .expect("view request"),
        )
        .await
        .expect("view response");
    assert_eq!(view.status(), StatusCode::OK);
    assert_eq!(
        view.headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("image/webp")
    );
    let bytes = to_bytes(view.into_body(), usize::MAX)
        .await
        .expect("view body");
    assert!(bytes.starts_with(b"RIFF"), "served webp container");

    // 4. Orders without any photo get a fast 404 so sheets hide the image.
    let missing = build_router(state)
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/mobile/admin/production-maps/order-image/view?order_id=zakaz-7777-nope")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .expect("missing request"),
        )
        .await
        .expect("missing response");
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

fn sample_camera_jpeg() -> Vec<u8> {
    let rgb = image::RgbImage::from_fn(64, 48, |x, y| {
        image::Rgb([(x % 256) as u8, (y % 256) as u8, 128])
    });
    let dynamic = image::DynamicImage::ImageRgb8(rgb);
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 90)
        .encode_image(&dynamic)
        .expect("sample jpeg encodes");
    bytes
}
