// Only keep data used across rows. The store has already decoded and validated
// the complete row, including fields absent from these projections.
struct AuditBatch {
    session_id: String,
    order_id: String,
    apparatus: String,
    action: queue_state::ApparatusQueueAction,
    status: OrderProgressBatchStatus,
    wip_status: OrderProgressBatchWipStatus,
    worker_ref: String,
    current_apparatus: String,
    next_apparatus: String,
    parent_batch_id: String,
    used_by_session_id: String,
    used_by_apparatus: String,
    processed_by_session_id: String,
    processed_by_apparatus: String,
    qr_payload: String,
    consistent_action_status: bool,
    layer_remainder: bool,
    has_finished_stock: bool,
}

impl From<OrderProgressBatch> for AuditBatch {
    fn from(row: OrderProgressBatch) -> Self {
        Self {
            consistent_action_status: row.has_consistent_action_status(),
            layer_remainder: row.is_layer_remainder(),
            has_finished_stock: row
                .payload_json
                .get("finished_goods_stock_id")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|s| !s.trim().is_empty()),
            session_id: row.session_id,
            order_id: row.order_id,
            apparatus: row.apparatus,
            action: row.action,
            status: row.status,
            wip_status: row.wip_status,
            worker_ref: row.worker_ref,
            current_apparatus: row.current_apparatus,
            next_apparatus: row.next_apparatus,
            parent_batch_id: row.parent_batch_id,
            used_by_session_id: row.used_by_session_id,
            used_by_apparatus: row.used_by_apparatus,
            processed_by_session_id: row.processed_by_session_id,
            processed_by_apparatus: row.processed_by_apparatus,
            qr_payload: row.qr_payload,
        }
    }
}

struct AuditSession {
    session_id: String,
    order_id: String,
    apparatus: String,
    status: OrderRunStatus,
    is_requeued: bool,
    skip_progress: bool,
}

impl From<OrderRunSession> for AuditSession {
    fn from(row: OrderRunSession) -> Self {
        // The queue-state exception is Paused-only. The progress exception
        // also applies to a detached roll with the raw requeue flag.
        let skip_progress = row.is_print_transfer_continuation()
            || temporary_pause::is_temporarily_paused(&row)
            || [
                "requeued_at_tail",
                "worker_handoff",
                "roll_removed_from_apparatus",
            ]
            .iter()
            .any(|key| {
                row.payload_json
                    .get(*key)
                    .and_then(serde_json::Value::as_bool)
                    == Some(true)
            });
        Self {
            is_requeued: row.is_requeued_at_tail(),
            skip_progress,
            session_id: row.session_id,
            order_id: row.order_id,
            apparatus: row.apparatus,
            status: row.status,
        }
    }
}

pub(crate) trait AuditQrRow {
    fn qr_and_owner(&self) -> (&str, &str);
}

impl AuditQrRow for AuditBatch {
    fn qr_and_owner(&self) -> (&str, &str) {
        (self.qr_payload.trim(), self.order_id.trim())
    }
}

#[cfg(test)]
impl AuditQrRow for OrderProgressBatch {
    fn qr_and_owner(&self) -> (&str, &str) {
        (self.qr_payload.trim(), self.order_id.trim())
    }
}
