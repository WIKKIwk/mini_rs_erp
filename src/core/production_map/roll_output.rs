//! A session may survive many physical rolls. Only finishing a roll advances
//! its generation. Individual Rezka frames keep their existing slot protocol.
use super::{PreparedApparatusQueueAction, ProductionMapError, ProductionMapService};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub(crate) fn cycle(session: &str, payload: &Value) -> String {
    let generation = payload["roll_generation"].as_str().unwrap_or_default();
    format!("{:x}", Sha256::digest(format!("{session}\0{generation}")))
}

// Operation IDs are scoped to a machine and order. Read the durable progress
// event, not the mutable session or a process-local retry cache.
pub(crate) const RECEIPT_SQL: &str = "SELECT payload_json->'roll_receipt'
    FROM mini_order_progress_events
    WHERE canonical_apparatus_id=$1 AND order_id=$2
      AND payload_json->'roll_receipt'->>'operation_id'=$3 LIMIT 1";

impl ProductionMapService {
    pub(crate) async fn roll_output_receipt(
        &self,
        station: &str,
        order: &str,
        operation: &str,
    ) -> Result<Option<Value>, ProductionMapError> {
        self.store
            .roll_output_receipt(station, order, operation)
            .await
    }
}

impl PreparedApparatusQueueAction {
    pub(crate) fn bind_roll_output(
        &mut self,
        cycle_id: &str,
        operation_id: &str,
        fingerprint: &str,
    ) -> Option<Value> {
        let event = self.progress_event.as_mut()?;
        // Output preparation carries forward the original roll_generation
        // via preserve_qolip_lineage. Only a guarded whole roll advances it.
        let session = self.session.as_mut()?;
        if cycle(&session.session_id, &session.payload_json) != cycle_id {
            return None;
        }
        session.payload_json["roll_generation"] = json!(event.event_id);
        let batches = if self.progress_batches.is_empty() {
            self.progress_batch.as_slice()
        } else {
            &self.progress_batches
        };
        let receipt = json!({
            "operation_id":operation_id,"cycle_id":cycle_id,
            "event_id":event.event_id,
            "batch_ids":batches.iter().map(|b| &b.batch_id).collect::<Vec<_>>(),
            "fingerprint":fingerprint
        });
        event.payload_json["roll_receipt"] = receipt.clone();
        Some(receipt)
    }
}
