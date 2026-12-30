macro_rules! production_map_queue_methods {
    ($($following:tt)*) => {
        production_map_catalog_methods! {
            /// Start/Resume require all competitors at the selected station and global freezes.
            /// Other stores can use the existing full reads.
            async fn queue_claim_inputs(
                &self,
                _apparatus: &str,
            ) -> StoreResult<Option<QueueClaimInputs>> {
                Ok(None)
            }
            async fn execution_calendar(
                &self,
                _apparatus: &str,
            ) -> StoreResult<(Vec<ApparatusDowntime>, Vec<ApparatusScheduleReservation>)> {
                tokio::try_join!(self.apparatus_downtimes(), self.apparatus_schedule_reservations())
            }
            async fn snapshot_queues(&self) -> StoreResult<SnapshotQueues> {
                tokio::try_join!(self.apparatus_sequences_with_revisions(), self.apparatus_queue_states())
            }
            async fn apparatus_queue_states(&self) -> StoreResult<ApparatusQueueStateMap>;
            async fn put_apparatus_queue_states(
                &self,
                apparatus: &str,
                states: QueueStateMap,
            ) -> StoreResult<()>;
            async fn put_apparatus_queue_states_with_event(
                &self,
                apparatus: &str,
                states: QueueStateMap,
                event: ApparatusQueueActionEvent,
            ) -> StoreResult<()> {
                self.put_apparatus_queue_states(apparatus, states).await?;
                self.append_apparatus_queue_action_event(event).await
            }
            async fn append_apparatus_queue_action_event(
                &self,
                _event: ApparatusQueueActionEvent,
            ) -> StoreResult<()> {
                Ok(())
            }
            async fn completed_queue_orders_for_actor(
                &self,
                _actor_ref: &str,
                _limit: usize,
            ) -> StoreResult<Vec<CompletedQueueOrder>> {
                Ok(Vec::new())
            }
            async fn completed_queue_orders_for_apparatuses(
                &self,
                _apparatuses: &[String],
                _limit: usize,
            ) -> StoreResult<Vec<CompletedQueueOrder>> {
                Ok(Vec::new())
            }
            async fn completion_requests(
                &self,
                _limit: usize,
            ) -> StoreResult<Vec<CompletionRequestNotification>> {
                Ok(Vec::new())
            }
            async fn completion_request_by_event_id(
                &self,
                _event_id: &str,
            ) -> StoreResult<Option<CompletionRequestNotification>> {
                Ok(None)
            }
            async fn completion_request_decisions_for_actor(
                &self,
                _actor_ref: &str,
                _limit: usize,
            ) -> StoreResult<Vec<CompletionRequestDecisionNotification>> {
                Ok(Vec::new())
            }
            async fn resolve_completion_request_decision(
                &self,
                _request_event_id: &str,
                _decision: CompletionRequestDecision,
                _actor: &QueueActionActor,
                _notification: &CompletionRequestDecisionNotification,
                _state_resolution: Option<CompletionRequestStateResolution>,
            ) -> StoreResult<QueueActionProgressWriteResult> {
                Ok(QueueActionProgressWriteResult::default())
            }
            async fn queue_action_logs_for_orders(
                &self,
                _order_ids: &[String],
            ) -> StoreResult<OrderLogMap> {
                Ok(BTreeMap::new())
            }
            /// Minimal facts for stage-state and frozen-order snapshot projections.
            /// Audit and lifecycle callers must keep using the complete history read.
            async fn queue_snapshot_logs_for_orders(
                &self,
                order_ids: &[String],
            ) -> StoreResult<OrderLogMap> {
                Ok(queue_snapshot_logs_from_history(
                    self.queue_action_logs_for_orders(order_ids).await?,
                ))
            }
            async fn queue_action_logs_for_worker(
                &self,
                _worker_refs: &[String],
                _worker_display_name: &str,
                _limit: usize,
            ) -> StoreResult<Vec<ProductionOrderLogEntry>> {
                Ok(Vec::new())
            }

            // Run session, progress event, WIP, and finished-goods persistence.
            /// The first hold lookup needs the occurrence, not the session payload.
            /// Keep the subsequent live session read for ownership and revision checks.
            async fn active_queue_stage(
                &self,
                apparatus: &str,
                order_id: &str,
            ) -> StoreResult<Option<String>> {
                Ok(self.active_order_run_session(apparatus, order_id).await?
                    .map(|session| session.stage_node_id))
            }

            async fn active_order_run_session(
                &self,
                _apparatus: &str,
                _order_id: &str,
            ) -> StoreResult<Option<OrderRunSession>> {
                Ok(None)
            }
            async fn active_order_run_session_for_qolip(
                &self,
                _qolip_code: &str,
            ) -> StoreResult<Option<OrderRunSession>> {
                Ok(None)
            }
            async fn active_order_run_sessions_for_worker(
                &self,
                _worker_refs: &[String],
                _running_on_apparatus: Option<&[String]>,
                _limit: usize,
            ) -> StoreResult<Vec<OrderRunSession>> {
                Ok(Vec::new())
            }
            async fn active_order_run_sessions_for_orders(
                &self,
                order_ids: &[String],
            ) -> StoreResult<BTreeMap<String, Vec<OrderRunSession>>> {
                let mut sessions = self.order_run_sessions_for_orders(order_ids).await?;
                for order_sessions in sessions.values_mut() {
                    order_sessions.retain(|session| session.status.is_open());
                }
                Ok(sessions)
            }
            async fn wip_merge_worker(&self, _session_id: &str, _batch_id: &str) -> StoreResult<Option<String>> {
                Ok(None)
            }
            async fn order_run_session(&self, _session_id: &str) -> StoreResult<Option<OrderRunSession>> {
                Ok(None)
            }
            async fn order_run_sessions_for_order(
                &self,
                _order_id: &str,
            ) -> StoreResult<Vec<OrderRunSession>> {
                Ok(Vec::new())
            }
            async fn order_run_sessions_for_orders(
                &self,
                order_ids: &[String],
            ) -> StoreResult<BTreeMap<String, Vec<OrderRunSession>>> {
                let mut sessions = BTreeMap::new();
                for order_id in order_ids {
                    let order_id = order_id.trim();
                    if order_id.is_empty() {
                        continue;
                    }
                    sessions.insert(
                        order_id.to_string(),
                        self.order_run_sessions_for_order(order_id).await?,
                    );
                }
                Ok(sessions)
            }
            /// Consume validated rows in source order. Discard partial results on error.
            async fn visit_audit_sessions(
                &self,
                visit: &mut (dyn FnMut(OrderRunSession) + Send),
            ) -> StoreResult<()> {
                self.order_run_sessions_for_audit().await?.into_iter().for_each(visit);
                Ok(())
            }

            async fn order_run_sessions_for_audit(&self) -> StoreResult<Vec<OrderRunSession>> {
                Ok(Vec::new())
            }
            async fn active_order_run_sessions_for_apparatus(&self, apparatus: &str) -> StoreResult<Vec<OrderRunSession>> {
                Ok(self.order_run_sessions_for_audit().await?.into_iter()
                    .filter(|session| session.status == OrderRunStatus::Active && session.apparatus.trim() == apparatus.trim())
                    .collect())
            }
            async fn bosma_astatka_reports_for_order(
                &self,
                _order_id: &str,
            ) -> StoreResult<Vec<BosmaAstatkaReport>> {
                Err(ProductionMapError::StoreFailed)
            }
            async fn put_bosma_astatka_report(&self, _report: BosmaAstatkaReport) -> StoreResult<()> {
                Err(ProductionMapError::StoreFailed)
            }
            async fn laminatsiya_astatka_reports_for_order(
                &self,
                _order_id: &str,
            ) -> StoreResult<Vec<LaminatsiyaAstatkaReport>> {
                Ok(Vec::new())
            }
            async fn put_laminatsiya_astatka_report(
                &self,
                _report: LaminatsiyaAstatkaReport,
            ) -> StoreResult<()> {
                Ok(())
            }
            async fn rezka_astatka_reports_for_order(
                &self,
                _order_id: &str,
            ) -> StoreResult<Vec<RezkaAstatkaReport>> {
                Ok(Vec::new())
            }
            async fn put_rezka_astatka_report(&self, _report: RezkaAstatkaReport) -> StoreResult<()> {
                Ok(())
            }
            async fn progress_batch(&self, _batch_id: &str) -> StoreResult<Option<OrderProgressBatch>> {
                Ok(None)
            }
            async fn progress_batch_by_qr(
                &self,
                _qr_payload: &str,
            ) -> StoreResult<Option<OrderProgressBatch>> {
                Ok(None)
            }
            async fn progress_batches_for_worker(
                &self,
                _worker_refs: &[String],
                _worker_display_name: &str,
                _limit: usize,
            ) -> StoreResult<Vec<OrderProgressBatch>> {
                Ok(Vec::new())
            }
            async fn progress_batches_for_order(
                &self,
                _order_id: &str,
            ) -> StoreResult<Vec<OrderProgressBatch>> {
                Ok(Vec::new())
            }
            async fn progress_batches_for_orders(
                &self,
                order_ids: &[String],
            ) -> StoreResult<BTreeMap<String, Vec<OrderProgressBatch>>> {
                let mut batches = BTreeMap::new();
                for order_id in order_ids {
                    let order_id = order_id.trim();
                    if order_id.is_empty() {
                        continue;
                    }
                    batches.insert(
                        order_id.to_string(),
                        self.progress_batches_for_order(order_id).await?,
                    );
                }
                Ok(batches)
            }
            /// Visible controls require complete histories. For off-page peers the
            /// caller only tests whether a waiting route reaches the station.
            async fn queue_control_batches(
                &self, detail_ids: &[String], peer_ids: &[String],
            ) -> StoreResult<BTreeMap<String, Vec<OrderProgressBatch>>> {
                if peer_ids.is_empty() {
                    return self.progress_batches_for_orders(detail_ids).await;
                }
                let ids = detail_ids.iter().chain(peer_ids).cloned().collect::<Vec<_>>();
                self.progress_batches_for_orders(&ids).await
            }
            /// Immutable histories can be shared between queue projections.
            /// Other stores retain their existing queue read and peer semantics.
            async fn queue_batch_snapshot(
                &self, detail_ids: &[String], peer_ids: &[String],
            ) -> StoreResult<BTreeMap<String, std::sync::Arc<Vec<OrderProgressBatch>>>> {
                Ok(self.queue_control_batches(detail_ids, peer_ids).await?
                    .into_iter().map(|(id, rows)| (id, std::sync::Arc::new(rows))).collect())
            }
            /// Queue decisions only. Stores may omit display, accounting and
            /// audit fields. Never use these rows for mutation or API payloads.
            async fn queue_control_snapshot(
                &self, detail_ids: &[String], peer_ids: &[String],
            ) -> StoreResult<BTreeMap<String, std::sync::Arc<Vec<OrderProgressBatch>>>> {
                self.queue_batch_snapshot(detail_ids, peer_ids).await
            }
            async fn progress_batch_corrections_for_order(
                &self,
                _order_id: &str,
            ) -> StoreResult<Vec<ProgressBatchCorrectionRecord>> {
                Ok(Vec::new())
            }
            async fn correct_progress_batch(
                &self,
                _current: OrderProgressBatch,
                _input: ProgressBatchCorrectionInput,
                _actor: QueueActionActor,
            ) -> StoreResult<OrderProgressBatch> {
                Err(ProductionMapError::StoreFailed)
            }
            /// Consume validated rows in source order. Discard partial results on error.
            async fn visit_audit_batches(
                &self,
                visit: &mut (dyn FnMut(OrderProgressBatch) + Send),
            ) -> StoreResult<()> {
                self.progress_batches_for_audit().await?.into_iter().for_each(visit);
                Ok(())
            }

            async fn progress_batches_for_audit(&self) -> StoreResult<Vec<OrderProgressBatch>> {
                self.wip_progress_batches(WipProgressBatchQuery::new(
                    "", "", "", None, true, "", 10_000,
                ))
                .await
            }
            async fn apparatus_transfers_for_audit(
                &self,
            ) -> StoreResult<Vec<ProductionMapApparatusTransferRecord>> {
                Ok(Vec::new())
            }
            async fn wip_progress_batches(
                &self,
                _query: WipProgressBatchQuery,
            ) -> StoreResult<Vec<OrderProgressBatch>> {
                Ok(Vec::new())
            }
            async fn opening_wip_by_idempotency_key(
                &self,
                _idempotency_key: &str,
            ) -> StoreResult<Option<OpeningWipRecord>> {
                Ok(None)
            }
            async fn waiting_opening_intakes(
                &self,
                order_id: &str,
            ) -> StoreResult<Vec<OpeningWipIntake>> {
                let records = self.opening_wip_records(OpeningWipQuery {
                    order_id: order_id.trim().to_owned(),
                    wip_status: None,
                    limit: 10_000,
                }).await?;
                Ok(records.into_iter()
                    .filter(|record| record.intake.status == OpeningWipIntakeStatus::Confirmed
                        && record.batches.iter().any(|b| b.wip_status == OpeningWipBatchStatus::Waiting))
                    .map(|record| record.intake)
                    .collect())
            }

            async fn opening_wip_records(
                &self,
                _query: OpeningWipQuery,
            ) -> StoreResult<Vec<OpeningWipRecord>> {
                Ok(Vec::new())
            }
            async fn opening_wip_batch(
                &self,
                _batch_id: &str,
                _qr_payload: &str,
            ) -> StoreResult<Option<OpeningWipBatchRecord>> {
                Ok(None)
            }
            async fn create_opening_wip(
                &self,
                _write: OpeningWipCreateWrite,
            ) -> StoreResult<OpeningWipRecord> {
                Err(ProductionMapError::StoreFailed)
            }
            async fn opening_wip_audit(
                &self, _before: Option<i64>,
            ) -> StoreResult<Vec<crate::core::production_map::OpeningWipAudit>> {
                Err(ProductionMapError::StoreFailed)
            }
            async fn delete_opening_wip_batch(
                &self,
                _write: OpeningWipDeleteWrite,
            ) -> StoreResult<OpeningWipBatchRecord> {
                Err(ProductionMapError::StoreFailed)
            }
            $($following)*
        }
    };
}
