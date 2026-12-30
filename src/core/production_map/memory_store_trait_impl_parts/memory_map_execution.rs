memory_map_scheduling! {
    async fn apparatus_queue_states(
        &self,
    ) -> Result<BTreeMap<String, BTreeMap<String, String>>, ProductionMapError> {
        MemoryProductionMapStore::apparatus_queue_states(self).await
    }

    async fn put_apparatus_queue_states(
        &self,
        apparatus: &str,
        states: BTreeMap<String, String>,
    ) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::put_apparatus_queue_states(self, apparatus, states).await
    }

    async fn append_apparatus_queue_action_event(
        &self,
        event: ApparatusQueueActionEvent,
    ) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::append_apparatus_queue_action_event(self, event).await
    }

    async fn completed_queue_orders_for_actor(
        &self,
        actor_ref: &str,
        limit: usize,
    ) -> Result<Vec<CompletedQueueOrder>, ProductionMapError> {
        MemoryProductionMapStore::completed_queue_orders_for_actor(self, actor_ref, limit).await
    }

    async fn completed_queue_orders_for_apparatuses(
        &self,
        apparatuses: &[String],
        limit: usize,
    ) -> Result<Vec<CompletedQueueOrder>, ProductionMapError> {
        MemoryProductionMapStore::completed_queue_orders_for_apparatuses(self, apparatuses, limit).await
    }

    async fn completion_requests(
        &self,
        limit: usize,
    ) -> Result<Vec<CompletionRequestNotification>, ProductionMapError> {
        MemoryProductionMapStore::completion_requests(self, limit).await
    }

    async fn completion_request_by_event_id(
        &self,
        event_id: &str,
    ) -> Result<Option<CompletionRequestNotification>, ProductionMapError> {
        MemoryProductionMapStore::completion_request_by_event_id(self, event_id).await
    }

    async fn completion_request_decisions_for_actor(
        &self,
        actor_ref: &str,
        limit: usize,
    ) -> Result<Vec<CompletionRequestDecisionNotification>, ProductionMapError> {
        MemoryProductionMapStore::completion_request_decisions_for_actor(self, actor_ref, limit)
            .await
    }

    async fn resolve_completion_request_decision(
        &self,
        request_event_id: &str,
        decision: CompletionRequestDecision,
        actor: &QueueActionActor,
        notification: &CompletionRequestDecisionNotification,
        state_resolution: Option<CompletionRequestStateResolution>,
    ) -> Result<QueueActionProgressWriteResult, ProductionMapError> {
        MemoryProductionMapStore::resolve_completion_request_decision(
            self,
            request_event_id,
            decision,
            actor,
            notification,
            state_resolution,
        )
        .await
    }

    async fn queue_action_logs_for_orders(
        &self,
        order_ids: &[String],
    ) -> Result<BTreeMap<String, Vec<ProductionOrderLogEntry>>, ProductionMapError> {
        MemoryProductionMapStore::queue_action_logs_for_orders(self, order_ids).await
    }

    async fn queue_action_logs_for_worker(
        &self,
        worker_refs: &[String],
        worker_display_name: &str,
        limit: usize,
    ) -> Result<Vec<ProductionOrderLogEntry>, ProductionMapError> {
        MemoryProductionMapStore::queue_action_logs_for_worker(
            self,
            worker_refs,
            worker_display_name,
            limit,
        )
        .await
    }

    async fn active_order_run_session(
        &self,
        apparatus: &str,
        order_id: &str,
    ) -> Result<Option<OrderRunSession>, ProductionMapError> {
        MemoryProductionMapStore::active_order_run_session(self, apparatus, order_id).await
    }

    async fn active_order_run_sessions_for_orders(
        &self,
        order_ids: &[String],
    ) -> Result<BTreeMap<String, Vec<OrderRunSession>>, ProductionMapError> {
        MemoryProductionMapStore::active_order_run_sessions_for_orders(self, order_ids).await
    }

    async fn active_order_run_session_for_qolip(
        &self,
        qolip_code: &str,
    ) -> Result<Option<OrderRunSession>, ProductionMapError> {
        MemoryProductionMapStore::active_order_run_session_for_qolip(self, qolip_code).await
    }

    async fn active_order_run_sessions_for_worker(
        &self,
        worker_refs: &[String],
        running_on_apparatus: Option<&[String]>,
        limit: usize,
    ) -> Result<Vec<OrderRunSession>, ProductionMapError> {
        MemoryProductionMapStore::active_order_run_sessions_for_worker(
            self,
            worker_refs,
            running_on_apparatus,
            limit,
        )
        .await
    }

    async fn wip_merge_worker(&self, session_id: &str, batch_id: &str)
        -> Result<Option<String>, ProductionMapError> {
        Ok(self.order_progress_events.read().await.iter().rev()
            .find(|event| event.session_id == session_id
                && event.payload_json["event"] == "merge"
                && event.payload_json["from_input_batch_id"] == batch_id)
            .map(|event| event.worker_display_name.clone()))
    }

    async fn order_run_session(
        &self,
        session_id: &str,
    ) -> Result<Option<OrderRunSession>, ProductionMapError> {
        MemoryProductionMapStore::order_run_session(self, session_id).await
    }

    async fn order_run_sessions_for_order(
        &self,
        order_id: &str,
    ) -> Result<Vec<OrderRunSession>, ProductionMapError> {
        MemoryProductionMapStore::order_run_sessions_for_order(self, order_id).await
    }

    async fn bosma_astatka_reports_for_order(
        &self,
        order_id: &str,
    ) -> Result<Vec<BosmaAstatkaReport>, ProductionMapError> {
        Ok(self.bosma_astatka_reports.read().await.iter()
            .filter(|report| report.order_id == order_id.trim()).cloned().collect())
    }

    async fn put_bosma_astatka_report(&self, report: BosmaAstatkaReport) -> Result<(), ProductionMapError> {
        self.bosma_astatka_reports.write().await.push(report);
        Ok(())
    }

    async fn laminatsiya_astatka_reports_for_order(
        &self,
        order_id: &str,
    ) -> Result<Vec<LaminatsiyaAstatkaReport>, ProductionMapError> {
        MemoryProductionMapStore::laminatsiya_astatka_reports_for_order(self, order_id).await
    }

    async fn put_laminatsiya_astatka_report(
        &self,
        report: LaminatsiyaAstatkaReport,
    ) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::put_laminatsiya_astatka_report(self, report).await
    }

    async fn rezka_astatka_reports_for_order(
        &self,
        order_id: &str,
    ) -> Result<Vec<RezkaAstatkaReport>, ProductionMapError> {
        MemoryProductionMapStore::rezka_astatka_reports_for_order(self, order_id).await
    }

    async fn put_rezka_astatka_report(
        &self,
        report: RezkaAstatkaReport,
    ) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::put_rezka_astatka_report(self, report).await
    }

    async fn visit_audit_sessions(
        &self,
        visit: &mut (dyn FnMut(OrderRunSession) + Send),
    ) -> Result<(), ProductionMapError> {
        for row in self.order_run_sessions.read().await.values() {
            visit(row.clone());
        }
        Ok(())
    }

    async fn order_run_sessions_for_audit(
        &self,
    ) -> Result<Vec<OrderRunSession>, ProductionMapError> {
        MemoryProductionMapStore::order_run_sessions_for_audit(self).await
    }

    async fn progress_batch(
        &self,
        batch_id: &str,
    ) -> Result<Option<OrderProgressBatch>, ProductionMapError> {
        MemoryProductionMapStore::progress_batch(self, batch_id).await
    }

    async fn progress_batch_by_qr(
        &self,
        qr_payload: &str,
    ) -> Result<Option<OrderProgressBatch>, ProductionMapError> {
        MemoryProductionMapStore::progress_batch_by_qr(self, qr_payload).await
    }

    async fn progress_batches_for_worker(
        &self,
        worker_refs: &[String],
        worker_display_name: &str,
        limit: usize,
    ) -> Result<Vec<OrderProgressBatch>, ProductionMapError> {
        MemoryProductionMapStore::progress_batches_for_worker(
            self,
            worker_refs,
            worker_display_name,
            limit,
        )
        .await
    }

    async fn progress_batches_for_order(
        &self,
        order_id: &str,
    ) -> Result<Vec<OrderProgressBatch>, ProductionMapError> {
        MemoryProductionMapStore::progress_batches_for_order(self, order_id).await
    }

    async fn progress_batch_corrections_for_order(
        &self,
        order_id: &str,
    ) -> Result<Vec<ProgressBatchCorrectionRecord>, ProductionMapError> {
        MemoryProductionMapStore::progress_batch_corrections_for_order(self, order_id).await
    }

    async fn correct_progress_batch(
        &self,
        current: OrderProgressBatch,
        input: ProgressBatchCorrectionInput,
        actor: QueueActionActor,
    ) -> Result<OrderProgressBatch, ProductionMapError> {
        MemoryProductionMapStore::correct_progress_batch(self, current, input, actor).await
    }

    async fn visit_audit_batches(
        &self,
        visit: &mut (dyn FnMut(OrderProgressBatch) + Send),
    ) -> Result<(), ProductionMapError> {
        for row in self.order_progress_batches.read().await.values() {
            visit(row.clone());
        }
        Ok(())
    }

    async fn progress_batches_for_audit(
        &self,
    ) -> Result<Vec<OrderProgressBatch>, ProductionMapError> {
        MemoryProductionMapStore::progress_batches_for_audit(self).await
    }

    async fn apparatus_transfers_for_audit(
        &self,
    ) -> Result<Vec<ProductionMapApparatusTransferRecord>, ProductionMapError> {
        MemoryProductionMapStore::apparatus_transfers_for_audit(self).await
    }

    async fn wip_progress_batches(
        &self,
        query: WipProgressBatchQuery,
    ) -> Result<Vec<OrderProgressBatch>, ProductionMapError> {
        MemoryProductionMapStore::wip_progress_batches(self, query).await
    }

    async fn opening_wip_by_idempotency_key(
        &self,
        idempotency_key: &str,
    ) -> Result<Option<OpeningWipRecord>, ProductionMapError> {
        MemoryProductionMapStore::opening_wip_by_idempotency_key(self, idempotency_key).await
    }

    async fn opening_wip_records(
        &self,
        query: OpeningWipQuery,
    ) -> Result<Vec<OpeningWipRecord>, ProductionMapError> {
        MemoryProductionMapStore::opening_wip_records(self, query).await
    }

    async fn opening_wip_batch(
        &self,
        batch_id: &str,
        qr_payload: &str,
    ) -> Result<Option<OpeningWipBatchRecord>, ProductionMapError> {
        MemoryProductionMapStore::opening_wip_batch(self, batch_id, qr_payload).await
    }

    async fn create_opening_wip(
        &self,
        write: OpeningWipCreateWrite,
    ) -> Result<OpeningWipRecord, ProductionMapError> {
        MemoryProductionMapStore::create_opening_wip(self, write).await
    }

    async fn opening_wip_audit(&self, before: Option<i64>) -> Result<Vec<OpeningWipAudit>, ProductionMapError> {
        Ok(self.opening_wip_audit.read().await.iter().rev()
            .filter(|row| before.is_none_or(|cursor| row.sequence < cursor))
            .take(100).cloned().collect())
    }

    async fn delete_opening_wip_batch(
        &self,
        write: OpeningWipDeleteWrite,
    ) -> Result<OpeningWipBatchRecord, ProductionMapError> {
        MemoryProductionMapStore::delete_opening_wip_batch(self, write).await
    }

    async fn commit_wip_move(&self, mut w: MoveWipWrite) -> Result<(), ProductionMapError> {
        use ProductionMapError::WipMoveDenied as Denied;
        let _guard = self.queue_progress_lock.lock().await;
        let order = &w.session.order_id;
        if self.maps.read().await.get(order).is_none_or(|m|
            super::wip_route::production_map_fingerprint(m) != w.map_fingerprint) {
            return Err(Denied);
        }
        let mut sessions = self.order_run_sessions.write().await;
        let mut batches = self.order_progress_batches.write().await;
        let mut opening = self.opening_wip_records.write().await;
        if sessions.get(&w.session.session_id) != Some(&w.before)
            || batches.get(&w.output.batch_id) != Some(&w.original)
            || w.inputs.iter().any(|b| batches.get(&b.batch_id).is_none_or(|prev|
                prev.revision != b.revision || (b.wip_status == OrderProgressBatchWipStatus::InUse
                    && prev.wip_status != OrderProgressBatchWipStatus::Waiting)))
            || w.opening.iter().any(|(old,_)| !opening.values().any(|r| r.batches.contains(old))) {
            return Err(Denied);
        }
        rezka_weight::Balance::for_move(&w)?
            .check_memory(order, &batches, &opening)?;
        for (old,next) in w.opening {
            *opening.values_mut().flat_map(|r| &mut r.batches).find(|b| **b == old).ok_or(Denied)? = next;
        }
        w.inputs.push(w.output);
        for mut batch in w.inputs {
            batch.revision += 1;
            batches.insert(batch.batch_id.clone(), batch);
        }
        sessions.insert(w.session.session_id.clone(),w.session);
        Ok(())
    }

    async fn put_order_run_session(
        &self,
        session: OrderRunSession,
    ) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::put_order_run_session(self, session).await
    }

    async fn resume_queue_heads(&self, pairs: &[(String, String)])
        -> Result<Vec<(String, String, Option<String>)>, ProductionMapError> {
        let events = self.queue_events.read().await;
        Ok(pairs.iter().map(|(station, order)| {
            let (latest, _) = crate::core::production_map::resume_guard::memory_lookup(
                &events, station, order, None,
            );
            (station.clone(), order.clone(), latest)
        }).collect())
    }
    async fn resume_guard_state(&self, station: &str, order: &str, operation: Option<&str>)
        -> Result<(Option<String>, Option<serde_json::Value>), ProductionMapError> {
        Ok(crate::core::production_map::resume_guard::memory_lookup(
            &self.queue_events.read().await, station, order, operation,
        ))
    }
    async fn roll_output_receipt(&self, station: &str, order: &str, operation: &str)
        -> Result<Option<serde_json::Value>, ProductionMapError> {
        Ok(self.order_progress_events.read().await.iter().rev()
            .find(|event| event.apparatus == station && event.order_id == order
                && event.payload_json["roll_receipt"]["operation_id"] == operation)
            .map(|event| event.payload_json["roll_receipt"].clone()))
    }
    async fn put_order_progress_event(
        &self,
        event: OrderProgressEvent,
    ) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::put_order_progress_event(self, event).await
    }

    async fn put_order_progress_batch(
        &self,
        batch: OrderProgressBatch,
    ) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::put_order_progress_batch(self, batch).await
    }

    async fn apparatus_transfer_by_idempotency_key(
        &self,
        idempotency_key: &str,
    ) -> Result<Option<ProductionMapApparatusTransferRecord>, ProductionMapError> {
        MemoryProductionMapStore::apparatus_transfer_by_idempotency_key(self, idempotency_key).await
    }

    async fn commit_apparatus_transfer(
        &self,
        write: ProductionMapApparatusTransferWrite,
    ) -> Result<ProductionMapApparatusTransferRecord, ProductionMapError> {
        MemoryProductionMapStore::commit_apparatus_transfer(self, write).await
    }

    async fn put_apparatus_queue_states_with_event_and_progress(
        &self,
        write: &QueueActionProgressWrite,
    ) -> Result<QueueActionProgressWriteResult, ProductionMapError> {
        MemoryProductionMapStore::put_apparatus_queue_states_with_event_and_progress(self, write)
            .await
    }

    async fn warehouse_wip_snapshot(&self, qr: &str) -> Result<Option<WarehouseWipSnapshot>, ProductionMapError> {
        MemoryProductionMapStore::warehouse_wip_snapshot(self, qr).await
    }
    async fn receive_warehouse_wip(&self, write: WarehouseWipReceiveWrite) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::receive_warehouse_wip(self, write).await
    }
    async fn receive_finished_goods_batch(
        &self,
        batch: OrderProgressBatch,
        stock: FinishedGoodsStockEntry,
    ) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::receive_finished_goods_batch(self, batch, stock).await
    }

    async fn raw_material_assignments(
        &self,
    ) -> Result<Vec<RawMaterialAssignment>, ProductionMapError> {
        MemoryProductionMapStore::raw_material_assignments(self).await
    }

    async fn put_raw_material_assignment(
        &self,
        assignment: RawMaterialAssignment,
    ) -> Result<(), ProductionMapError> {
        MemoryProductionMapStore::put_raw_material_assignment(self, assignment).await
    }

    async fn delete_raw_material_assignment(
        &self,
        order_id: &str,
        barcode: &str,
    ) -> Result<Option<RawMaterialAssignment>, ProductionMapError> {
        MemoryProductionMapStore::delete_raw_material_assignment(self, order_id, barcode).await
    }
}
