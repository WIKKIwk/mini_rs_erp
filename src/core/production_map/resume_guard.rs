//! A pause is a queue transition, not a session. Even re-pause can restore
//! the previous session byte for byte. Use the immutable queue event as its
//! generation, including for legacy queues without a pause token.
use super::{
    ApparatusQueueActionEvent, PreparedApparatusQueueAction, ProductionMapError,
    ProductionMapService,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub(crate) const LOOKUP: &str = "SELECT
    (SELECT event_id FROM mini_queue_action_events
     WHERE canonical_apparatus_id=$1 AND order_id=$2 ORDER BY id DESC LIMIT 1),
    (SELECT payload_json->'resume_receipt' FROM mini_queue_action_events
     WHERE $3::text IS NOT NULL AND canonical_apparatus_id=$1 AND order_id=$2
       AND action='resume' AND payload_json->'resume_receipt'->>'operation_id'=$3 LIMIT 1)";

pub(crate) fn pause_id(station: &str, order: &str, latest: Option<&str>) -> String {
    format!(
        "{:x}",
        Sha256::digest(json!(["pause-v1", station, order, latest]).to_string())
    )
}

pub(crate) fn memory_lookup(
    events: &[ApparatusQueueActionEvent],
    station: &str,
    order: &str,
    operation: Option<&str>,
) -> (Option<String>, Option<Value>) {
    let mut matching = events
        .iter()
        .rev()
        .filter(|e| e.apparatus == station && e.order_id == order);
    let latest = matching.clone().next().map(|e| e.event_id.clone());
    let receipt = operation
        .and_then(|op| matching.find(|e| e.payload_json["resume_receipt"]["operation_id"] == op))
        .map(|e| e.payload_json["resume_receipt"].clone());
    (latest, receipt)
}

pub(crate) fn check_write(
    event: &ApparatusQueueActionEvent,
    latest: Option<String>,
    saved: Option<Value>,
) -> Result<(), ProductionMapError> {
    let receipt = &event.payload_json["resume_receipt"];
    if saved.is_some()
        || receipt["pause_id"] != pause_id(&event.apparatus, &event.order_id, latest.as_deref())
    {
        return Err(ProductionMapError::QueueActionNotAllowed);
    }
    Ok(())
}

impl ProductionMapService {
    pub(crate) async fn resume_guard_state(
        &self,
        station: &str,
        order: &str,
        operation: Option<&str>,
    ) -> Result<(String, Option<Value>), ProductionMapError> {
        let (latest, saved) = self
            .store
            .resume_guard_state(station, order, operation)
            .await?;
        Ok((pause_id(station, order, latest.as_deref()), saved))
    }
}

impl PreparedApparatusQueueAction {
    pub(crate) fn bind_resume(&mut self, pause: &str, operation: &str, fingerprint: &str) -> Value {
        let receipt =
            json!({"pause_id":pause,"operation_id":operation,"event_id":self.event.event_id});
        self.event.payload_json["resume_receipt"] = receipt.clone();
        self.event.payload_json["resume_receipt"]["fingerprint"] = json!(fingerprint);
        receipt
    }
}
