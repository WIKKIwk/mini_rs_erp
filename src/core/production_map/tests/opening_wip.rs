use std::collections::BTreeMap;
use std::sync::Arc;

use crate::core::production_map::*;

use super::fixtures::{apparatus_stage_map, canonical_two_stage_map};

const PECHAT_ID: &str = "apparatus:default:bosma_7";
const LAMINATION_ID: &str = "apparatus:default:asset-007";
const LAMINATION_2_ID: &str = "apparatus:default:asset-008";
const REZKA_ID: &str = "apparatus:default:asset-010";

fn opening_input(order_id: &str, idempotency_key: &str) -> OpeningWipCreateInput {
    OpeningWipCreateInput {
        idempotency_key: idempotency_key.to_string(),
        order_id: order_id.to_string(),
        entry_apparatus: LAMINATION_ID.to_string(),
        source_operation: "Bosma".to_string(),
        source_apparatus: String::new(),
        source_stage_node_id: String::new(),
        current_location: LAMINATION_ID.to_string(),
        note: "Day-0 sanoq".to_string(),
        batches: vec![
            OpeningWipBatchInput {
                quantity_basis: OpeningWipQuantityBasis::Estimated,
                finished_goods_meter: Some(100.0),
                finished_goods_kg: Some(12.0),
                bobina_kg: Some(1.0),
                diameter: None,
            },
            OpeningWipBatchInput {
                quantity_basis: OpeningWipQuantityBasis::Measured,
                finished_goods_meter: Some(125.5),
                finished_goods_kg: Some(14.0),
                bobina_kg: Some(1.1),
                diameter: None,
            },
        ],
    }
}

fn admin_actor() -> QueueActionActor {
    QueueActionActor {
        role: "admin".to_string(),
        ref_: "admin:opening-wip".to_string(),
        display_name: "Opening WIP admin".to_string(),
    }
}

fn worker_actor() -> QueueActionActor {
    QueueActionActor {
        role: "aparatchi".to_string(),
        ref_: "worker:opening-wip".to_string(),
        display_name: "Opening WIP worker".to_string(),
    }
}

fn lamination_complete_input() -> QueueProgressInput {
    QueueProgressInput {
        produced_qty: Some(10.0),
        uom: "kg".to_string(),
        lamination_print_leftover_rolls: Some(0.5),
        lamination_film_leftover_rolls: Some(0.5),
        total_waste: Some(0.5),
        finished_goods_kg: Some(10.0),
        finished_goods_meter: Some(100.0),
        ..QueueProgressInput::default()
    }
}

fn print_lamination_rezka_map(order_id: &str) -> ProductionMapDefinition {
    let mut map = canonical_two_stage_map(
        order_id,
        PECHAT_ID,
        "7 ta rangli bosma aparat",
        LAMINATION_ID,
        "Laminatsiya 1",
    );
    let mut rezka = map
        .nodes
        .iter()
        .find(|node| node.id == "second")
        .expect("lamination stage")
        .clone();
    rezka.id = "rezka".to_string();
    rezka.title = "Rezka".to_string();
    rezka.apparatus_id = REZKA_ID.to_string();
    rezka.rezka_kadr_count = Some(1);
    rezka.rezka_frame_groups = vec![1];
    let end_index = map
        .nodes
        .iter()
        .position(|node| node.id == "end")
        .expect("end node");
    map.nodes.insert(end_index, rezka);
    map.edges
        .retain(|edge| !(edge.from == "second" && edge.to == "end"));
    map.edges.push(ProductionMapEdge {
        from: "second".to_string(),
        to: "rezka".to_string(),
        branch: String::new(),
    });
    map.edges.push(ProductionMapEdge {
        from: "rezka".to_string(),
        to: "end".to_string(),
        branch: String::new(),
    });
    map
}

fn source_opening_input(
    order_id: &str,
    idempotency_key: &str,
    source_apparatus: &str,
    source_stage_node_id: &str,
) -> OpeningWipCreateInput {
    let mut input = opening_input(order_id, idempotency_key);
    input.entry_apparatus.clear();
    input.current_location.clear();
    input.source_apparatus = source_apparatus.to_string();
    input.source_stage_node_id = source_stage_node_id.to_string();
    input
}

#[tokio::test]
async fn strict_queue_rejects_opening_wip_outside_sequence_head() {
    let service = ProductionMapService::new_for_test(Arc::new(MemoryProductionMapStore::new()));
    let head = "zakaz-opening-head";
    let target = "zakaz-opening-second";
    for order in [head, target] {
        service
            .upsert_map(apparatus_stage_map(order, LAMINATION_ID))
            .await
            .expect("map");
    }
    let opening = service
        .create_opening_wip(opening_input(target, "strict-opening-queue"), admin_actor())
        .await
        .expect("opening WIP");
    let qr_payload = opening.batches[0].qr_payload.clone();
    service
        .set_apparatus_sequence(LAMINATION_ID, vec![head.to_string(), target.to_string()])
        .await
        .expect("sequence");
    let states_before = service.apparatus_queue_states().await.expect("states");
    let controls = service.queue_action_controls().await.expect("controls");
    let control = &controls[LAMINATION_ID][target];
    assert_eq!(
        control.interaction.opening_wip_mode,
        ApparatusQueuePreviousWipMode::ScanRequired
    );
    assert_eq!(control.interaction.blocking_reason_code, "waiting_sequence");
    assert!(
        !control.allowed_actions.contains(&queue_state::ApparatusQueueAction::Start)
    );

    let rejected = service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            target,
            queue_state::ApparatusQueueAction::Start,
            &[LAMINATION_ID.to_string()],
            worker_actor(),
            QueueProgressInput {
                qr_payload: qr_payload.clone(),
                ..QueueProgressInput::default()
            },
        )
        .await;
    assert_eq!(rejected, Err(ProductionMapError::QueueActionNotAllowed));
    assert_eq!(
        service.apparatus_queue_states().await.expect("states"),
        states_before
    );
    assert_eq!(
        service
            .opening_wip_batch("", &qr_payload)
            .await
            .expect("opening WIP")
            .batch
            .wip_status,
        OpeningWipBatchStatus::Waiting
    );

    service
        .set_apparatus_sequence(LAMINATION_ID, vec![target.to_string(), head.to_string()])
        .await
        .expect("move to queue head");
    let started = service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            target,
            queue_state::ApparatusQueueAction::Start,
            &[LAMINATION_ID.to_string()],
            worker_actor(),
            QueueProgressInput {
                qr_payload,
                ..QueueProgressInput::default()
            },
        )
        .await
        .expect("opening WIP starts at queue head");
    assert_eq!(
        started.states.get(target).map(String::as_str),
        Some("in_progress")
    );
}

#[tokio::test]
async fn opening_wip_creates_unique_batches_and_replays_idempotently() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store.clone());
    let order_id = "zakaz-opening-wip-1";
    service
        .upsert_map(apparatus_stage_map(order_id, LAMINATION_ID))
        .await
        .expect("opening order map");

    let input = opening_input(order_id, "opening-wip-request-1");
    let created = service
        .create_opening_wip(input.clone(), admin_actor())
        .await
        .expect("opening WIP created");
    assert_eq!(created.intake.order_id, order_id);
    assert_eq!(created.intake.entry_apparatus, LAMINATION_ID);
    assert_eq!(created.intake.current_location, LAMINATION_ID);
    assert_eq!(created.intake.resume_apparatus, LAMINATION_ID);
    assert_eq!(created.intake.resume_stage_node_id, "apparatus");
    assert_eq!(
        created.intake.source_operation,
        "unavailable_before_cutover"
    );
    assert!(created.intake.source_apparatus.is_empty());
    assert_eq!(created.intake.history_status, "unavailable_before_cutover");
    assert_eq!(created.batches.len(), 2);
    assert_ne!(created.batches[0].batch_id, created.batches[1].batch_id);
    assert_ne!(created.batches[0].qr_payload, created.batches[1].qr_payload);
    assert_eq!(
        created.batches[0].wip_status,
        OpeningWipBatchStatus::Waiting
    );
    assert_eq!(created.batches[0].quantity, Some(100.0));
    assert_eq!(created.batches[1].quantity, Some(125.5));
    assert_eq!(created.batches[1].finished_goods_kg, Some(14.0));
    assert_eq!(created.batches[1].bobina_kg, Some(1.1));

    let replayed = service
        .create_opening_wip(input, admin_actor())
        .await
        .expect("idempotent replay");
    assert_eq!(replayed, created);

    let fetched = service
        .opening_wip_batch("", &created.batches[1].qr_payload)
        .await
        .expect("opening WIP lookup");
    assert_eq!(fetched.intake.intake_id, created.intake.intake_id);
    assert_eq!(fetched.batch.batch_id, created.batches[1].batch_id);
}

#[tokio::test]
async fn opening_wip_rejects_mixed_batch_and_qr_in_store_and_snapshot() {
    let service = ProductionMapService::new_for_test(Arc::new(MemoryProductionMapStore::new()));
    let order = "zakaz-opening-identity";
    service.upsert_map(apparatus_stage_map(order, LAMINATION_ID)).await.unwrap();
    let record = service.create_opening_wip(opening_input(order, "opening-identity"), admin_actor())
        .await.unwrap();
    let first = &record.batches[0];
    let second = &record.batches[1];
    let snapshot = super::super::service_progress::ProgressBuildReadSnapshot {
        active_session: None,
        progress_batches: Vec::new(),
        opening_wip_records: vec![record.clone()],
        input_progress_batch: None,
        input_opening_wip_batch: Some(OpeningWipBatchRecord {
            intake: record.intake.clone(),
            batch: second.clone(),
        }),
    };
    for (id, qr) in [
        (first.batch_id.as_str(), second.qr_payload.as_str()),
        (&second.batch_id, &first.qr_payload),
        ("missing", &second.qr_payload),
        (&first.batch_id, "missing"),
    ] {
        assert!(matches!(service.opening_wip_batch(id, qr).await,
            Err(ProductionMapError::ProgressBatchNotFound)));
        assert!(snapshot.opening_wip_batch_id(id, qr).is_none());
    }
    for (id, qr) in [
        (second.batch_id.as_str(), second.qr_payload.as_str()),
        ("", &second.qr_payload),
        (&second.batch_id, ""),
    ] {
        assert_eq!(service.opening_wip_batch(id, qr).await.unwrap().batch, *second);
        assert_eq!(snapshot.opening_wip_batch_id(id, qr), Some(second.batch_id.as_str()));
    }
    assert!(snapshot.opening_wip_batch_id("", "").is_none());
}

#[tokio::test]
async fn opening_wip_requires_roll_passport_metrics_for_entry_operation() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store);
    let order_id = "zakaz-opening-wip-rezka";
    service
        .upsert_map(apparatus_stage_map(order_id, REZKA_ID))
        .await
        .expect("rezka opening order map");

    let mut missing_diameter = opening_input(order_id, "opening-wip-rezka-missing");
    missing_diameter.entry_apparatus = REZKA_ID.to_string();
    missing_diameter.current_location = REZKA_ID.to_string();
    assert_eq!(
        service
            .create_opening_wip(missing_diameter.clone(), admin_actor())
            .await,
        Err(ProductionMapError::OpeningWipInvalidInput)
    );

    for batch in &mut missing_diameter.batches {
        batch.diameter = Some(45.0);
    }
    let created = service
        .create_opening_wip(missing_diameter, admin_actor())
        .await
        .expect("rezka Opening WIP with diameter");
    assert!(
        created
            .batches
            .iter()
            .all(|batch| batch.diameter == Some(45.0))
    );
}

#[tokio::test]
async fn opening_wip_location_must_be_a_real_apparatus_in_the_order_map() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store);
    let order_id = "zakaz-opening-wip-location-map";
    service
        .upsert_map(canonical_two_stage_map(
            order_id,
            LAMINATION_ID,
            "Laminatsiya 1",
            REZKA_ID,
            "Rezka",
        ))
        .await
        .expect("two-stage opening order map");

    let mut at_rezka = opening_input(order_id, "opening-wip-location-rezka");
    at_rezka.current_location = REZKA_ID.to_string();
    let created = service
        .create_opening_wip(at_rezka, admin_actor())
        .await
        .expect("map apparatus is a valid current location");
    assert_eq!(created.intake.current_location, "Rezka");
    assert_eq!(created.intake.resume_apparatus, REZKA_ID);
    assert_eq!(created.intake.resume_stage_node_id, "second");

    let mut outside_map = opening_input(order_id, "opening-wip-location-outside");
    outside_map.current_location = "apparatus:default:asset-008".to_string();
    assert_eq!(
        service.create_opening_wip(outside_map, admin_actor()).await,
        Err(ProductionMapError::OpeningWipLocationMismatch)
    );

    let alternative_order_id = "zakaz-opening-wip-location-alternative";
    let mut alternative_map = canonical_two_stage_map(
        alternative_order_id,
        PECHAT_ID,
        "7 ta rangli bosma aparat",
        LAMINATION_ID,
        "Laminatsiya 1",
    );
    let mut lamination_2 = alternative_map
        .nodes
        .iter()
        .find(|node| node.id == "second")
        .expect("first laminatsiya alternative")
        .clone();
    lamination_2.id = "lamination-2".to_string();
    lamination_2.title = "Laminatsiya 2".to_string();
    lamination_2.apparatus_id = LAMINATION_2_ID.to_string();
    for node in alternative_map
        .nodes
        .iter_mut()
        .filter(|node| node.id == "second")
    {
        node.alternative_group_id = "alt-laminatsiya".to_string();
        node.alternative_group_label = "Laminatsiya".to_string();
    }
    lamination_2.alternative_group_id = "alt-laminatsiya".to_string();
    lamination_2.alternative_group_label = "Laminatsiya".to_string();
    alternative_map.nodes.insert(3, lamination_2);
    alternative_map.edges = vec![
        ProductionMapEdge {
            from: "start".to_string(),
            to: "apparatus".to_string(),
            branch: String::new(),
        },
        ProductionMapEdge {
            from: "apparatus".to_string(),
            to: "second".to_string(),
            branch: String::new(),
        },
        ProductionMapEdge {
            from: "apparatus".to_string(),
            to: "lamination-2".to_string(),
            branch: String::new(),
        },
        ProductionMapEdge {
            from: "second".to_string(),
            to: "end".to_string(),
            branch: String::new(),
        },
        ProductionMapEdge {
            from: "lamination-2".to_string(),
            to: "end".to_string(),
            branch: String::new(),
        },
    ];
    service
        .upsert_map(alternative_map)
        .await
        .expect("alternative opening order map");
    let mut at_second_alternative = opening_input(
        alternative_order_id,
        "opening-wip-location-second-alternative",
    );
    at_second_alternative.entry_apparatus = PECHAT_ID.to_string();
    at_second_alternative.current_location = LAMINATION_2_ID.to_string();
    let created = service
        .create_opening_wip(at_second_alternative, admin_actor())
        .await
        .expect("unassigned map alternative is a valid current location");
    assert_eq!(created.intake.current_location, "Laminatsiya 2");
    assert_eq!(created.intake.resume_apparatus, LAMINATION_2_ID);
    assert_eq!(created.intake.resume_stage_node_id, "lamination-2");
}

#[tokio::test]
async fn opening_wip_rejects_non_entry_apparatus_and_started_order() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store.clone());
    let order_id = "zakaz-opening-wip-2";
    service
        .upsert_map(apparatus_stage_map(order_id, LAMINATION_ID))
        .await
        .expect("opening order map");

    let mut wrong_entry = opening_input(order_id, "opening-wip-request-wrong-entry");
    wrong_entry.entry_apparatus = REZKA_ID.to_string();
    assert_eq!(
        service.create_opening_wip(wrong_entry, admin_actor()).await,
        Err(ProductionMapError::OpeningWipEntryMismatch)
    );

    ProductionMapStorePort::put_apparatus_queue_states(
        store.as_ref(),
        LAMINATION_ID,
        BTreeMap::from([(order_id.to_string(), "in_progress".to_string())]),
    )
    .await
    .expect("started queue state");
    assert_eq!(
        service
            .create_opening_wip(
                opening_input(order_id, "opening-wip-request-started"),
                admin_actor(),
            )
            .await,
        Err(ProductionMapError::OpeningWipOrderAlreadyStarted)
    );
}

#[tokio::test]
async fn opening_wip_idempotency_conflict_fails_closed() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store);
    let order_id = "zakaz-opening-wip-3";
    service
        .upsert_map(apparatus_stage_map(order_id, LAMINATION_ID))
        .await
        .expect("opening order map");
    service
        .create_opening_wip(
            opening_input(order_id, "opening-wip-request-conflict"),
            admin_actor(),
        )
        .await
        .expect("initial opening WIP");

    let mut conflicting = opening_input(order_id, "opening-wip-request-conflict");
    conflicting.note = "Boshqa izoh".to_string();
    assert_eq!(
        service.create_opening_wip(conflicting, admin_actor()).await,
        Err(ProductionMapError::OpeningWipIdempotencyConflict)
    );
}

#[tokio::test]
async fn opening_wip_from_source_stage_is_scannable_only_at_the_next_stage() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store.clone());
    let order_id = "zakaz-opening-wip-lifecycle";
    service
        .upsert_map(canonical_two_stage_map(
            order_id,
            PECHAT_ID,
            "7 ta rangli bosma aparat",
            LAMINATION_ID,
            "Laminatsiya 1",
        ))
        .await
        .expect("opening order map");
    let mut input = opening_input(order_id, "opening-wip-lifecycle-request");
    input.entry_apparatus.clear();
    input.current_location.clear();
    input.source_apparatus = PECHAT_ID.to_string();
    input.source_stage_node_id = "apparatus".to_string();
    let opening = service
        .create_opening_wip(input, admin_actor())
        .await
        .expect("opening WIP created");
    assert_eq!(opening.intake.entry_apparatus, PECHAT_ID);
    assert_eq!(opening.intake.source_apparatus, PECHAT_ID);
    assert_eq!(opening.intake.source_operation, "print");
    assert!(opening.intake.current_location.is_empty());
    assert!(opening.intake.resume_apparatus.is_empty());
    assert_eq!(opening.intake.resume_stage_node_id, "apparatus");
    let assigned = [LAMINATION_ID.to_string()];

    let controls = service
        .queue_action_controls()
        .await
        .expect("opening WIP controls");
    let control = controls
        .get(LAMINATION_ID)
        .and_then(|orders| orders.get(order_id))
        .expect("lamination control");
    assert_eq!(
        control.interaction.opening_wip_mode,
        ApparatusQueuePreviousWipMode::ScanRequired
    );
    assert_eq!(
        control.interaction.previous_wip_mode,
        ApparatusQueuePreviousWipMode::NotRequired
    );
    let source_control = controls
        .get(PECHAT_ID)
        .and_then(|orders| orders.get(order_id))
        .expect("printing control");
    assert_eq!(
        source_control.interaction.opening_wip_mode,
        ApparatusQueuePreviousWipMode::NotRequired
    );
    assert!(
        control
            .allowed_actions
            .contains(&queue_state::ApparatusQueueAction::Start)
    );

    assert_eq!(
        service
            .apply_apparatus_queue_action_with_progress(
                LAMINATION_ID,
                order_id,
                queue_state::ApparatusQueueAction::Start,
                &assigned,
                worker_actor(),
                QueueProgressInput::default(),
            )
            .await,
        Err(ProductionMapError::ProgressQrRequired)
    );

    assert_eq!(
        service
            .apply_apparatus_queue_action_with_progress(
                LAMINATION_ID,
                order_id,
                queue_state::ApparatusQueueAction::Start,
                &assigned,
                worker_actor(),
                QueueProgressInput {
                    progress_batch_id: opening.batches[1].batch_id.clone(),
                    qr_payload: opening.batches[0].qr_payload.clone(),
                    ..QueueProgressInput::default()
                },
            )
            .await,
        Err(ProductionMapError::ProgressBatchNotAccepted)
    );

    for (index, source) in opening.batches.iter().enumerate() {
        service
            .apply_apparatus_queue_action_with_progress(
                LAMINATION_ID,
                order_id,
                queue_state::ApparatusQueueAction::Start,
                &assigned,
                worker_actor(),
                QueueProgressInput {
                    qr_payload: source.qr_payload.clone(),
                    ..QueueProgressInput::default()
                },
            )
            .await
            .expect("resume stage starts opening WIP");
        let in_use = service
            .opening_wip_batch(&source.batch_id, "")
            .await
            .expect("in-use opening WIP");
        assert_eq!(in_use.batch.wip_status, OpeningWipBatchStatus::InUse);
        assert_eq!(in_use.batch.used_by_apparatus, LAMINATION_ID);
        let usage = serde_json::json!(service.opening_wip_usage(&in_use.batch).await);
        assert_eq!(usage["worker_name"], worker_actor().display_name);
        assert_eq!(usage["at_unix"], in_use.batch.updated_at_unix);
        let mut unrelated = in_use.batch.clone();
        unrelated.order_id = "other-order".into();
        let stale = serde_json::json!(service.opening_wip_usage(&unrelated).await);
        assert_ne!(stale["worker_name"], worker_actor().display_name);

        service
            .apply_apparatus_queue_action_with_progress(
                LAMINATION_ID,
                order_id,
                queue_state::ApparatusQueueAction::Complete,
                &assigned,
                worker_actor(),
                lamination_complete_input(),
            )
            .await
            .expect("resume stage completes opening WIP roll");
        let processed = service
            .opening_wip_batch(&source.batch_id, "")
            .await
            .expect("processed opening WIP");
        assert_eq!(processed.batch.wip_status, OpeningWipBatchStatus::Processed);
        let usage = serde_json::json!(service.opening_wip_usage(&processed.batch).await);
        assert_eq!(usage["worker_name"], worker_actor().display_name);
        assert_eq!(usage["at_unix"], processed.batch.updated_at_unix);

        let states = service
            .apparatus_queue_states()
            .await
            .expect("queue states");
        let state = states
            .get(LAMINATION_ID)
            .and_then(|orders| orders.get(order_id))
            .map(String::as_str);
        if index + 1 < opening.batches.len() {
            assert_eq!(state, Some("pending"));
        } else {
            assert_eq!(state, Some("completed"));
        }
        assert_ne!(
            states
                .get(PECHAT_ID)
                .and_then(|orders| orders.get(order_id))
                .map(String::as_str),
            Some("completed")
        );
    }
}

#[tokio::test]
async fn opening_wip_source_allows_each_legal_next_stage_alternative() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store);
    let order_id = "zakaz-opening-wip-source-alternatives";
    let mut map = canonical_two_stage_map(
        order_id,
        PECHAT_ID,
        "7 ta rangli bosma aparat",
        LAMINATION_ID,
        "Laminatsiya 1",
    );
    let mut lamination_2 = map
        .nodes
        .iter()
        .find(|node| node.id == "second")
        .expect("first lamination alternative")
        .clone();
    lamination_2.id = "lamination-2".to_string();
    lamination_2.title = "Laminatsiya 2".to_string();
    lamination_2.apparatus_id = LAMINATION_2_ID.to_string();
    map.nodes.insert(3, lamination_2);
    map.edges = vec![
        ProductionMapEdge {
            from: "start".to_string(),
            to: "apparatus".to_string(),
            branch: String::new(),
        },
        ProductionMapEdge {
            from: "apparatus".to_string(),
            to: "second".to_string(),
            branch: String::new(),
        },
        ProductionMapEdge {
            from: "apparatus".to_string(),
            to: "lamination-2".to_string(),
            branch: String::new(),
        },
        ProductionMapEdge {
            from: "second".to_string(),
            to: "end".to_string(),
            branch: String::new(),
        },
        ProductionMapEdge {
            from: "lamination-2".to_string(),
            to: "end".to_string(),
            branch: String::new(),
        },
    ];
    service.upsert_map(map).await.expect("branched opening map");

    let mut input = opening_input(order_id, "opening-wip-source-alternatives-request");
    input.entry_apparatus.clear();
    input.current_location.clear();
    input.source_apparatus = PECHAT_ID.to_string();
    input.source_stage_node_id = "apparatus".to_string();
    service
        .create_opening_wip(input, admin_actor())
        .await
        .expect("opening WIP from branch source");

    let controls = service
        .queue_action_controls()
        .await
        .expect("branch controls");
    for apparatus in [LAMINATION_ID, LAMINATION_2_ID] {
        assert_eq!(
            controls
                .get(apparatus)
                .and_then(|orders| orders.get(order_id))
                .expect("alternative control")
                .interaction
                .opening_wip_mode,
            ApparatusQueuePreviousWipMode::ScanRequired,
        );
    }
}

#[tokio::test]
async fn opening_wip_source_can_be_reused_after_its_target_stage_is_completed() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store);
    let order_id = "zakaz-opening-wip-source-advance";
    service
        .upsert_map(print_lamination_rezka_map(order_id))
        .await
        .expect("three-stage opening map");

    let mut print_input = source_opening_input(
        order_id,
        "opening-wip-source-advance-print",
        PECHAT_ID,
        "apparatus",
    );
    print_input.batches.truncate(1);
    let print_opening = service
        .create_opening_wip(print_input, admin_actor())
        .await
        .expect("print-source Opening WIP");
    let assigned = [LAMINATION_ID.to_string()];
    service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            order_id,
            queue_state::ApparatusQueueAction::Start,
            &assigned,
            worker_actor(),
            QueueProgressInput {
                qr_payload: print_opening.batches[0].qr_payload.clone(),
                ..QueueProgressInput::default()
            },
        )
        .await
        .expect("lamination starts from print Opening WIP");
    service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            order_id,
            queue_state::ApparatusQueueAction::Complete,
            &assigned,
            worker_actor(),
            lamination_complete_input(),
        )
        .await
        .expect("lamination completes the final Opening WIP roll");

    let mut second_print_input = source_opening_input(
        order_id,
        "opening-wip-source-advance-print-again",
        PECHAT_ID,
        "apparatus",
    );
    second_print_input.batches.truncate(1);
    let second_print_opening = service
        .create_opening_wip(second_print_input, admin_actor())
        .await
        .expect("completed lamination accepts another print-source Opening WIP");
    assert_eq!(second_print_opening.intake.source_apparatus, PECHAT_ID);

    let controls = service
        .queue_action_controls()
        .await
        .expect("completed lamination reentry controls");
    let lamination_control = &controls[LAMINATION_ID][order_id];
    assert_eq!(
        lamination_control.state,
        queue_state::ApparatusQueueOrderState::Pending
    );
    assert_eq!(
        lamination_control.interaction.opening_wip_mode,
        ApparatusQueuePreviousWipMode::ScanRequired
    );
    assert!(
        lamination_control
            .allowed_actions
            .contains(&queue_state::ApparatusQueueAction::Start)
    );

    service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            order_id,
            queue_state::ApparatusQueueAction::Start,
            &assigned,
            worker_actor(),
            QueueProgressInput {
                qr_payload: second_print_opening.batches[0].qr_payload.clone(),
                ..QueueProgressInput::default()
            },
        )
        .await
        .expect("completed lamination starts another print Opening WIP");
    service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            order_id,
            queue_state::ApparatusQueueAction::Complete,
            &assigned,
            worker_actor(),
            lamination_complete_input(),
        )
        .await
        .expect("lamination completes another print Opening WIP");
    assert_eq!(
        service
            .opening_wip_batch(&second_print_opening.batches[0].batch_id, "")
            .await
            .expect("second print Opening WIP batch")
            .batch
            .wip_status,
        OpeningWipBatchStatus::Processed
    );

    let next = service
        .create_opening_wip(
            source_opening_input(
                order_id,
                "opening-wip-source-advance-lamination",
                LAMINATION_ID,
                "second",
            ),
            admin_actor(),
        )
        .await
        .expect("lamination-source Opening WIP remains available for rezka");
    assert_eq!(next.intake.source_apparatus, LAMINATION_ID);
    assert_eq!(next.intake.resume_stage_node_id, "second");
}

#[tokio::test]
async fn opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store);
    let order_id = "zakaz-opening-wip-delete-unused";
    service
        .upsert_map(apparatus_stage_map(order_id, LAMINATION_ID))
        .await
        .expect("opening order map");
    let opening = service
        .create_opening_wip(
            opening_input(order_id, "opening-wip-delete-unused-request"),
            admin_actor(),
        )
        .await
        .expect("opening WIP");

    let first = service
        .delete_opening_wip_batch(
            &opening.batches[0].batch_id,
            QueueActionActor {
                role: "brigader".to_string(),
                ref_: "brigader_opening_wip".to_string(),
                display_name: "Brigader".to_string(),
            },
            OpeningWipCancellation::fixture(&opening.batches[0]),
        )
        .await
        .expect("delete first unused batch");
    assert_eq!(first.batch.wip_status, OpeningWipBatchStatus::Void);
    assert_eq!(first.intake.status, OpeningWipIntakeStatus::Confirmed);

    let scanned = service.opening_wip_batch("", &first.batch.qr_payload).await.unwrap();
    assert_eq!(scanned.batch.voided_by_display_name, "Brigader");
    assert_eq!(scanned.batch.voided_at_unix, Some(first.batch.updated_at_unix));
    assert_eq!(service.opening_wip_batch("", &opening.batches[1].qr_payload)
        .await.unwrap().batch.wip_status, OpeningWipBatchStatus::Waiting);

    let mut collision = OpeningWipCancellation::fixture(&opening.batches[1]);
    collision.request_id = OpeningWipCancellation::fixture(&opening.batches[0]).request_id;
    assert_eq!(service.delete_opening_wip_batch(&opening.batches[1].batch_id, admin_actor(), collision).await,
        Err(ProductionMapError::OpeningWipIdempotencyConflict));
    assert_eq!(service.opening_wip_batch("", &opening.batches[1].qr_payload).await.unwrap().batch.wip_status,
        OpeningWipBatchStatus::Waiting);
    let last = service
        .delete_opening_wip_batch(&opening.batches[1].batch_id, admin_actor(),
            OpeningWipCancellation::fixture(&opening.batches[1]))
        .await
        .expect("delete last unused batch");
    assert_eq!(last.batch.wip_status, OpeningWipBatchStatus::Void);
    assert_eq!(last.intake.status, OpeningWipIntakeStatus::Cancelled);
    let rows = service.opening_wip_audit(None).await.unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].actor_role, "brigader");
    assert_eq!(rows[1].actor_ref, "brigader_opening_wip");
    assert_eq!(rows[0].actor_role, "admin");
    assert_ne!(rows[0].action_id, rows[1].action_id);
    let again = service.opening_wip_batch("", &first.batch.qr_payload).await.unwrap();
    assert_eq!(again.batch, scanned.batch);
    let rejected = service.apply_apparatus_queue_action_with_progress(
        LAMINATION_ID, order_id, queue_state::ApparatusQueueAction::Start,
        &[LAMINATION_ID.to_string()], worker_actor(),
        QueueProgressInput {
            qr_payload: first.batch.qr_payload.clone(),
            progress_batch_id: first.batch.batch_id.clone(),
            ..Default::default()
        },
    ).await;
    assert!(rejected.is_err(), "a cancelled intake cannot start a job");
    assert_eq!(service.opening_wip_batch("", &first.batch.qr_payload)
        .await.unwrap().batch, scanned.batch);
}

#[tokio::test]
async fn opening_wip_delete_rejects_non_admin_and_used_batch() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store);
    let order_id = "zakaz-opening-wip-delete-used";
    service
        .upsert_map(canonical_two_stage_map(
            order_id,
            PECHAT_ID,
            "7 ta rangli bosma aparat",
            LAMINATION_ID,
            "Laminatsiya 1",
        ))
        .await
        .expect("opening order map");
    let mut input = opening_input(order_id, "opening-wip-delete-used-request");
    input.entry_apparatus.clear();
    input.current_location.clear();
    input.source_apparatus = PECHAT_ID.to_string();
    input.source_stage_node_id = "apparatus".to_string();
    input.batches.truncate(1);
    let opening = service
        .create_opening_wip(input, admin_actor())
        .await
        .expect("opening WIP");
    let batch = &opening.batches[0];

    assert_eq!(
        service
            .delete_opening_wip_batch(&batch.batch_id, worker_actor(), OpeningWipCancellation::fixture(batch))
            .await,
        Err(ProductionMapError::OpeningWipDeleteForbidden),
    );

    service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            order_id,
            queue_state::ApparatusQueueAction::Start,
            &[LAMINATION_ID.to_string()],
            worker_actor(),
            QueueProgressInput {
                qr_payload: batch.qr_payload.clone(),
                ..QueueProgressInput::default()
            },
        )
        .await
        .expect("apparatchi starts with opening WIP");
    assert_eq!(
        service
            .delete_opening_wip_batch(&batch.batch_id, admin_actor(), OpeningWipCancellation::fixture(batch))
            .await,
        Err(ProductionMapError::OpeningWipDeleteLocked),
    );
    service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            order_id,
            queue_state::ApparatusQueueAction::Complete,
            &[LAMINATION_ID.to_string()],
            worker_actor(),
            lamination_complete_input(),
        )
        .await
        .expect("apparatchi completes opening WIP");
    assert_eq!(
        service
            .delete_opening_wip_batch(&batch.batch_id, admin_actor(), OpeningWipCancellation::fixture(batch))
            .await,
        Err(ProductionMapError::OpeningWipDeleteLocked),
    );
    assert!(service.opening_wip_audit(None).await.unwrap().is_empty());
}

#[tokio::test]
async fn mixed_opening_and_production_wip_accept_either_without_consuming_the_other() {
    for choose_opening in [false, true] {
        let store = Arc::new(MemoryProductionMapStore::new());
        let service = ProductionMapService::new_for_test(store.clone());
        let order = "zakaz-mixed-wip";
        service
            .upsert_map(print_lamination_rezka_map(order))
            .await
            .unwrap();
        let mut input = source_opening_input(order, "mixed-opening", LAMINATION_ID, "second");
        input.batches.truncate(1);
        let opening = service
            .create_opening_wip(input, admin_actor())
            .await
            .unwrap();
        for index in 1..=3 {
            let batch: OrderProgressBatch = serde_json::from_value(serde_json::json!({
                "batch_id": format!("mixed-produced-{index}"), "session_id": "lamination-run",
                "started_at_unix": 1, "completed_at_unix": index,
                "apparatus": LAMINATION_ID, "order_id": order,
                "action": "complete", "status": "completed", "produced_qty": 100.0,
                "uom": "m", "qr_payload": format!("MIXED-QR-{index}"),
                "label_item_code": "MIXED", "label_item_name": "Mixed WIP",
                "executor_name": "Worker", "worker_role": "aparatchi",
                "worker_ref": "lamination-worker", "worker_display_name": "Worker",
                "wip_status": "waiting", "current_apparatus": LAMINATION_ID,
                "next_apparatus": REZKA_ID,
                "payload_json": {"stage_node_id": "second", "next_stage_node_id": "rezka"}
            }))
            .unwrap();
            ProductionMapStorePort::put_order_progress_batch(store.as_ref(), batch)
                .await
                .unwrap();
        }
        let controls = service.queue_action_controls().await.unwrap();
        let control = &controls[REZKA_ID][order];
        assert_eq!(
            control.interaction.opening_wip_mode,
            ApparatusQueuePreviousWipMode::ScanRequired
        );
        assert_eq!(
            control.interaction.previous_wip_mode,
            ApparatusQueuePreviousWipMode::ScanRequired
        );
        assert!(
            control
                .allowed_actions
                .contains(&queue_state::ApparatusQueueAction::Start)
        );
        let batches = service
            .wip_progress_batches(WipProgressBatchQuery::new(
                LAMINATION_ID,
                REZKA_ID,
                "",
                Some(OrderProgressBatchWipStatus::Waiting),
                false,
                order,
                250,
            ))
            .await
            .unwrap();
        assert_eq!(batches.len(), 3);
        for batch in &batches {
            service
                .start_input_for_qr(REZKA_ID, order, &batch.batch_id, &batch.qr_payload)
                .await
                .unwrap();
        }
        let selected_qr = if choose_opening {
            opening.batches[0].qr_payload.as_str()
        } else {
            "MIXED-QR-2"
        };
        service
            .apply_apparatus_queue_action_with_progress(
                REZKA_ID,
                order,
                queue_state::ApparatusQueueAction::Start,
                &[REZKA_ID.into()],
                worker_actor(),
                QueueProgressInput {
                    qr_payload: selected_qr.into(),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let old = service
            .opening_wip_batch(&opening.batches[0].batch_id, "")
            .await
            .unwrap();
        assert_eq!(
            old.batch.wip_status,
            if choose_opening {
                OpeningWipBatchStatus::InUse
            } else {
                OpeningWipBatchStatus::Waiting
            }
        );
        for index in 1..=3 {
            let batch = service
                .progress_batch_for_qr("", &format!("MIXED-QR-{index}"))
                .await
                .unwrap();
            assert_eq!(
                batch.wip_status,
                if !choose_opening && index == 2 {
                    OrderProgressBatchWipStatus::InUse
                } else {
                    OrderProgressBatchWipStatus::Waiting
                }
            );
        }
    }
}

#[tokio::test]
async fn opening_wip_merge_control_requires_another_waiting_roll() {
    let service = ProductionMapService::new_for_test(Arc::new(MemoryProductionMapStore::new()));
    let order = "zakaz-opening-merge-control";
    service
        .upsert_map(print_lamination_rezka_map(order))
        .await
        .unwrap();
    let opening = service
        .create_opening_wip(
            source_opening_input(
                order,
                "opening-merge-control",
                LAMINATION_ID,
                "second",
            ),
            admin_actor(),
        )
        .await
        .unwrap();
    for (index, action) in [
        queue_state::ApparatusQueueAction::Start,
        queue_state::ApparatusQueueAction::Merge,
    ]
    .into_iter()
    .enumerate()
    {
        service
            .apply_apparatus_queue_action_with_progress(
                REZKA_ID,
                order,
                action,
                &[REZKA_ID.into()],
                worker_actor(),
                QueueProgressInput {
                    qr_payload: opening.batches[index].qr_payload.clone(),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let controls = service.queue_action_controls().await.unwrap();
        assert_eq!(
            controls[REZKA_ID][order]
                .allowed_actions
                .contains(&queue_state::ApparatusQueueAction::Merge),
            index == 0,
            "Only a remaining waiting opening WIP roll may enable Merge"
        );
    }
    let previous = service.opening_wip_batch(&opening.batches[0].batch_id, "").await.unwrap();
    let current = service.opening_wip_batch(&opening.batches[1].batch_id, "").await.unwrap();
    for (batch, status) in [(&previous.batch, "processed"), (&current.batch, "in_use")] {
        let usage = serde_json::json!(service.opening_wip_usage(batch).await);
        assert_eq!(usage["status"], status);
        assert_eq!(usage["worker_name"], worker_actor().display_name);
        assert_eq!(usage["at_unix"], batch.updated_at_unix);
    }
}

#[tokio::test]
async fn hidden_completed_order_with_opening_wip_keeps_strict_queue_priority() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = ProductionMapService::new_for_test(store.clone());
    let head = "zakaz-opening-hidden";
    let next = "zakaz-opening-visible";
    for id in [head, next] {
        service
            .upsert_map(apparatus_stage_map(id, LAMINATION_ID))
            .await
            .unwrap();
    }
    service
        .create_opening_wip(opening_input(head, "hidden-opening"), admin_actor())
        .await
        .unwrap();
    service
        .set_apparatus_sequence(LAMINATION_ID, vec![head.into(), next.into()])
        .await
        .unwrap();
    store
        .put_apparatus_queue_states(LAMINATION_ID, [(head.into(), "completed".into())].into())
        .await
        .unwrap();
    service.notify_live();

    let (page, _) = service
        .order_snapshot_shared_with_revision(&[next.into()])
        .await
        .unwrap();
    let full = service.queue_action_controls().await.unwrap();
    let visible = &page.queue_action_controls[LAMINATION_ID][next];
    assert_eq!(visible, &full[LAMINATION_ID][next]);
    assert_eq!(visible.interaction.blocking_reason_code, "waiting_sequence");
}
