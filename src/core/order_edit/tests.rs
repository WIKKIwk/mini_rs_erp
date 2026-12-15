use super::*;
use crate::core::apparatus_standard::{
    ProcessTechnology,
    test_support::{TestApparatusSpec, runtime_configuration},
};
use crate::core::formula::LayerInput;
use crate::core::production_map::{
    automatic::{self, OrderProductionOptions, PrintMethod},
    queue_state::ApparatusQueueOrderState as State,
};
use std::collections::BTreeMap;

fn queue_position_map() -> ProductionMapDefinition {
    // Node array order is deliberately different from production order;
    // transparent tasks must not hide the physical predecessors.
    serde_json::from_value(serde_json::json!({
        "id": "edit", "product_code": "P", "title": "P",
        "nodes": [
            {"id":"lam", "kind":"apparatus", "title":"Laminate", "apparatus_id":"apparatus:test:lam"},
            {"id":"cut", "kind":"apparatus", "title":"Cut", "apparatus_id":"apparatus:test:cut"},
            {"id":"print", "kind":"apparatus", "title":"Print", "apparatus_id":"apparatus:test:print"},
            {"id":"start", "kind":"start", "title":"Start"},
            {"id":"prepare", "kind":"task", "title":"Prepare"},
            {"id":"dry", "kind":"task", "title":"Dry"},
            {"id":"end", "kind":"end", "title":"End"}
        ],
        "edges": [
            {"from":"start", "to":"prepare"},
            {"from":"prepare", "to":"print"},
            {"from":"print", "to":"dry"},
            {"from":"dry", "to":"lam"},
            {"from":"lam", "to":"cut"},
            {"from":"cut", "to":"end"}
        ]
    }))
    .unwrap()
}

#[test]
fn order_edit_allows_downstream_head_when_initial_stage_is_fifth() {
    let map = queue_position_map();
    let sequences = BTreeMap::from([
        (
            "apparatus:test:print".into(),
            ["first", "second", "third", "fourth", "edit"]
                .map(String::from)
                .to_vec(),
        ),
        ("apparatus:test:lam".into(), vec!["edit".into()]),
        ("apparatus:test:cut".into(), vec!["edit".into()]),
        ("apparatus:test:unrelated".into(), vec!["edit".into()]),
    ]);
    assert!(check_queue_position(&map, &sequences, &BTreeMap::new()).is_ok());
}

#[test]
fn order_edit_blocks_initial_head_and_first_actionable() {
    let map = queue_position_map();
    let mut sequences = BTreeMap::from([(
        "apparatus:test:print".into(),
        vec!["edit".into(), "first".into()],
    )]);
    let mut states = BTreeMap::new();
    let reason = check_queue_position(&map, &sequences, &states)
        .unwrap_err()
        .to_string();
    assert!(reason.contains("boshlang‘ich apparat navbatida birinchi"));
    sequences.insert(
        "apparatus:test:print".into(),
        vec!["first".into(), "edit".into()],
    );
    assert!(check_queue_position(&map, &sequences, &states).is_ok());
    states.insert(
        "apparatus:test:print".into(),
        BTreeMap::from([("first".into(), State::Completed)]),
    );
    assert!(check_queue_position(&map, &sequences, &states).is_err());
}

#[test]
fn order_edit_checks_initial_alternatives_but_not_downstream_alternatives() {
    let mut map = queue_position_map();
    for stage in ["print", "lam"] {
        let node = map.nodes.iter_mut().find(|node| node.id == stage).unwrap();
        node.alternative_group_id = stage.into();
        let mut alternative = node.clone();
        alternative.id = format!("{stage}-alternative");
        alternative.apparatus_id = format!("apparatus:test:{stage}-alternative");
        map.nodes.push(alternative);
    }
    let mut sequences = BTreeMap::from([
        (
            "apparatus:test:print".into(),
            vec!["first".into(), "edit".into()],
        ),
        (
            "apparatus:test:print-alternative".into(),
            vec!["first".into(), "edit".into()],
        ),
        ("apparatus:test:lam".into(), vec!["edit".into()]),
        ("apparatus:test:lam-alternative".into(), vec!["edit".into()]),
    ]);
    assert!(check_queue_position(&map, &sequences, &BTreeMap::new()).is_ok());
    sequences.insert(
        "apparatus:test:print-alternative".into(),
        vec!["edit".into(), "first".into()],
    );
    assert!(check_queue_position(&map, &sequences, &BTreeMap::new()).is_err());
}

#[test]
fn order_edit_route_accepts_kg_but_rejects_incompatible_dimensions_layers_and_splits() {
    let mut print = TestApparatusSpec::print(
        "apparatus:test:print",
        "Print",
        ProcessTechnology::Flexographic,
        Some(8),
    );
    print.max_web_width_mm = Some(1500);
    let mut lam = TestApparatusSpec::laminate("apparatus:test:lam", "Laminate");
    lam.max_web_width_mm = Some(1000);
    let catalog = vec![
        runtime_configuration(print),
        runtime_configuration(lam),
        runtime_configuration(TestApparatusSpec::cut("apparatus:test:cut", "Cut")),
    ];
    let original = CalculateOrderTemplate {
        name: "Order".into(),
        product: "Product".into(),
        item_code: "item".into(),
        kg: 500.0,
        frame_product_size_mm: 400.0,
        frame_count: 3.0,
        roll_count: Some(6),
        status: "rulon".into(),
        layers: vec![LayerInput::new("pet", "12"), LayerInput::new("pet", "12")],
        production_options: Some(OrderProductionOptions {
            flexo_lak: false,
            print_method: PrintMethod::Flexo,
            cold_glue: false,
            diameter_mm: None,
        }),
        ..Default::default()
    };
    let mut map = automatic::generate(&original, &catalog, &[]).unwrap();
    let mut updated = original.clone();
    updated.kg = 600.0;
    assert!(prepare_route(&original, &updated, &mut map, &catalog).is_ok());
    updated.roll_count = Some(9);
    let reason = prepare_route(&original, &updated, &mut map, &catalog)
        .unwrap_err()
        .to_string();
    assert!(reason.contains("Print"));
    assert!(reason.contains("rang soni"));
    updated = original.clone();
    updated.frame_product_size_mm = 600.0;
    let reason = prepare_route(&original, &updated, &mut map, &catalog)
        .unwrap_err()
        .to_string();
    assert!(reason.contains("en"));
    updated = original.clone();
    updated.layers.pop();
    assert!(
        prepare_route(&original, &updated, &mut map, &catalog)
            .unwrap_err()
            .to_string()
            .contains("qatlam")
    );
    updated = original.clone();
    updated.status = "paket".into();
    assert!(
        prepare_route(&original, &updated, &mut map, &catalog)
            .unwrap_err()
            .to_string()
            .contains("Buyurtma turi")
    );
    let mut split = map.clone();
    split
        .nodes
        .iter_mut()
        .find(|n| !n.rezka_frame_groups.is_empty())
        .unwrap()
        .rezka_frame_groups = vec![2, 2];
    assert!(prepare_route(&original, &original, &mut split, &catalog).is_err());
}

#[test]
fn order_edit_rebinds_only_the_same_combos_automatic_end_node() {
    use crate::core::calculate_orders::hydrate_template_dimensions;
    use crate::core::combo::{ComboReference, layout_fingerprint};
    use crate::core::production_map::ProductionMapNodeKind;

    let catalog = vec![
        runtime_configuration(TestApparatusSpec::print(
            "apparatus:test:print",
            "Print",
            ProcessTechnology::Flexographic,
            Some(8),
        )),
        runtime_configuration(TestApparatusSpec::cut("apparatus:test:cut", "Cut")),
    ];
    let revision = |mut template: CalculateOrderTemplate, number| {
        template.combo = Some(ComboReference {
            id: "combo-a".into(),
            name: "Lider".into(),
            item_code: format!("COMBO-R{number}"),
            revision: number,
            layout_fingerprint: layout_fingerprint(&template).unwrap(),
        });
        hydrate_template_dimensions(template)
    };
    let original = revision(
        CalculateOrderTemplate {
            order_number: "0725".into(),
            customer_ref: "CUST-1".into(),
            products: crate::core::order_layout::tests::products(),
            kg: 500.0,
            roll_count: Some(6),
            status: "rulon".into(),
            layers: vec![LayerInput::new("pet", "12")],
            production_options: Some(OrderProductionOptions {
                print_method: PrintMethod::Flexo,
                cold_glue: false,
                flexo_lak: false,
                diameter_mm: None,
            }),
            ..Default::default()
        },
        1,
    );
    let map = automatic::generate(&original, &catalog, &[]).unwrap();
    let mut draft = original.clone();
    draft.products.reverse();
    draft.products[0].frame_product_size_mm += 5.0;
    let updated = revision(draft, 2);
    let mut next = automatic::generate(&updated, &catalog, &[]).unwrap();
    next.nodes.clone_from(&map.nodes);
    prepare_route(&original, &updated, &mut next, &catalog).unwrap();
    let end = |map: &ProductionMapDefinition| {
        map.nodes
            .iter()
            .find(|n| n.kind == ProductionMapNodeKind::End)
            .unwrap()
            .item_code
            .clone()
    };
    assert_eq!(end(&map), "COMBO-R1");
    assert_eq!(end(&next), "COMBO-R2");
    assert_eq!(next.id, map.id);
    assert_eq!(next.order_number, "0725");
    assert_eq!(next.products, updated.products);
    assert!(print_preflight_requires_recheck(&original, &updated));

    let assigned = OrderEditSource {
        map: map.clone(),
        template: original.clone(),
        revision: 1,
        restrictions: OrderEditRestrictions::for_materials(&original, &[vec!["pet".into()]]),
    };
    assert!(validate_material_edit(&assigned, &updated).is_err());
    let mut quantity = original.clone();
    quantity.kg += 100.0;
    validate_material_edit(&assigned, &quantity).unwrap();
    let mut unchanged = map.clone();
    prepare_route(&original, &quantity, &mut unchanged, &catalog).unwrap();
    assert_eq!(end(&unchanged), "COMBO-R1");
    assert!(!print_preflight_requires_recheck(&original, &quantity));

    let mut unrelated = updated.clone();
    unrelated.combo.as_mut().unwrap().id = "another-combo".into();
    let mut rejected = next.clone();
    rejected.nodes.clone_from(&map.nodes);
    rejected.combo.clone_from(&unrelated.combo);
    let before = rejected.clone();
    assert!(prepare_route(&original, &unrelated, &mut rejected, &catalog).is_err());
    assert_eq!(rejected, before);
    rejected.combo.clone_from(&updated.combo);
    rejected.nodes[1].item_code = "fixed-material".into();
    assert!(prepare_route(&original, &updated, &mut rejected, &catalog).is_err());
    assert_eq!(end(&rejected), "COMBO-R1");
    let mut single = original.clone();
    single.combo = None;
    single.item_code = "single-product".into();
    assert!(bind_edited_product(&single, &updated, &mut unchanged).is_err());
}

#[test]
fn order_edit_generic_map_editor_cannot_change_calculation_fields() {
    let before: ProductionMapDefinition = serde_json::from_value(serde_json::json!({
        "id": "zakaz-1234", "product_code": "P", "title": "P", "order_number": "1234", "order_kg": 500.0,
    })).unwrap();
    let mut after = before.clone();
    assert!(!calculation_map_changed(&before, &after));
    after.order_kg = Some(600.0);
    assert!(calculation_map_changed(&before, &after));
}
