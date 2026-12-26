use super::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub(super) struct ResumeRequest {
    station: String,
    order: String,
    pause: String,
    operation: String,
    fingerprint: String,
}

impl ResumeRequest {
    pub fn parse(
        raw: &Bytes,
        input: &QueueActionCommand,
        principal: &Principal,
        pause: String,
        operation: &str,
    ) -> Result<Self, AdminError> {
        if pause.len() != 64
            || !pause.bytes().all(|c| c.is_ascii_hexdigit())
            || operation.is_empty()
            || operation.len() > 128
            || !operation
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_:.".contains(&c))
        {
            return Err(conflict("resume_pause_required"));
        }
        let mut body: Value = parse_json(raw)?;
        if let Some(fields) = body.as_object_mut() {
            fields.remove("include_control");
        }
        let actor = queue_action_actor(principal);
        let fingerprint = format!(
            "{:x}",
            Sha256::digest(json!([actor.role, actor.ref_, body]).to_string())
        );
        Ok(Self {
            station: input.apparatus.clone(),
            order: input.order_id.clone(),
            pause,
            operation: operation.to_owned(),
            fingerprint,
        })
    }
    pub fn bind(
        &self,
        prepared: &mut crate::core::production_map::PreparedApparatusQueueAction,
    ) -> Value {
        prepared.bind_resume(&self.pause, &self.operation, &self.fingerprint)
    }

    pub async fn check(
        &self,
        state: &AppState,
        principal: &Principal,
        headers: &HeaderMap,
        include_control: bool,
    ) -> Result<Option<Response>, AdminError> {
        let assigned = state.principal_assigned_apparatus(principal).await;
        if !queue_state::apparatus_matches_assigned(&self.station, &assigned)
            && !state
                .admin
                .principal_has_admin_workspace_access(principal)
                .await
        {
            return Err(bad_request("apparatus_not_assigned"));
        }
        let (current, receipt) = state
            .production_maps
            .resume_guard_state(&self.station, &self.order, Some(&self.operation))
            .await
            .map_err(production_map_error)?;
        let Some(mut receipt) = receipt else {
            if current != self.pause {
                return Err(conflict("resume_pause_changed"));
            }
            return Ok(None);
        };
        if receipt["fingerprint"] != self.fingerprint || receipt["pause_id"] != self.pause {
            return Err(conflict("resume_operation_conflict"));
        }
        receipt
            .as_object_mut()
            .ok_or_else(|| conflict("resume_operation_conflict"))?
            .remove("fingerprint");
        // Never return historic active state for an acknowledgement: another
        // worker may already have paused the same session again.
        let states = state
            .production_maps
            .apparatus_queue_states()
            .await
            .map_err(production_map_error)?;
        let mut result = json!({"ok":true, "states":states.get(&self.station).cloned().unwrap_or_default(),
            "resume_result":"already_applied","resume_receipt":receipt,
            "progress_event":null,"progress_batch":null,"progress_batches":[],"print":null,"prints":[]});
        if include_control {
            result["control_state"] = json!(
                queue_action_response_control(
                    state,
                    principal,
                    headers,
                    &self.station,
                    &self.order
                )
                .await
            );
        }
        Ok(Some(json_response(result)))
    }
}
