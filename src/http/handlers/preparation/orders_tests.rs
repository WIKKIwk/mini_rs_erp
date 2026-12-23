use super::*;

fn window(version: &str, revision: u64, rows: Value) -> Value {
    json!({"ok":true,"projection":PROJECTION,"scope":"master-scope","epoch":"server-epoch",
        "rev":revision,"version":version,"apparatus_id":"apparatus:default:bosma_7",
        "apparatus":[{"id":"apparatus:default:bosma_7","name":"Bosma"}],
        "search":"","limit":30,"total":rows.as_array().unwrap().len(),
        "next_cursor":null,"rows":rows})
}

fn live_query(version: &str) -> OrderListQuery {
    OrderListQuery {
        limit: 30,
        scope: "master-scope".into(),
        epoch: "server-epoch".into(),
        version: version.into(),
        length: Some(30),
        ..Default::default()
    }
}

#[test]
fn preparation_cache_validates_metadata_and_shares_concurrent_forced_refreshes() {
    let requested = Instant::now();
    let cached = CompactRows {
        rows: Vec::new(),
        micron_counts: BTreeMap::new(),
        version: "content".into(),
        metadata_stamp: "map-product-template-tuples".into(),
        built_at: requested,
    };
    assert!(cached.reusable("map-product-template-tuples", false, Instant::now()));
    assert!(!cached.reusable("changed-template-label", false, requested));
    assert!(cached.reusable("map-product-template-tuples", true, requested));
    assert!(!cached.reusable(
        "map-product-template-tuples",
        true,
        requested + Duration::from_millis(1)
    ));
}

#[test]
fn preparation_live_uses_checkpoints_for_unrelated_production_revisions() {
    let before = window(
        "same-content",
        7,
        json!([{"id":"zakaz-one","title":"One","position":2}]),
    );
    let mut after = before.clone();
    after["rev"] = 99.into();
    let query = live_query("same-content");
    let ready = list_live_frame(None, before.clone(), &query);
    assert_eq!(ready["type"], "ready");
    assert!(ready.get("rows").is_none());
    let checkpoint = list_live_frame(Some(&before), after, &query);
    assert_eq!(checkpoint["type"], "checkpoint");
    assert_eq!(checkpoint["rev"], 99);
    assert!(checkpoint.get("rows").is_none());
    assert!(checkpoint.get("upserts").is_none());
}

#[test]
fn preparation_live_delta_updates_layers_when_queued_metres_become_ready() {
    let rows = |ready: i32| {
        json!([{
            "id": "order-1", "position": 1,
            "material_layers": [{
                "material_name": "CPP", "micron": 12,
                "ready_m": ready, "queued_m": 100 - ready, "remaining_m": 20
            }]
        }])
    };
    let before = window("old", 1, rows(0));
    let after = window("new", 2, rows(50));
    let delta = list_live_frame(Some(&before), after, &live_query("old"));
    assert_eq!(delta["upserts"], rows(50));
}

#[test]
fn preparation_live_delta_retains_exact_prefix_order_and_changed_positions() {
    let before = window(
        "old",
        1,
        json!([
            {"id":"zakaz-a","title":"A","position":1},
            {"id":"zakaz-b","title":"B","position":2},
            {"id":"zakaz-c","title":"C","position":3}
        ]),
    );
    let after = window(
        "new",
        2,
        json!([
            {"id":"zakaz-b","title":"Renamed B","position":1},
            {"id":"zakaz-d","title":"D","position":2},
            {"id":"zakaz-c","title":"C","position":3}
        ]),
    );
    let delta = list_live_frame(Some(&before), after, &live_query("old"));
    assert_eq!(delta["type"], "list_delta");
    assert_eq!(delta["base_version"], "old");
    assert_eq!(delta["order_ids"], json!(["zakaz-b", "zakaz-d", "zakaz-c"]));
    assert_eq!(delta["removed_ids"], json!(["zakaz-a"]));
    assert_eq!(
        delta["upserts"],
        json!([
            {"id":"zakaz-b","title":"Renamed B","position":1},
            {"id":"zakaz-d","title":"D","position":2}
        ])
    );
    assert!(delta.get("rows").is_none());
}

#[test]
fn preparation_live_replaces_baselines_after_scope_or_server_changes() {
    let before = window("old", 1, json!([{"id":"zakaz-a"}]));
    let mut reassigned = window("new", 2, json!([]));
    reassigned["scope"] = "different-material-responsibilities".into();
    let snapshot = list_live_frame(Some(&before), reassigned, &live_query("old"));
    assert_eq!(snapshot["type"], "list_snapshot");
    assert_eq!(snapshot["rows"], json!([]));
    assert!(snapshot.get("base_version").is_none());
    let mut restarted = before.clone();
    restarted["epoch"] = "other-process".into();
    assert_eq!(
        list_live_frame(None, restarted, &live_query("old"))["type"],
        "list_snapshot"
    );
}

#[test]
fn preparation_conditional_response_updates_metadata_without_resending_rows() {
    let mut query = live_query("content");
    query.if_version = "content".into();
    let payload = window("content", 42, json!([{"id":"zakaz-a"}]));
    let response = list_response(&query, payload.clone());
    assert_eq!(response.status(), StatusCode::NOT_MODIFIED);
    assert_eq!(response.headers()["x-production-revision"], "42");
    assert_eq!(response.headers()["x-preparation-scope"], "master-scope");
    query.if_version = "another-account-or-content".into();
    assert_eq!(
        list_response(&query, payload.clone()).status(),
        StatusCode::OK
    );
    query.if_version = "content".into();
    query.cursor = "next-page".into();
    assert_eq!(list_response(&query, payload).status(), StatusCode::OK);
}

#[test]
fn preparation_order_row_does_not_replace_missing_customer_with_product_code() {
    let map: ProductionMapDefinition = serde_json::from_value(json!({
        "id":"zakaz-row","title":"Order","product_code":"PRODUCT-42",
        "nodes":[{"id":"end","kind":"end","title":"Product title"}],"edges":[]
    }))
    .unwrap();
    let value = row(&map, 7);
    assert!(value.customer_name.is_empty());
    assert_eq!(value.title, "Order");
    assert_eq!(value.position, 7);
}

#[test]
fn preparation_search_includes_the_displayed_document_number_and_existing_fields() {
    let map: ProductionMapDefinition = serde_json::from_value(json!({
        "id":"zakaz-0276", "code":"0276", "title":"Ramazan makaron",
        "customer_name":"Ramazan", "product_code":"SKU-42",
        "nodes":[{"id":"end","kind":"end","title":"Product"}], "edges":[]
    })).unwrap();
    let mut order = row(&map, 7);
    assert!(!order.search_text(&map.product_code).contains("12334"));
    order.document_order_number = Some("12334".into());
    let search = order.search_text(&map.product_code);
    for term in ["12334", "233", "0276", "ramazan makaron", "sku-42"] {
        assert!(search.contains(term), "missing {term}");
    }
    assert!(!search.contains("12335"));
    order.document_order_number = Some("AB-0042".into());
    let search = order.search_text(&map.product_code);
    assert!(search.contains("ab-0042"));
    assert!(!search.contains("12334"));
}

#[test]
fn preparation_order_cursor_rejects_scope_and_revision_reuse() {
    let cursor = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&("version-a", 30usize)).unwrap());
    assert_eq!(offset(&cursor, "version-a").unwrap(), 30);
    assert_eq!(
        offset(&cursor, "version-b").unwrap_err().0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        offset("invalid", "v").unwrap_err().0,
        StatusCode::BAD_REQUEST
    );
}

#[test]
fn preparation_order_query_is_bounded_and_responsibility_scope_is_stable() {
    let q = OrderListQuery {
        limit: 30,
        search: " Film ".into(),
        ..Default::default()
    }
    .normalized()
    .unwrap();
    assert_eq!(q.search, "film");
    assert!(
        OrderListQuery {
            limit: 51,
            ..Default::default()
        }
        .normalized()
        .is_err()
    );
    let a = responsibilities(
        &json!({"materials":[{"material_id":"B","material_name":"Film"},{"material_id":"A","material_name":"Glue"}]}),
    );
    let b = responsibilities(
        &json!({"materials":[{"material_id":"a","material_name":"glue"},{"material_id":"b","material_name":"film"}]}),
    );
    assert_eq!(a, b);
    assert_ne!(digest(&a), digest(&a[..1]));
}

#[test]
fn preparation_order_material_selection_uses_only_assigned_ids() {
    let materials = json!([
        {"material_id":"cpp", "material_name":"CPP"},
        {"material_id":"mcp", "material_name":"MCP"},
    ]);
    assert_eq!(selected_material(&materials, ""), "cpp");
    assert_eq!(selected_material(&materials, "mcp"), "mcp");
    assert_eq!(selected_material(&materials, "unassigned"), "cpp");
    assert_eq!(selected_material(&json!([]), ""), "");
}

#[test]
fn preparation_partial_order_is_selectable_in_free_and_still_tracked_in_active() {
    let map: ProductionMapDefinition = serde_json::from_value(json!({
        "id":"zakaz-partial","title":"Order","product_code":"PRODUCT-42",
        "nodes":[{"id":"end","kind":"end","title":"Film"}],"edges":[]
    })).unwrap();
    let mut index = PhaseIndex::default();
    index.orders.insert((std::cmp::Reverse(1), map.id.clone()), IndexedOrder {
        row: row(&map, 1), fingerprint: String::new(), visible: None,
        search: String::new(),
        phase_microns: BTreeMap::from([
            ("free", [20].into()), ("active", [20, 30].into()), ("ready", [20].into()),
        ]),
    });
    for (phase, micron, count) in [
        ("free", 20, 1), ("active", 20, 1), ("ready", 20, 1),
        ("free", 30, 0), ("active", 30, 1), ("ready", 30, 0),
    ] {
        let scope = ReadScope {
            key: format!("{phase}|{micron}"), apparatus_id: String::new(),
            apparatus: json!([]), selected: None, responsibilities: vec![],
            all_apparatus: true, materials: json!([]), selected_material: None,
            mixed_cutting: true,
        };
        let query = OrderListQuery { micron: Some(micron), ..Default::default() };
        index.filter(&scope, &query, phase, "epoch");
        assert_eq!(index.view.as_ref().unwrap().positions.len(), count);
    }
}

#[test]
fn preparation_tabs_send_removals_and_new_metres_even_without_a_map_revision() {
    let old = window("v1", 8, json!([{"id":"a"},{"id":"b"}]));
    let new = window("v2", 8, json!([{"id":"b","cutting":{"remaining_m":{"20":3000}}}]));
    let event = list_live_frame(Some(&old), new, &live_query("v1"));
    assert_eq!(event["type"],"list_delta");
    assert_eq!(event["removed_ids"],json!(["a"]));
    assert_eq!(event["upserts"][0]["cutting"]["remaining_m"]["20"],3000);
}

#[test]
fn preparation_watched_layer_changes_without_reloading_list_or_losing_tab_transition() {
    let mut first = window("v1", 8, json!([{"id":"zakaz-a"}]));
    first["watched_layers"] = json!([{"ready_m":0}]);
    let query = live_query("v1");
    let unchanged = list_live_frame(Some(&first), first.clone(), &query);
    assert!(unchanged.get("watched_layers").is_none());
    let mut partial = first.clone();
    partial["watched_layers"][0]["ready_m"] = json!(400);
    let frame = list_live_frame(Some(&first), partial.clone(), &query);
    assert_eq!(frame["watched_layers"][0]["ready_m"],400);
    assert!(frame.get("rows").is_none());
    let mut done = window("v2", 8, json!([]));
    done["watched_layers"] = json!([{"ready_m":1000}]);
    let frame = list_live_frame(Some(&partial),done,&query);
    assert_eq!(frame["removed_ids"],json!(["zakaz-a"]));
    assert_eq!(frame["watched_layers"][0]["ready_m"],1000);
}
