use std::time::{SystemTime, UNIX_EPOCH};

use super::super::queue_state;
use super::super::types::{CompletionRequestDecision, QueueActionActor};

pub(in crate::core::production_map) fn queue_action_event_id(
    apparatus: &str,
    order_id: &str,
    action: queue_state::ApparatusQueueAction,
) -> String {
    let stamp = action_stamp(action);
    format!(
        "production-map-queue:{stamp}:{}:{}:{}",
        apparatus.trim(),
        order_id.trim(),
        action.as_str()
    )
}

pub(in crate::core::production_map) fn completion_request_decision_event_id(
    request_event_id: &str,
    decision: CompletionRequestDecision,
) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    format!(
        "production-map-completion-request:{nanos}:{}:{}",
        request_event_id.trim(),
        decision.as_str()
    )
}


pub(in crate::core::production_map) fn unix_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs() as i64)
        .unwrap_or_default()
}

pub(in crate::core::production_map) fn progress_session_id(
    apparatus: &str,
    order_id: &str,
    actor: &QueueActionActor,
) -> String {
    let stamp = unix_nanos();
    format!(
        "order-run:{stamp}:{}:{}:{}",
        sanitize_id(apparatus),
        sanitize_id(order_id),
        sanitize_id(&actor.ref_)
    )
}

pub(in crate::core::production_map) fn progress_event_id(
    session_id: &str,
    order_id: &str,
    action: queue_state::ApparatusQueueAction,
) -> String {
    let stamp = action_stamp(action);
    format!(
        "order-progress:{stamp}:{}:{}:{}",
        sanitize_id(session_id),
        sanitize_id(order_id),
        action.as_str()
    )
}

pub(crate) fn progress_batch_id(
    apparatus: &str,
    order_id: &str,
    action: queue_state::ApparatusQueueAction,
) -> String {
    let stamp = action_stamp(action);
    format!(
        "progress-batch:{stamp}:{}:{}:{}",
        sanitize_id(apparatus),
        sanitize_id(order_id),
        action.as_str()
    )
}

pub(crate) fn progress_qr_payload(batch_id: &str) -> String {
    let stamp = batch_id
        .split(':')
        .nth(1)
        .and_then(|value| value.parse::<u128>().ok())
        .unwrap_or_else(unix_nanos);
    let stamp = (stamp & u128::from(u64::MAX)) as u64;
    let hash = progress_qr_hash(batch_id);
    format!("4001{stamp:016X}{hash:04X}")
}

// Separate concurrent outputs even when multiple processes read the same
// clock tick. The first numeric component remains the timestamp used by QR.
// Logical retries are identified by the roll receipt or Rezka cycle and slot.
fn action_stamp(action: queue_state::ApparatusQueueAction) -> String {
    let now = unix_nanos();
    if action.creates_resumable_output() || action == queue_state::ApparatusQueueAction::RollComplete {
        format!("{now}:{:032x}", rand::random::<u128>())
    } else {
        now.to_string()
    }
}

fn unix_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default()
}

fn progress_qr_hash(value: &str) -> u16 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in value.trim().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (hash & 0xffff) as u16
}

fn sanitize_id(value: &str) -> String {
    let sanitized = value
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    if sanitized.is_empty() {
        "blank".to_string()
    } else {
        sanitized
    }
}
