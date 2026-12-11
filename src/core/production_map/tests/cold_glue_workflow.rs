use super::*;
use queue_state::ApparatusQueueAction as A;

#[tokio::test]
async fn cold_glue_accepts_print_or_lamination_qr_and_keeps_its_own_output_identity() {
    for after_lamination in [false, true] {
        let store = Arc::new(MemoryProductionMapStore::new());
        let (service, apparatus_service) =
            service_with_apparatus_store(store.clone(), &[(FLOW_PECHAT_ID, "Bosma")]).await;
        let actor = QueueActionActor {
            role: "aparatchi".into(),
            ref_: "cold-glue-worker".into(),
            display_name: "Holodniy kley operatori".into(),
        };
        let order = "zakaz-cold-glue-qr-flow";
        let mut map = if after_lamination {
            three_stage_map(order, FLOW_PECHAT_ID, LAMINATION_1_ID, COLD_GLUE_ID, 1)
        } else {
            two_stage_map(order, FLOW_PECHAT_ID, COLD_GLUE_ID)
        };
        for node in &mut map.nodes {
            node.rezka_kadr_count = None;
        }
        service.upsert_map(map).await.unwrap();
        // A scanned upstream WIP reuses material exactly as on lamination.
        set_test_material_rule(
            &apparatus_service,
            ApparatusMaterialRuleUpsert {
                apparatus: COLD_GLUE_ID.into(),
                requires_material: true,
                start_policy: RawMaterialStartPolicy::StateAll,
                item_groups: vec!["Kley".into()],
                requirement_groups: Vec::new(),
            },
        )
        .await;
        let print_batch = pause_first_stage_batch(&service, order, FLOW_PECHAT_ID, &actor, 20.0)
            .await
            .unwrap();
        let input = if after_lamination {
            service
                .apply_apparatus_queue_action_with_progress(
                    LAMINATION_1_ID,
                    order,
                    A::Start,
                    &[LAMINATION_1_ID.into()],
                    actor.clone(),
                    QueueProgressInput {
                        qr_payload: print_batch.qr_payload.clone(),
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            service
                .apply_apparatus_queue_action_with_progress(
                    LAMINATION_1_ID,
                    order,
                    A::Pause,
                    &[LAMINATION_1_ID.into()],
                    actor.clone(),
                    QueueProgressInput {
                        produced_qty: Some(20.0),
                        uom: "kg".into(),
                        ..Default::default()
                    },
                )
                .await
                .unwrap()
                .progress_batch
                .unwrap()
        } else {
            print_batch.clone()
        };
        let controls = service.queue_action_controls().await.unwrap();
        let control = &controls[COLD_GLUE_ID][order];
        assert_eq!(
            control.interaction.previous_wip_mode,
            ApparatusQueuePreviousWipMode::ScanRequired
        );
        assert_eq!(
            control.interaction.start_materials_mode,
            ApparatusQueueStartMaterialsMode::Hidden
        );
        assert_eq!(
            service
                .apply_apparatus_queue_action_with_progress(
                    COLD_GLUE_ID,
                    order,
                    A::Start,
                    &[COLD_GLUE_ID.into()],
                    actor.clone(),
                    QueueProgressInput::default(),
                )
                .await,
            Err(ProductionMapError::ProgressQrRequired)
        );
        if after_lamination {
            assert!(
                service
                    .apply_apparatus_queue_action_with_progress(
                        COLD_GLUE_ID,
                        order,
                        A::Start,
                        &[COLD_GLUE_ID.into()],
                        actor.clone(),
                        QueueProgressInput {
                            qr_payload: print_batch.qr_payload.clone(),
                            ..Default::default()
                        },
                    )
                    .await
                    .is_err(),
                "QR must match the immediately preceding stage"
            );
        }
        let started = service
            .apply_apparatus_queue_action_with_material_scan_and_progress(
                MaterialScanProgressAction {
                    apparatus: COLD_GLUE_ID,
                    order_id: order,
                    action: A::Start,
                    assigned_apparatus: &[COLD_GLUE_ID.into()],
                    actor: actor.clone(),
                    material_barcodes: &[],
                    state_material_barcodes: &[],
                    progress: QueueProgressInput {
                        qr_payload: input.qr_payload.clone(),
                        ..Default::default()
                    },
                    qolip_validation: None,
                },
            )
            .await
            .unwrap();
        assert_eq!(started.states[order], "in_progress");
        assert_eq!(
            started.session.unwrap().payload_json["input_progress_batch_id"],
            input.batch_id
        );
        assert_eq!(
            store
                .progress_batch(&input.batch_id)
                .await
                .unwrap()
                .unwrap()
                .used_by_apparatus,
            COLD_GLUE_ID
        );
        assert_eq!(
            service
                .apply_apparatus_queue_action_with_progress(
                    COLD_GLUE_ID,
                    order,
                    A::Complete,
                    &[COLD_GLUE_ID.into()],
                    actor.clone(),
                    QueueProgressInput {
                        produced_qty: Some(20.0),
                        uom: "kg".into(),
                        force_full_completion_metrics: true,
                        ..Default::default()
                    },
                )
                .await,
            Err(ProductionMapError::LaminatsiyaCompletionMetricsRequired)
        );
        let completed = service
            .apply_apparatus_queue_action_with_progress(
                COLD_GLUE_ID,
                order,
                A::Complete,
                &[COLD_GLUE_ID.into()],
                actor,
                QueueProgressInput {
                    produced_qty: Some(20.0),
                    uom: "kg".into(),
                    finished_goods_kg: Some(20.0),
                    finished_goods_meter: Some(100.0),
                    lamination_print_leftover_rolls: Some(1.0),
                    lamination_film_leftover_rolls: Some(1.0),
                    total_waste: Some(1.0),
                    force_full_completion_metrics: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let output = completed.progress_batch.unwrap();
        assert_eq!(output.apparatus, COLD_GLUE_ID);
        assert_eq!(output.parent_batch_id, input.batch_id);
        assert_eq!(
            store
                .progress_batch(&input.batch_id)
                .await
                .unwrap()
                .unwrap()
                .wip_status,
            OrderProgressBatchWipStatus::Processed
        );
    }
}

#[tokio::test]
async fn flexo_lak_claims_bosma_roll_and_sends_output_to_rezka() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let (service, _) =
        service_with_apparatus_store(store.clone(), &[(FLOW_PECHAT_ID, "Bosma")]).await;
    let flexo = "apparatus:default:asset-005";
    let order = "zakaz-flexo-lak";
    let mut map = three_stage_map(order, FLOW_PECHAT_ID, flexo, REZKA_ID, 1);
    map.nodes.iter_mut().find(|n| n.id == "second").unwrap().flexo_lak = true;
    let mut bypass = map.clone();
    bypass.edges.push(ProductionMapEdge {
        from: "apparatus".into(),
        to: "third".into(),
        branch: String::new(),
    });
    assert!(matches!(service.upsert_map(bypass).await, Err(ProductionMapError::InvalidFlexoLakRoute)));
    service.upsert_map(map).await.unwrap();
    let print_order = "zakaz-ordinary-flexo";
    service.upsert_map(canonical_apparatus_stage_map(print_order, flexo, "Flexo pechat"))
        .await.unwrap();
    service.set_apparatus_sequence(flexo, vec![print_order.into(), order.into()])
        .await.unwrap();
    let actor = QueueActionActor {
        role: "aparatchi".into(),
        ref_: "flexo-worker".into(),
        display_name: "Flexo worker".into(),
    };
    let print = pause_first_stage_batch(&service, order, FLOW_PECHAT_ID, &actor, 20.0)
        .await.unwrap();
    let control = &service.queue_action_controls().await.unwrap()[flexo][order];
    assert_eq!(control.interaction.previous_wip_mode, ApparatusQueuePreviousWipMode::ScanRequired);
    assert_eq!(control.interaction.start_materials_mode, ApparatusQueueStartMaterialsMode::Hidden);
    assert!(!service.qolip_validation_required_for_action(flexo, order, A::Start).await.unwrap());
    let assignments = [flexo.to_owned()];
    assert!(matches!(service.apply_apparatus_queue_action_with_progress(
        flexo, order, A::Start, &assignments, actor.clone(), QueueProgressInput::default(),
    ).await, Err(ProductionMapError::ProgressQrRequired)));
    service.apply_apparatus_queue_action_with_material_scan_and_progress(MaterialScanProgressAction {
        apparatus: flexo, order_id: order, action: A::Start, assigned_apparatus: &assignments,
        actor: actor.clone(), material_barcodes: &[], state_material_barcodes: &[],
        qolip_validation: None,
        progress: QueueProgressInput { qr_payload: print.qr_payload, ..Default::default() },
    }).await.unwrap();
    let output = service.apply_apparatus_queue_action_with_progress(
        flexo, order, A::Complete, &assignments, actor,
        QueueProgressInput {
            produced_qty: Some(20.0),
            finished_goods_kg: Some(20.0),
            finished_goods_meter: Some(100.0),
            lamination_print_leftover_rolls: Some(0.0),
            total_waste: Some(0.0),
            force_full_completion_metrics: true,
            ..Default::default()
        },
    ).await.unwrap().progress_batch.unwrap();
    assert_eq!(output.apparatus, flexo);
    assert_eq!(output.parent_batch_id, print.batch_id);
    assert_eq!(output.next_apparatus, REZKA_ID);
    assert_eq!(output.lamination_film_leftover_rolls, None);
}

#[tokio::test]
async fn flexo_lak_map_placement_uses_the_selected_predecessor_qr() {
    for (source, destination) in [("apparatus", LAMINATION_1_ID), ("second", REZKA_ID)] {
        let store = Arc::new(MemoryProductionMapStore::new());
        let (service, apparatus) =
            service_with_apparatus_store(store, &[(FLOW_PECHAT_ID, "Bosma")]).await;
        let catalog = apparatus.list_runtime_configurations().await.unwrap();
        let order = "zakaz-flexo-lak-placement";
        let mut direct = three_stage_map(order, FLOW_PECHAT_ID, LAMINATION_1_ID, REZKA_ID, 1);
        direct.width_mm = Some(650.0);
        let (map, batches) = crate::core::production_map::flexo_lak::plan_selection(
            &direct, &Default::default(), &catalog, &Default::default(), None, Some(source), None,
        ).unwrap();
        assert!(batches.is_empty());
        let stage = map.nodes.iter().find(|node| node.flexo_lak).unwrap();
        assert!(map.edges.iter().any(|edge| edge.from == source && edge.to == stage.id));
        service.upsert_map(map).await.unwrap();

        let print_order = "zakaz-flexo-ordinary-print";
        service.upsert_map(canonical_apparatus_stage_map(print_order, FLEXO_ID, "Flexo pechat"))
            .await.unwrap();
        service.set_apparatus_sequence(FLEXO_ID, vec![print_order.into(), order.into()])
            .await.unwrap();
        let actor = QueueActionActor {
            role: "aparatchi".into(),
            ref_: "lak-worker".into(),
            display_name: "Lak worker".into(),
        };
        let printed = pause_first_stage_batch(&service, order, FLOW_PECHAT_ID, &actor, 20.0)
            .await.unwrap();
        let assert_rejected = |qr_payload: String| {
            let service = &service;
            let actor = actor.clone();
            async move {
                service.apply_apparatus_queue_action_with_progress(
                    FLEXO_ID, order, A::Start, &[FLEXO_ID.into()], actor,
                    QueueProgressInput { qr_payload, ..Default::default() },
                ).await
            }
        };
        assert!(matches!(assert_rejected(String::new()).await, Err(ProductionMapError::ProgressQrRequired)));
        let input = if source == "second" {
            assert!(assert_rejected(printed.qr_payload.clone()).await.is_err());
            service.apply_apparatus_queue_action_with_progress(
                LAMINATION_1_ID, order, A::Start, &[LAMINATION_1_ID.into()], actor.clone(),
                QueueProgressInput { qr_payload: printed.qr_payload, ..Default::default() },
            ).await.unwrap();
            service.apply_apparatus_queue_action_with_progress(
                LAMINATION_1_ID, order, A::Pause, &[LAMINATION_1_ID.into()], actor.clone(),
                QueueProgressInput { produced_qty: Some(20.0), uom: "kg".into(), ..Default::default() },
            ).await.unwrap().progress_batch.unwrap()
        } else {
            printed
        };
        assert_eq!(input.next_apparatus, FLEXO_ID);
        let control = &service.queue_action_controls().await.unwrap()[FLEXO_ID][order];
        assert_eq!(control.interaction.previous_wip_mode, ApparatusQueuePreviousWipMode::ScanRequired);
        assert_eq!(control.interaction.start_materials_mode, ApparatusQueueStartMaterialsMode::Hidden);
        service.apply_apparatus_queue_action_with_material_scan_and_progress(MaterialScanProgressAction {
            apparatus: FLEXO_ID, order_id: order, action: A::Start, assigned_apparatus: &[FLEXO_ID.into()],
            actor: actor.clone(), material_barcodes: &[], state_material_barcodes: &[],
            qolip_validation: None,
            progress: QueueProgressInput { qr_payload: input.qr_payload, ..Default::default() },
        }).await.unwrap();
        let output = service.apply_apparatus_queue_action_with_progress(
            FLEXO_ID, order, A::Complete, &[FLEXO_ID.into()], actor,
            QueueProgressInput {
                produced_qty: Some(20.0), finished_goods_kg: Some(20.0), finished_goods_meter: Some(100.0),
                lamination_print_leftover_rolls: Some(0.0), total_waste: Some(0.0),
                force_full_completion_metrics: true, ..Default::default()
            },
        ).await.unwrap().progress_batch.unwrap();
        assert_eq!(output.parent_batch_id, input.batch_id);
        assert_eq!(output.next_apparatus, destination);
        assert_eq!(output.payload_json["flexo_lak_coated"], true);
        assert_eq!(output.lamination_film_leftover_rolls, None);
    }
}

#[tokio::test]
async fn flexo_lak_edit_preserves_qr_and_existing_rezka_route() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let (service, apparatus) =
        service_with_apparatus_store(store.clone(), &[(FLOW_PECHAT_ID, "Bosma")]).await;
    let order = "zakaz-enable-flexo-lak";
    let mut previous = two_stage_map(order, FLOW_PECHAT_ID, REZKA_ID);
    previous.width_mm = Some(650.0);
    previous
        .nodes
        .iter_mut()
        .find(|n| n.id == "second")
        .unwrap()
        .rezka_kadr_count = Some(1);
    service.upsert_map(previous.clone()).await.unwrap();
    let actor = QueueActionActor {
        role: "aparatchi".into(),
        ref_: "printer".into(),
        display_name: "Printer".into(),
    };
    let printed = pause_first_stage_batch(&service, order, FLOW_PECHAT_ID, &actor, 20.0)
        .await
        .unwrap();
    let mut facts = store.map_edit_facts(order).await.unwrap();
    let catalog = apparatus.list_runtime_configurations().await.unwrap();
    let (map, rerouted) = crate::core::production_map::flexo_lak::plan_enable(
        &previous,
        &facts,
        &catalog,
        &Default::default(),
    )
    .unwrap();
    let lak = map.nodes.iter().find(|node| node.flexo_lak).unwrap();
    assert_eq!(rerouted.len(), 1);
    assert_eq!(rerouted[0].batch_id, printed.batch_id);
    assert_eq!(rerouted[0].qr_payload, printed.qr_payload);
    assert_eq!(rerouted[0].apparatus, printed.apparatus);
    assert_eq!(rerouted[0].revision, printed.revision);
    assert_eq!(rerouted[0].next_apparatus, FLEXO_ID);
    let mut rollback = store.map_edit_facts(order).await.unwrap();
    rollback.batches = rerouted.clone();
    let (direct, restored) = crate::core::production_map::flexo_lak::plan_disable(
        &map, &rollback, &catalog, &Default::default(), None,
    ).unwrap();
    assert!(!direct.nodes.iter().any(|n| n.flexo_lak));
    assert_eq!(restored, vec![printed.clone()]);
    assert_eq!(chain::next_work_stage_for_node(&direct, "apparatus").unwrap().node_id, "second");
    // Legacy rolls without snapshots can still return to a unique machine.
    rollback.batches[0].payload_json.as_object_mut().unwrap().remove("flexo_lak_return_route");
    assert_eq!(crate::core::production_map::flexo_lak::plan_disable(
        &map, &rollback, &catalog, &Default::default(), None,
    ).unwrap().1, restored);
    // A lost Start receipt must retain the stage, without making a worker
    // close a second time when every selected roll was returned.
    rollback.queue_states.insert(FLEXO_ID.into(), "in_progress".into());
    let (history, unused) = crate::core::production_map::flexo_lak::plan_disable(
        &map, &rollback, &catalog, &Default::default(), None,
    ).unwrap();
    assert_eq!(unused, restored);
    assert!(crate::core::production_map::flexo_lak::history_retained(&history));
    let idle = crate::core::production_map::stage_execution::stage_work_statuses(
        &history, &[], &[], &Default::default(), &[],
    );
    assert!(idle.iter().find(|s| s.stage_node_id == lak.id).unwrap().completed);
    let token =
        |batch| crate::core::production_map::flexo_lak::selection_token(&previous, 0, &[batch]);
    let mut replacement = printed.clone();
    replacement.batch_id = "different-roll".into();
    assert_ne!(token(printed.clone()), token(replacement));
    let mut corrected = printed.clone();
    corrected.revision += 1;
    assert_ne!(token(printed.clone()), token(corrected));
    assert!(
        map.edges
            .iter()
            .any(|edge| edge.from == lak.id && edge.to == "second")
    );

    facts
        .queue_states
        .insert(REZKA_ID.into(), "in_progress".into());
    let mut handled_roll = printed.clone();
    handled_roll.batch_id = "returned-roll".into();
    handled_roll.qr_payload = "returned-qr".into();
    let mut claimed = printed.clone();
    claimed.batch_id = "claimed-roll".into();
    claimed.qr_payload = "claimed-qr".into();
    claimed.used_by_apparatus = REZKA_ID.into();
    claimed.used_by_session_id = "cut-session".into();
    claimed.wip_status = OrderProgressBatchWipStatus::InUse;
    facts
        .batches
        .extend([handled_roll.clone(), claimed.clone()]);
    let handled = [handled_roll.batch_id.clone()].into_iter().collect();
    let (partial, selected) =
        crate::core::production_map::flexo_lak::plan_enable(&previous, &facts, &catalog, &handled)
            .unwrap();
    assert_eq!(selected.len(), 1);
    assert!(previous.edges.iter().all(|e| partial.edges.contains(e)));
    assert_eq!(selected[0].qr_payload, printed.qr_payload);
    assert_eq!(
        chain::next_work_stage_for_node(&partial, "apparatus")
            .unwrap()
            .node_id,
        "second"
    );
    let mut without_waiting = facts;
    without_waiting
        .batches
        .retain(|b| b.batch_id != printed.batch_id);
    assert!(
        crate::core::production_map::flexo_lak::plan_enable(
            &previous,
            &without_waiting,
            &catalog,
            &handled,
        )
        .unwrap_err()
        .to_string()
        .contains("rulon qolmagan")
    );

    store.put_map(partial.clone()).await.unwrap();
    for batch in [&selected[0], &handled_roll, &claimed] {
        store.put_order_progress_batch(batch.clone()).await.unwrap();
    }
    assert!(
        service
            .start_input_for_qr(REZKA_ID, order, "", &printed.qr_payload)
            .await
            .is_err()
    );
    assert!(
        service
            .start_input_for_qr(FLEXO_ID, order, "", &handled_roll.qr_payload)
            .await
            .is_err()
    );
    assert!(
        service
            .start_input_for_qr(REZKA_ID, order, "", &handled_roll.qr_payload)
            .await
            .is_ok()
    );
    let assignments = [FLEXO_ID.into()];
    service
        .apply_apparatus_queue_action_with_progress(
            FLEXO_ID,
            order,
            A::Start,
            &assignments,
            actor.clone(),
            QueueProgressInput {
                qr_payload: printed.qr_payload,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let result = service
        .apply_apparatus_queue_action_with_progress(
            FLEXO_ID,
            order,
            A::Complete,
            &assignments,
            actor.clone(),
            QueueProgressInput {
                produced_qty: Some(20.0),
                finished_goods_kg: Some(20.0),
                finished_goods_meter: Some(100.0),
                lamination_print_leftover_rolls: Some(0.0),
                total_waste: Some(0.0),
                force_full_completion_metrics: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(result.states[order], "completed");
    let coated = result.progress_batch.unwrap();
    assert_eq!(coated.parent_batch_id, printed.batch_id);
    assert_eq!(coated.payload_json["flexo_lak_coated"], true);
    let mut legacy = coated.clone();
    legacy.payload_json.as_object_mut().unwrap().remove("flexo_lak_coated");
    store.put_order_progress_batch(legacy).await.unwrap();
    assert!(
        service
            .start_input_for_qr(REZKA_ID, order, "", &coated.qr_payload)
            .await
            .is_ok()
    );
    service
        .apply_apparatus_queue_action_with_progress(
            REZKA_ID,
            order,
            A::Start,
            &[REZKA_ID.into()],
            actor.clone(),
            QueueProgressInput {
                qr_payload: handled_roll.qr_payload,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(matches!(
        service
            .apply_apparatus_queue_action_with_progress(
                REZKA_ID,
                order,
                A::Merge,
                &[REZKA_ID.into()],
                actor,
                QueueProgressInput {
                    qr_payload: coated.qr_payload,
                    ..Default::default()
                }
            )
            .await,
        Err(ProductionMapError::MergeInputNotAccepted)
    ));
    assert_eq!(
        store
            .progress_batch(&claimed.batch_id)
            .await
            .unwrap()
            .unwrap()
            .used_by_session_id,
        claimed.used_by_session_id
    );
}
