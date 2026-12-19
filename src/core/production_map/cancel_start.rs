//! Undo only an untouched, worker-owned WIP Start with a durable checkpoint.
use super::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub(crate) const CHECKPOINT: &str = "_cancel_start";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancelStartControl {
    pub session_id: String,
    pub token: String,
    pub worker_ref: String,
    pub previous_state: queue_state::ApparatusQueueOrderState,
}

pub(crate) fn fingerprint(session: &OrderRunSession) -> String {
    let mut session = session.clone();
    if let Some(payload) = session.payload_json.as_object_mut() {
        payload.remove(CHECKPOINT);
    }
    checkpoint_token(&session)
}

pub(crate) fn checkpoint_token(value: &impl Serialize) -> String {
    format!("{:x}", Sha256::digest(serde_json::to_vec(value).expect("checkpoint serializes")))
}

pub(crate) fn control(session: &OrderRunSession) -> Option<CancelStartControl> {
    let checkpoint = session.payload_json.get(CHECKPOINT)?;
    let control: CancelStartControl =
        serde_json::from_value(checkpoint.get("control")?.clone()).ok()?;
    if !matches!(session.worker_role.as_str(), "aparatchi" | "rezka_master") {
        return None;
    }
    checked_control(control, session.status == OrderRunStatus::Active, &session.worker_ref,
                    &session.session_id, &fingerprint(session))
}

/// Adapters supply the locked, role-authorized worker and a fresh resource witness.
pub(crate) fn checked_control(control: CancelStartControl, active: bool, worker: &str,
    session_id: &str, fingerprint: &str) -> Option<CancelStartControl> {
    (active && !worker.is_empty()
        && control.worker_ref == worker
        && control.session_id == session_id
        && matches!(
            control.previous_state,
            queue_state::ApparatusQueueOrderState::Pending
                | queue_state::ApparatusQueueOrderState::Completed
        )
        && control.token == fingerprint)
    .then_some(control)
}

pub(crate) fn audit_event(
    session: &OrderRunSession,
    actor: &QueueActionActor,
    payload: serde_json::Value,
) -> OrderProgressEvent {
    super::service_progress_support::zero_quantity_event(
        super::service_progress_support::ProgressRecordContext {
            session,
            apparatus: &session.apparatus,
            order_id: &session.order_id,
            action: queue_state::ApparatusQueueAction::Pause,
            actor,
        },
        String::new(),
        String::new(),
        payload,
    )
}

impl ProductionMapService {
    #[allow(clippy::too_many_arguments)]
    pub async fn cancel_started_work(
        &self,
        apparatus: &str,
        order_id: &str,
        session_id: &str,
        token: &str,
        assigned: &[String],
        actor: QueueActionActor,
    ) -> Result<(), ProductionMapError> {
        if !super::temporary_pause::valid_actor(
            apparatus, order_id, session_id, token, &actor, assigned,
        ) {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        let canonical = self.resolve_canonical_apparatus_text(apparatus).await?;
        if !super::apparatus::requires_previous_stage(&canonical) {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        let _guard = self.apparatus_action_guard(apparatus).await;
        let tag = self.store
            .commit_cancel_start(apparatus, order_id, session_id, token, &actor, assigned)
            .await?;
        self.notify_queue_commit(tag.as_deref());
        Ok(())
    }
}
