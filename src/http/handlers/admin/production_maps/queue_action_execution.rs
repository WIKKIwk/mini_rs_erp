async fn execute_queue_action(
    resume: Option<&ResumeRequest>,
    roll: Option<&RollRequest>,
    state: &AppState,
    principal: &Principal,
    headers: &HeaderMap,
    include_control: bool,
    input: QueueActionCommand,
    apparatus: &QueueApparatusMetadata,
    assigned_apparatus: Vec<String>,
    state_material_barcodes: Vec<String>,
    material_start_required: bool,
    returned_paint_report: Option<crate::core::returned_paint::ReturnedPaintRequest>,
) -> Result<Response, AdminError> {
    if matches!(input.action, queue_state::ApparatusQueueAction::Start | queue_state::ApparatusQueueAction::Resume) {
        let map = state.production_maps.raw_map(&input.order_id).await
            .map_err(production_map_error)?
            .ok_or_else(|| production_map_error(ProductionMapError::MapNotFound))?;
        state.qolip.require_qolips_available_for_production_map(&map).await.map_err(qolip_queue_error)?;
    }
    let qolip_preparations = if state.production_maps.qolip_validation_required_for_action(
        &input.apparatus, &input.order_id, input.action,
    ).await.map_err(production_map_error)? {
        prepare_qolips_for_bosma_start(state, principal, &input, apparatus).await?
    } else {
        Vec::new()
    };
    let qolip_validation = TrustedQolipStartValidation::from_preparations(
        &apparatus.id,
        &input.order_id,
        &qolip_preparations,
    );
    let frame_specific_metrics = !input.progress.rezka_frames.is_empty();
    let recording_rezka_frame = input.progress.rezka_record_frame_index.is_some();
    let rezka_order_map = if apparatus.is_rezka() && frame_specific_metrics {
        Some(state
            .production_maps
            .raw_map(&input.order_id)
            .await
            .map_err(production_map_error)?
            .ok_or_else(|| production_map_error(ProductionMapError::MapNotFound))?)
    } else {
        None
    };
    let fallback_gross_qty = input.progress.gross_qty.or(input.progress.finished_goods_kg);
    let fallback_bobina_kg = input.progress.bobina_kg;
    let QueueActionCommand {
        apparatus: input_apparatus,
        order_id,
        action,
        materials,
        progress,
        completion: _,
        print,
        print_preflight_hold_id,
        rezka_net_confirmation,
        qolip_confirmation,
    } = input;
    let mut prepared = state
        .production_maps
        .prepare_apparatus_queue_action_with_material_scan_and_progress(
            MaterialScanProgressAction {
                apparatus: &input_apparatus,
                order_id: &order_id,
                action,
                assigned_apparatus: &assigned_apparatus,
                actor: queue_action_actor(principal),
                material_barcodes: &materials.scan_barcodes,
                state_material_barcodes: &state_material_barcodes,
                progress,
                qolip_validation,
            },
        )
        .await
        .map_err(production_map_error)?;
    let resume_receipt = resume.map(|request| request.bind(&mut prepared));
    let receipt = roll.map(|request| request.bind(&mut prepared)).transpose()?;
    // A roll can move after the request's initial material check.
    if !material_start_required && prepared.reacquires_print_transfer_materials() {
        return Err(production_map_error(ProductionMapError::RawMaterialScanRequired));
    }
    prepared.attach_print_preflight_hold_id(&print_preflight_hold_id);
    if apparatus.is_rezka() {
        if let Some(proof) = rezka_net_confirmation {
            prepared.attach_rezka_net_confirmation(proof).map_err(production_map_error)?;
        }
        // Never trust an old device's output_paddon_code. Resolve the user's
        // current server selection inside the output commit transaction.
        prepared.attach_active_paddon();
    }
    if !qolip_preparations.is_empty() {
        prepared.attach_qolip_catalog_set(
            &qolip_preparations
                .iter()
                .map(|preparation| preparation.spec.clone())
                .collect::<Vec<_>>(),
        );
    }
    if let Some(confirmation) = &qolip_confirmation {
        prepared.attach_automatic_qolip_confirmation(confirmation);
    }
    let qolip_checkouts = qolip_preparations
        .into_iter()
        .filter_map(|preparation| preparation.checkout)
        .collect::<Vec<_>>();
    let scanned_barcodes_for_plan =
        if matches!(action, queue_state::ApparatusQueueAction::Start)
            && !prepared.material_scan_skipped()
        {
            materials.scan_barcodes.clone()
        } else {
            Vec::new()
        };
    let mut raw_material_stock_transitions = Vec::new();
    if material_start_required {
        let material_stock_barcodes = materials.scan_barcodes;
        if !prepared.material_scan_skipped() && !material_stock_barcodes.is_empty() {
            raw_material_stock_transitions.push(RawMaterialStockTransition::new(
                RawMaterialStockTransitionKind::InUse,
                material_stock_barcodes,
                &order_id,
            ));
        }
    }
    let completed_material_barcodes =
        if prepared.settles_completion_materials() {
            raw_material_barcodes_for_order_apparatus(state, &order_id, &input_apparatus)
                .await?
        } else {
            Vec::new()
        };
    if !completed_material_barcodes.is_empty() {
        raw_material_stock_transitions.push(RawMaterialStockTransition::new(
            RawMaterialStockTransitionKind::Complete,
            completed_material_barcodes,
            &order_id,
        ));
    }
    let result = state
        .production_maps
        .commit_prepared_queue_action_with_raw_material_stock(
            prepared,
            raw_material_stock_transitions.clone(),
            qolip_checkouts,
            returned_paint_report,
        )
        .await
        .map_err(production_map_error)?;
    let mut result = result;
    // Local cards receive a prepared label only after the business commit.
    // Printer failures retry the saved QR through reprint, never the write.
    let print_requests = if action.records_progress_output()
        && (!recording_rezka_frame || print.print_transport.trim().eq_ignore_ascii_case("offline"))
    {
        let batches = if result.progress_batches.is_empty() {
            result.progress_batch.as_slice()
        } else {
            result.progress_batches.as_slice()
        };
        batches.iter()
            .map(|batch| ProgressLabelPrintRequest {
                driver_url: print.driver_url.clone(),
                qr_payload: batch.qr_payload.clone(),
                item_code: batch.label_item_code.clone(),
                item_name: batch.label_item_name.clone(),
                apparatus: batch.apparatus.clone(),
                apparatus_display_name: apparatus.display_name.clone(),
                customer_name: print.customer_name.trim().to_string(),
                executor_name: batch.executor_name.clone(),
                printer: print.printer.clone(),
                print_mode: print.print_mode.clone(),
                gross_qty: if frame_specific_metrics {
                    batch
                        .payload_json
                        .get("gross_qty")
                        .and_then(serde_json::Value::as_f64)
                        .or(batch.finished_goods_kg)
                        .unwrap_or(batch.produced_qty)
                } else {
                    fallback_gross_qty.unwrap_or(batch.produced_qty)
                },
                tare_enabled: if frame_specific_metrics {
                    batch.bobina_kg.is_some_and(|value| value > 0.0)
                } else {
                    fallback_bobina_kg.is_some_and(|value| value > 0.0)
                },
                tare_kg: if frame_specific_metrics {
                    batch.bobina_kg.unwrap_or(0.0)
                } else {
                    fallback_bobina_kg.unwrap_or(0.0)
                },
                include_bobina_in_net: batch.payload_json
                    .get("include_bobina_in_net")
                    .and_then(serde_json::Value::as_bool) == Some(true),
                progress_qty: if frame_specific_metrics {
                    batch.finished_goods_meter.unwrap_or(batch.produced_qty)
                } else {
                    batch.produced_qty
                },
                unit: "kg".to_string(),
                progress_unit: if batch.uom.trim().is_empty() {
                    "m".to_string()
                } else {
                    batch.uom.clone()
                },
                label_kind: "progress".to_string(),
                print_count: if frame_specific_metrics {
                    automatic_rezka_label_count(rezka_order_map.as_ref(), batch)
                } else {
                    print.print_count
                },
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let mut warehouse_stock_update_warehouses =
        std::mem::take(&mut result.raw_material_stock_warehouses);
    if !raw_material_stock_transitions.is_empty() && !result.raw_material_stock_committed {
        for transition in &raw_material_stock_transitions {
            let updates = match transition.kind {
                RawMaterialStockTransitionKind::InUse => {
                    state
                        .gscale
                        .mark_raw_material_stock_in_use(&transition.barcodes, &transition.order_id)
                        .await
                }
                RawMaterialStockTransitionKind::Consumed => {
                    state
                        .gscale
                        .mark_raw_material_stock_consumed(
                            &transition.barcodes,
                            &transition.order_id,
                        )
                        .await
                }
                RawMaterialStockTransitionKind::Complete => {
                    let warehouses = settle_completion_raw_materials_fallback(
                        state,
                        &transition.order_id,
                        &transition.barcodes,
                    )
                    .await?;
                    warehouse_stock_update_warehouses.extend(warehouses);
                    continue;
                }
            }
            .map_err(raw_material_stock_status_error)?;
            warehouse_stock_update_warehouses.extend(
                updates
                    .into_iter()
                    .map(|stock| stock.warehouse)
                    .filter(|warehouse| !warehouse.trim().is_empty()),
            );
        }
    }
    for warehouse in warehouse_stock_update_warehouses {
        state
            .warehouse_events
            .notify_updated(&warehouse, "raw_material_stock");
    }
    if !scanned_barcodes_for_plan.is_empty() {
        match state
            .production_orders
            .apply_scanned_roll_plan(
                &order_id,
                &input_apparatus,
                &scanned_barcodes_for_plan,
                apparatus.is_pechat(),
                &queue_action_actor(principal),
            )
            .await
        {
            Ok(true) => state.production_maps.notify_live(),
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(
                    ?error,
                    order_id = %order_id,
                    apparatus = %input_apparatus,
                    "scanned roll plan auto-selection failed"
                );
            }
        }
    }
    let mut prints = dispatch_progress_label_prints(
        state.gscale.clone(),
        print_requests,
        &print.print_transport,
        &input_apparatus,
        &order_id,
        action,
    );
    if !prints.is_empty() && print.print_transport.trim().eq_ignore_ascii_case("offline") {
        if let Ok(Some(map)) = state.production_maps.raw_map(&order_id).await {
            if let Some(code) = production_map_print_order_code(&map) {
                for print in &mut prints {
                    if print.get("ok").and_then(serde_json::Value::as_bool) == Some(true) {
                        print["order_code"] = serde_json::json!(code);
                    }
                }
            }
        }
    }
    let print = prints.first().cloned().unwrap_or(serde_json::Value::Null);
    let order_control = result.order_control;
    let work_activity = result.session.as_ref().and_then(|session| {
        let state = result.states.get(&order_id)
            .and_then(|value| queue_state::ApparatusQueueOrderState::parse(value))?;
        crate::core::production_map::ApparatusQueueWorkActivity::from_session(
            Some(session), state, &session.stage_node_id,
        )
    });
    let mut response = serde_json::json!({
        "ok": true,
        "rev": state.production_maps.snapshot_revision(),
        "epoch": state.production_maps.snapshot_epoch(),
        "states": result.states,
        "order_status": result.order_status,
        "session": result.session,
        "work_activity": work_activity,
        "progress_event": result.progress_event,
        "progress_batch": result.progress_batch,
        "progress_batches": result.progress_batches,
        "print": print,
        "prints": prints,
    });
    if let Some(warning) = result.rezka_weight_warning {
        response["rezka_weight_warning"] = warning;
    }
    if let Some(receipt) = resume_receipt {
        response["resume_result"] = serde_json::json!("applied");
        response["resume_receipt"] = receipt;
    }
    if let Some(mut receipt) = receipt {
        receipt.as_object_mut().unwrap().remove("fingerprint");
        response["roll_result"] = serde_json::json!("created");
        response["roll_receipt"] = receipt;
    }
    if recording_rezka_frame {
        response["rezka_frame_result"] = serde_json::json!(
            if result.progress_event.is_some() { "created" } else { "already_saved" }
        );
    }
    if let Some(order_control) = order_control {
        response["order_control"] = serde_json::json!(order_control);
    }
    if include_control {
        response["control_state"] = serde_json::json!(queue_action_response_control(
            state, principal, headers, &input_apparatus, &order_id,
        ).await);
    }
    Ok(json_response(response))
}
