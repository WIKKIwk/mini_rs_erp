/// Prepared by the production service. The store compares the original
/// session and roll under the same locks as an ordinary production write.
pub struct MoveWipWrite {
    pub(crate) before: OrderRunSession,
    pub(crate) session: OrderRunSession,
    pub(crate) original: OrderProgressBatch,
    pub(crate) output: OrderProgressBatch,
    pub(crate) inputs: Vec<OrderProgressBatch>,
    pub(crate) opening: Vec<(OpeningWipBatch, OpeningWipBatch)>,
    pub(crate) map_fingerprint: String,
}

impl ProductionMapService {
    pub async fn move_wip_output(
        &self,
        id: &str,
        from: &str,
        qr: &str,
        assigned: &[String],
        actor: QueueActionActor,
    ) -> Result<(), ProductionMapError> {
        use ProductionMapError::WipMoveDenied as Denied;
        use serde_json::json;
        if !matches!(actor.role.as_str(), "aparatchi" | "rezka_master")
            || actor.ref_.trim().is_empty()
            || from.is_empty()
            || qr.trim().is_empty()
        {
            return Err(Denied);
        }
        let original = self.store.progress_batch(id).await?.ok_or(Denied)?;
        let (apparatus, order) = (&original.apparatus, &original.order_id);
        if !assigned.contains(apparatus)
            || order.starts_with("training-")
            || original.worker_ref != actor.ref_
            || original.worker_role != actor.role
            || original.wip_status != OrderProgressBatchWipStatus::Waiting
            || !original.action.records_progress_output()
            || original.is_layer_remainder()
            || !original.used_by_session_id.is_empty()
            || !original.processed_by_session_id.is_empty()
            || !original.used_by_apparatus.is_empty()
            || !original.processed_by_apparatus.is_empty()
            || ["received_warehouse", "finished_goods_stock_id"]
                .iter()
                .any(|k| {
                    original.payload_json[*k]
                        .as_str()
                        .is_some_and(|s| !s.is_empty())
                })
        {
            return Err(Denied);
        }
        let _guard = self.apparatus_action_guard(apparatus).await;
        let canonical = self.resolve_canonical_apparatus_text(apparatus).await?;
        let cut = apparatus::is_rezka_apparatus(&canonical);
        let lam = apparatus::is_lamination_apparatus(&canonical);
        if (!cut && !lam)
            || self.order_control_state(order).await?.state != OrderControlState::Active
        {
            return Err(Denied);
        }
        let before = self
            .store
            .active_order_run_session(apparatus, order)
            .await?
            .filter(|s| {
                s.session_id == original.session_id
                    && s.worker_ref == actor.ref_
                    && s.worker_role == actor.role
                    && matches!(
                        s.status,
                        OrderRunStatus::Active
                            | OrderRunStatus::RollDetached
                            | OrderRunStatus::Paused
                    )
                    && !super::temporary_pause::is_temporarily_paused(s)
                    && s.payload_json
                        .get("worker_handoff")
                        .and_then(|v| v.as_bool())
                        != Some(true)
                    && original.payload_json["stage_node_id"] == s.stage_node_id
            })
            .ok_or(Denied)?;
        let active = session_progress_links(&before);
        let same = active.qr_payload.eq_ignore_ascii_case(qr.trim());
        if original.parent_batch_id != from {
            // A lost response is safe to retry, but never switch a stale card again.
            let audit = &original.payload_json["wip_source_move"];
            return if same && original.parent_batch_id == active.batch_id && audit["from"] == from {
                Ok(())
            } else {
                Err(Denied)
            };
        }
        let sources =
            progress_batch_input_links_from_payload(&original.payload_json).map_err(|_| Denied)?;
        // A physical splice has no measured split. Never silently discard one source.
        if sources.len() != 1
            || sources[0].input_batch_id != from
            || original.payload_json.get("wip_source_move").is_some()
        {
            return Err(Denied);
        }
        let map = self.raw_map(order).await?.ok_or(Denied)?;
        let now = unix_seconds();
        let mut session = before.clone();
        let mut inputs = Vec::new();
        let mut opening = Vec::new();
        if same {
            // More frames from the same mistake can follow the first transfer.
            if before.payload_json["wip_previous_inputs"]
                .as_array()
                .and_then(|v| v.last())
                .is_none_or(|g| g["last_input"] != from)
                || order_run_input_links_from_payload(&before.payload_json)
                    .map_err(|_| Denied)?
                    .len()
                    != 1
            {
                return Err(Denied);
            }
            self.active_merge_input_record(order, &before, &active)
                .await?;
        } else {
            if active.batch_id != from {
                return Err(Denied);
            }
            // Reuse route, QR, layout, kadr, lacquer and input ownership validation.
            // Only consume the prepared input transition, never persist a Merge event.
            let records = self
                .build_merged_progress(
                    ProgressBuildContext {
                        apparatus,
                        order_id: order,
                        order_map: &map,
                        action: queue_state::ApparatusQueueAction::Merge,
                        actor: &actor,
                        canonical: &canonical,
                        now,
                    },
                    QueueProgressInput {
                        qr_payload: qr.trim().into(),
                        ..Default::default()
                    },
                    Some(&before),
                )
                .await?;
            inputs = records.progress_batch_updates;
            for next in records.opening_wip_batch_updates {
                let old = self
                    .store
                    .opening_wip_batch(&next.batch_id, &next.qr_payload)
                    .await?
                    .ok_or(Denied)?
                    .batch;
                if (next.wip_status == OpeningWipBatchStatus::InUse
                    && old.wip_status != OpeningWipBatchStatus::Waiting)
                    || (next.batch_id == from && old.used_by_session_id != before.session_id)
                {
                    return Err(Denied);
                }
                opening.push((old, next));
            }
            let prepared = records.session.ok_or(Denied)?.payload_json;
            let mut group = order_run_input_links_from_payload(&prepared).map_err(|_| Denied)?;
            let mut next = group.pop().ok_or(Denied)?;
            next.sequence_no = 1;
            let payload = &mut session.payload_json;
            let mut previous = json!({"last_input":from});
            write_order_run_input_links(&mut previous, &group);
            payload
                .as_object_mut()
                .ok_or(Denied)?
                .entry("wip_previous_inputs")
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .ok_or(Denied)?
                .push(previous);
            write_order_run_input_links(payload, std::slice::from_ref(&next));
            for key in [
                "input_progress_batch_id",
                "input_progress_qr_payload",
                "input_progress_apparatus",
                "input_wip_source_kind",
                "contained_kadr_count",
                "merge_count",
                "merge_from_input_batch_id",
                "merge_to_input_batch_id",
            ] {
                if !key.starts_with("merge_") && prepared.get(key).is_some() {
                    payload[key] = prepared[key].clone();
                } else {
                    payload.as_object_mut().ok_or(Denied)?.remove(key);
                }
            }
            if cut {
                let mut rolls =
                    rezka_active_partial_rolls_from_payload(&prepared).map_err(|_| Denied)?;
                for roll in &mut rolls {
                    roll.source_input_batch_ids = vec![next.input_batch_id.clone()];
                }
                write_rezka_active_partial_rolls(payload, &rolls);
            }
        }
        // The recorded kadr IDs are immutable. Keeping them in the open report
        // lets the worker submit only the remaining slots without printing twice.
        let target = session_progress_links(&session);
        let mut output = original.clone();
        output.parent_batch_id = target.batch_id.clone();
        write_progress_batch_input_links(
            &mut output.payload_json,
            &[ProgressBatchInputLink {
                input_batch_id: target.batch_id.clone(),
                input_qr_payload: target.qr_payload,
                source_apparatus: target.apparatus,
                source_kind: OrderRunInputSourceKind::parse(&target.source_kind).ok_or(Denied)?,
                sequence_no: 1,
            }],
        );
        if lam {
            output.payload_json["lamination_output"] = json!(true);
        }
        output.payload_json["wip_source_move"] = json!({"from":from,"to":target.batch_id,
            "worker_ref":actor.ref_, "at_unix":now, "previous_links":sources});
        session.updated_at_unix = now;
        let payload = &mut session.payload_json;
        payload
            .as_object_mut()
            .ok_or(Denied)?
            .remove(super::re_pause::CHECKPOINT_KEY);
        payload["roll_generation"] = json!(format!("move:{id}"));
        if cut {
            payload["rezka_output_revision"] = json!(
                payload["rezka_output_revision"]
                    .as_u64()
                    .unwrap_or_default()
                    .checked_add(1)
                    .ok_or(Denied)?
            );
        }
        self.store
            .commit_wip_move(MoveWipWrite {
                before,
                session,
                original,
                output,
                inputs,
                opening,
                map_fingerprint: super::wip_route::production_map_fingerprint(&map),
            })
            .await?;
        self.notify_live();
        Ok(())
    }
}
