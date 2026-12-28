impl ProductionMapService {
    async fn merge_input_record(
        &self,
        order_id: &str,
        order_map: &ProductionMapDefinition,
        apparatus: &str,
        stage_node_id: &str,
        progress: &QueueProgressInput,
    ) -> Result<MergeInputRecord, ProductionMapError> {
        if progress.qr_payload.trim().is_empty() {
            return Err(ProductionMapError::MergeInputRequired);
        }
        if let Some(record) = self
            .store
            .opening_wip_batch(
                progress.progress_batch_id.trim(),
                progress.qr_payload.trim(),
            )
            .await?
        {
            if record.intake.status != OpeningWipIntakeStatus::Confirmed
                || record.intake.order_id.trim() != order_id.trim()
                || record.batch.order_id.trim() != order_id.trim()
                || Self::opening_wip_target_stage(
                    order_map,
                    &record.intake,
                    apparatus,
                    stage_node_id,
                )
                .is_none()
                || (!progress.progress_batch_id.trim().is_empty()
                    && record.batch.batch_id.trim() != progress.progress_batch_id.trim())
            {
                return Err(ProductionMapError::MergeInputNotAccepted);
            }
            if record.batch.wip_status != OpeningWipBatchStatus::Waiting {
                return Err(ProductionMapError::MergeInputAlreadyUsed);
            }
            return Ok(MergeInputRecord::Opening(record));
        }

        let batch = self
            .progress_batch_for_qr(&progress.progress_batch_id, &progress.qr_payload)
            .await
            .map_err(|error| match error {
                ProductionMapError::ProgressBatchNotFound => {
                    ProductionMapError::MergeInputNotAccepted
                }
                other => other,
            })?;
        let stage = chain::work_stage_for_station(order_map, apparatus, stage_node_id)
            .ok_or(ProductionMapError::MergeInputNotAccepted)?;
        if batch.order_id.trim() != order_id.trim()
            || !batch.action.records_progress_output()
            || !super::wip_route::resolve_wip_input_route(order_map, &batch).is_ok_and(|route|
                route.consumer_apparatus_ids.iter().any(|id| id == apparatus)
                    && chain::stage_node_ids_match_for_map(order_map, &route.stage_node_id, &stage.node_id))
        {
            return Err(ProductionMapError::MergeInputNotAccepted);
        }
        if batch.wip_status != OrderProgressBatchWipStatus::Waiting {
            return Err(ProductionMapError::MergeInputAlreadyUsed);
        }
        Ok(MergeInputRecord::Progress(batch))
    }

    async fn active_merge_input_record(
        &self,
        order_id: &str,
        session: &OrderRunSession,
        input: &SessionProgressLinks,
    ) -> Result<MergeInputRecord, ProductionMapError> {
        if input.source_kind == OrderRunInputSourceKind::OpeningWip.as_str() {
            let record = self
                .store
                .opening_wip_batch(&input.batch_id, &input.qr_payload)
                .await?
                .ok_or(ProductionMapError::MergeInputNotAccepted)?;
            if record.intake.order_id.trim() != order_id.trim()
                || record.batch.order_id.trim() != order_id.trim()
                || record.batch.wip_status != OpeningWipBatchStatus::InUse
                || record.batch.used_by_session_id.trim() != session.session_id.trim()
                || !super::types::apparatus_ids_match(
                    &record.batch.used_by_apparatus,
                    &session.apparatus,
                )
            {
                return Err(ProductionMapError::MergeInputNotAccepted);
            }
            return Ok(MergeInputRecord::Opening(record));
        }

        let batch = self
            .store
            .progress_batch(&input.batch_id)
            .await?
            .ok_or(ProductionMapError::MergeInputNotAccepted)?;
        if batch.order_id.trim() != order_id.trim()
            || batch.wip_status != OrderProgressBatchWipStatus::InUse
            || (!batch.used_by_session_id.trim().is_empty()
                && batch.used_by_session_id.trim() != session.session_id.trim())
            || !super::types::apparatus_ids_match(
                if batch.used_by_apparatus.trim().is_empty() {
                    &batch.current_apparatus
                } else {
                    &batch.used_by_apparatus
                },
                &session.apparatus,
            )
        {
            return Err(ProductionMapError::MergeInputNotAccepted);
        }
        Ok(MergeInputRecord::Progress(batch))
    }

    // Full-route lacquer outputs created before the coating flag existed
    // still have their physical producer and parent QR. Consult that lineage
    // when coated and direct rolls can reach the same merge station.
    async fn lacquered_merge_input(
        &self, map: &ProductionMapDefinition, record: &MergeInputRecord,
    ) -> Result<bool, ProductionMapError> {
        let MergeInputRecord::Progress(first) = record else { return Ok(false); };
        let mut batch = first;
        let mut parent;
        let mut visited = std::collections::BTreeSet::new();
        loop {
            if batch.payload_json["flexo_lak_coated"] == true { return Ok(true); }
            if super::flexo_lak::selected_roll_stage(map).is_none() { return Ok(false); }
            if batch.apparatus == super::flexo_lak::APPARATUS_ID { return Ok(true); }
            if batch.parent_batch_id.is_empty() { return Ok(false); }
            if !visited.insert(batch.parent_batch_id.clone()) {
                return Err(ProductionMapError::MergeInputNotAccepted);
            }
            parent = self.store.progress_batch(&batch.parent_batch_id).await?
                .filter(|p| p.order_id == map.id).ok_or(ProductionMapError::MergeInputNotAccepted)?;
            batch = &parent;
        }
    }

    async fn build_merged_progress(
        &self,
        context: ProgressBuildContext<'_>,
        progress: QueueProgressInput,
        correction: Option<&OrderRunSession>,
    ) -> Result<QueueProgressRecords, ProductionMapError> {
        let ProgressBuildContext {
            apparatus,
            order_id,
            order_map,
            action,
            actor,
            canonical,
            now,
        } = context;
        let is_rezka = apparatus::is_rezka_apparatus(canonical);
        let is_laminatsiya = apparatus::uses_lamination_workflow(canonical);
        if action != queue_state::ApparatusQueueAction::Merge
            || (!is_rezka && !is_laminatsiya)
        {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        if let Some(split) = progress.waste_split {
            split.validate(canonical, progress.total_waste)?;
        }
        let splice_waste_kg = match progress.total_waste {
            Some(value) if value.is_finite() && value >= 0.0 => Some(value),
            Some(_) => return Err(ProductionMapError::ProgressInputInvalid),
            None => None,
        };
        if !progress.rezka_frames.is_empty()
            || progress.produced_qty.is_some()
            || progress.gross_qty.is_some()
            || progress.return_ink_kg.is_some()
            || progress.lamination_print_leftover_rolls.is_some()
            || progress.lamination_film_leftover_rolls.is_some()
            || progress.rezka_bosma_waste.is_some()
            || progress.rezka_lamination_waste.is_some()
            || progress.rezka_edge_waste.is_some()
            || progress.finished_goods_kg.is_some()
            || progress.bobina_kg.is_some()
            || progress.finished_goods_meter.is_some()
            || progress.diameter.is_some()
            || (!progress.uom.trim().is_empty() && !progress.uom.trim().eq_ignore_ascii_case("kg"))
        {
            return Err(ProductionMapError::ProgressInputInvalid);
        }
        let mut current_session = match correction {
            Some(session) => session.clone(),
            None => self.store.active_order_run_session(apparatus, order_id).await?
                .filter(|session| session.status == OrderRunStatus::Active)
                .ok_or(ProductionMapError::QueueActionNotAllowed)?,
        };
        ensure_wip_started_at(&mut current_session);
        let current_links = session_progress_links(&current_session);
        if current_links.batch_id.trim().is_empty() {
            return Err(ProductionMapError::MergeInputNotAccepted);
        }
        if (!progress.progress_batch_id.trim().is_empty()
            && progress.progress_batch_id.trim() == current_links.batch_id.trim())
            || (!progress.qr_payload.trim().is_empty()
                && progress
                    .qr_payload
                    .trim()
                    .eq_ignore_ascii_case(current_links.qr_payload.trim()))
        {
            return Err(ProductionMapError::MergeInputSame);
        }
        let current_input = self
            .active_merge_input_record(order_id, &current_session, &current_links)
            .await?;
        let next_input = self
            .merge_input_record(
                order_id,
                order_map,
                apparatus,
                &current_links.stage_node_id,
                &progress,
            )
            .await?;
        if current_input.batch_id().trim() == next_input.batch_id().trim() {
            return Err(ProductionMapError::MergeInputSame);
        }

        let next_route = match &next_input {
            MergeInputRecord::Progress(batch) => Some(super::wip_route::resolve_wip_input_route(order_map, batch)?),
            MergeInputRecord::Opening(_) => None,
        };
        let expected_next = if let MergeInputRecord::Progress(batch) = &next_input {
            let raw = self.store.progress_batch(&batch.batch_id).await?
                .ok_or(ProductionMapError::ProgressBatchNotFound)?;
            if super::wip_route::normalized_route_batch(&raw) != *batch {
                return Err(ProductionMapError::WipRouteChanged);
            }
            Some(raw)
        } else { None };
        let mut next_links = next_input.links(&current_links.stage_node_id);
        next_links.lacquered = self.lacquered_merge_input(order_map, &next_input).await?;
        if self.lacquered_merge_input(order_map, &current_input).await? != next_links.lacquered {
            return Err(ProductionMapError::MergeInputNotAccepted);
        }
        next_links.stage_node_id = current_links.stage_node_id.clone();
        let material_balance = current_input.material_balance_payload(splice_waste_kg);
        let mut payload = current_session.payload_json.clone();
        let mut input_lineage = order_run_input_links_from_payload(&payload)
            .map_err(|_| ProductionMapError::MergeInputNotAccepted)?;
        if input_lineage.is_empty() {
            let source_kind = OrderRunInputSourceKind::parse(&current_links.source_kind)
                .ok_or(ProductionMapError::MergeInputNotAccepted)?;
            input_lineage.push(OrderRunInputLink {
                input_batch_id: current_links.batch_id.clone(),
                input_qr_payload: current_links.qr_payload.clone(),
                source_apparatus: current_links.apparatus.clone(),
                source_kind,
                stage_node_id: current_links.stage_node_id.clone(),
                sequence_no: 1,
                status: OrderRunInputStatus::InUse,
                linked_at_unix: current_session.started_at_unix,
                processed_at_unix: None,
            });
            write_order_run_input_links(&mut payload, &input_lineage);
        }
        if input_lineage
            .iter()
            .any(|link| link.input_batch_id.trim() == next_links.batch_id.trim())
        {
            return Err(ProductionMapError::MergeInputAlreadyUsed);
        }
        let mut active_rolls = if is_rezka {
            rezka_active_partial_rolls_from_payload(&payload)
                .map_err(|_| ProductionMapError::MergeInputNotAccepted)?
        } else {
            Vec::new()
        };
        if !order_map.products.is_empty() &&
            (current_links.layout_lanes.is_empty() || current_links.layout_lanes != next_links.layout_lanes) {
            return Err(ProductionMapError::MergeInputNotAccepted);
        }
        let merged_contained_kadr_count = if is_rezka {
            if active_rolls.is_empty() {
                let output_kadr_counts = if order_map.products.is_empty() {
                    rezka_output_kadr_counts(order_map, apparatus, &current_links.stage_node_id, current_links.contained_kadr_count)?
                } else { super::layout::cut_counts(order_map, &current_links.stage_node_id, &current_links.layout_lanes)? };
                initialize_rezka_active_partial_rolls(
                    &mut payload,
                    &output_kadr_counts,
                    progress_batch_started_at(&current_session)?,
                )?;
                active_rolls = rezka_active_partial_rolls_from_payload(&payload)
                    .map_err(|_| ProductionMapError::MergeInputNotAccepted)?;
            }
            let active_output_kadr_counts = active_rolls
                .iter()
                .map(|roll| {
                    usize::try_from(roll.contained_kadr_count)
                        .map_err(|_| ProductionMapError::InvalidRezkaFrameGroups)
                })
                .collect::<Result<Vec<_>, _>>()?;
            let next_output_kadr_counts = if order_map.products.is_empty() {
                rezka_output_kadr_counts(order_map, apparatus, &current_links.stage_node_id, next_links.contained_kadr_count)?
            } else { super::layout::cut_counts(order_map, &current_links.stage_node_id, &next_links.layout_lanes)? };
            if active_output_kadr_counts != next_output_kadr_counts {
                return Err(ProductionMapError::MergeInputFrameCountMismatch {
                    active_kadr_count: active_output_kadr_counts.iter().sum(),
                    scanned_kadr_count: next_output_kadr_counts.iter().sum(),
                });
            }
            Some(next_output_kadr_counts.iter().sum::<usize>())
        } else {
            laminatsiya_merge_contained_kadr_count(
                current_links.contained_kadr_count,
                next_links.contained_kadr_count,
            )?
        };

        let current_link = input_lineage
            .iter_mut()
            .find(|link| {
                link.input_batch_id.trim() == current_links.batch_id.trim()
                    && link.status == OrderRunInputStatus::InUse
            })
            .ok_or(ProductionMapError::MergeInputNotAccepted)?;
        current_link.status = OrderRunInputStatus::Processed;
        current_link.processed_at_unix = Some(now);

        let next_source_kind = OrderRunInputSourceKind::parse(&next_links.source_kind)
            .ok_or(ProductionMapError::MergeInputNotAccepted)?;
        // A physical switch after a legacy overrun starts an independent group.
        // Keep the normal QR, route, ownership and layout checks above. A history
        // correction is not a scan and must not consume this one-time approval.
        let close_group = correction.is_none() && super::rezka_weight::closed_group(
            &payload, &current_session.session_id, &current_links.batch_id,
        ).is_some();
        if close_group {
            let mut history = serde_json::json!({
                "last_input": current_links.batch_id,
                "closure": payload["_closed_wip_group"],
                "switched_at_unix": now,
            });
            write_order_run_input_links(&mut history, &input_lineage);
            let object = payload.as_object_mut().ok_or(ProductionMapError::MergeInputNotAccepted)?;
            object.remove("_closed_wip_group");
            object.entry("wip_previous_inputs")
                .or_insert_with(|| serde_json::json!([]))
                .as_array_mut().ok_or(ProductionMapError::MergeInputNotAccepted)?
                .push(history);
            input_lineage.clear();
            payload["wip_started_at_unix"] = serde_json::json!(now);
            for roll in &mut active_rolls {
                roll.source_input_batch_ids.clear();
                roll.started_at_unix = now;
            }
        }
        let next_sequence = input_lineage
            .iter()
            .map(|link| link.sequence_no)
            .max()
            .unwrap_or_default()
            .checked_add(1)
            .ok_or(ProductionMapError::MergeInputNotAccepted)?;
        input_lineage.push(OrderRunInputLink {
            input_batch_id: next_links.batch_id.clone(),
            input_qr_payload: next_links.qr_payload.clone(),
            source_apparatus: next_links.apparatus.clone(),
            source_kind: next_source_kind,
            stage_node_id: current_links.stage_node_id.clone(),
            sequence_no: next_sequence,
            status: OrderRunInputStatus::InUse,
            linked_at_unix: now,
            processed_at_unix: None,
        });
        if is_rezka {
            for roll in &mut active_rolls {
                if !roll
                    .source_input_batch_ids
                    .iter()
                    .any(|batch_id| batch_id.trim() == next_links.batch_id.trim())
                {
                    roll.source_input_batch_ids
                        .push(next_links.batch_id.clone());
                }
                roll.updated_at_unix = now;
            }
            if !rezka_merge_state_is_consistent(&input_lineage, &active_rolls) {
                return Err(ProductionMapError::MergeInputNotAccepted);
            }
        }
        let source_input_batch_ids = input_lineage
            .iter()
            .map(|link| link.input_batch_id.clone())
            .collect::<Vec<_>>();
        write_order_run_input_links(&mut payload, &input_lineage);
        if is_rezka {
            write_rezka_active_partial_rolls(&mut payload, &active_rolls);
        }
        payload["last_action"] = serde_json::json!("merge");
        payload["input_progress_batch_id"] = serde_json::json!(next_links.batch_id);
        payload["input_progress_qr_payload"] = serde_json::json!(next_links.qr_payload);
        payload["input_progress_apparatus"] = serde_json::json!(next_links.apparatus);
        payload["input_wip_source_kind"] = serde_json::json!(next_links.source_kind);
        if let Some(contained_kadr_count) = merged_contained_kadr_count {
            payload["contained_kadr_count"] = serde_json::json!(contained_kadr_count);
        } else if let Some(object) = payload.as_object_mut() {
            object.remove("contained_kadr_count");
        }
        payload["merge_from_input_batch_id"] = serde_json::json!(current_links.batch_id);
        payload["merge_to_input_batch_id"] = serde_json::json!(next_links.batch_id);
        payload["merge_count"] = serde_json::json!(next_sequence - 1);

        let session = OrderRunSession {
            status: OrderRunStatus::Active,
            worker_role: actor.role.trim().to_string(),
            worker_ref: actor.ref_.trim().to_string(),
            worker_display_name: actor.display_name.trim().to_string(),
            updated_at_unix: now,
            payload_json: payload,
            ..current_session
        };
        let mut event = zero_quantity_event(
            ProgressRecordContext {
                session: &session,
                apparatus,
                order_id,
                action,
                actor,
            },
            next_links.batch_id.clone(),
            next_links.qr_payload.clone(),
            serde_json::json!({
                "event": "merge",
                "from_input_batch_id": current_links.batch_id,
                "to_input_batch_id": next_links.batch_id,
                "input_sequence_no": next_sequence,
                "source_input_batch_ids": source_input_batch_ids,
                "material_balance_basis": "measured_at_output",
                "material_balance": material_balance,
                "splice_waste_kg": splice_waste_kg,
                "diameter_combined": false,
            }),
        );
        if close_group {
            event.payload_json["previous_group_closed"] = serde_json::json!(true);
        }
        event.description = progress.description.trim().to_string();
        if let Some(expected) = &expected_next {
            event.payload_json["wip_input_map_fingerprint"] = serde_json::json!(
                super::wip_route::production_map_fingerprint(order_map));
            event.payload_json["wip_input_expected_batch"] = serde_json::to_value(expected)
                .map_err(|_| ProductionMapError::StoreFailed)?;
        }
        event.total_waste = splice_waste_kg;
        if let Some(split) = progress.waste_split {
            event.payload_json["waste_split"] = serde_json::json!(split);
        }

        let mut progress_batch_updates = Vec::new();
        let mut opening_wip_batch_updates = Vec::new();
        match current_input {
            MergeInputRecord::Progress(batch) => progress_batch_updates.push(wip_batch_processed(
                batch,
                apparatus,
                &session.session_id,
                now,
            )),
            MergeInputRecord::Opening(record) => opening_wip_batch_updates.push(
                opening_wip_batch_processed(record.batch, apparatus, &session.session_id, now),
            ),
        }
        match next_input {
            MergeInputRecord::Progress(mut batch) => {
                if let Some(mut route) = next_route {
                    route.stage_node_id = session.stage_node_id.clone();
                    batch.payload_json["wip_route_binding"] = serde_json::to_value(route)
                        .map_err(|_| ProductionMapError::StoreFailed)?;
                }
                progress_batch_updates.push(wip_batch_in_use(batch, apparatus, &session.session_id, now));
            },
            MergeInputRecord::Opening(record) => opening_wip_batch_updates.push(
                opening_wip_batch_in_use(record.batch, apparatus, &session.session_id, now),
            ),
        }

        Ok(QueueProgressRecords {
            session: Some(session),
            progress_event: Some(event),
            progress_batch: None,
            progress_batches: Vec::new(),
            progress_batch_updates,
            opening_wip_batch_updates,
        })
    }
}
