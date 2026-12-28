use super::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub(super) struct RollRequest {
    pub station: String,
    pub order: String,
    pub cycle: String,
    pub operation: String,
    pub fingerprint: String,
}

impl RollRequest {
    pub fn parse(
        raw: &Bytes,
        input: &QueueActionCommand,
        apparatus: &QueueApparatusMetadata,
        principal: &Principal,
        cycle: String,
        operation: String,
    ) -> Result<Option<Self>, AdminError> {
        use queue_state::ApparatusQueueAction as Action;
        if !matches!(apparatus.operation, ExecutionOperation::Print | ExecutionOperation::Laminate | ExecutionOperation::Cut)
            || !matches!(input.action, Action::Pause | Action::DetachRoll | Action::RollComplete)
            || (apparatus.is_rezka() && input.action == Action::RollComplete
                && input.progress.rezka_record_frame_index.is_some())
            // These two transitions update an existing lamination input,
            // never producing a new batch or label.
            || (input.action == Action::Pause && input.progress.worker_handoff)
            || (input.action == Action::DetachRoll && input.progress.remove_roll_from_apparatus)
            || !input.progress.freeze_request_id.trim().is_empty()
        {
            return Ok(None);
        }
        let mut body: Value = parse_json(raw)?;
        // A retry may ask for fresh controls or choose another transport. It
        // must never dispatch another print, even when these fields differ.
        if let Some(map) = body.as_object_mut() {
            for field in [
                "rezka_net_confirmation",
                "include_control",
                "driver_url",
                "print_transport",
                "print_mode",
                "printer",
                "print_count",
            ] {
                map.remove(field);
            }
        }
        let actor = queue_action_actor(principal);
        let fingerprint = format!(
            "{:x}",
            Sha256::digest(json!([actor.role, actor.ref_, body]).to_string().as_bytes())
        );
        Ok(Some(Self {
            station: input.apparatus.clone(),
            order: input.order_id.clone(),
            cycle,
            operation,
            fingerprint,
        }))
    }

    pub fn bind(
        &self,
        prepared: &mut crate::core::production_map::PreparedApparatusQueueAction,
    ) -> Result<Value, AdminError> {
        if self.cycle.len() != 64
            || self.operation.is_empty()
            || self.operation.len() > 128
            || !self
                .operation
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_:.".contains(&b))
        {
            return Err(conflict("roll_cycle_required"));
        }
        prepared
            .bind_roll_output(&self.cycle, &self.operation, &self.fingerprint)
            .ok_or_else(|| conflict("roll_cycle_conflict"))
    }

    pub async fn replay(
        &self,
        state: &AppState,
        principal: &Principal,
        headers: &HeaderMap,
        include_control: bool,
    ) -> Result<Option<Response>, AdminError> {
        if self.operation.is_empty() || self.operation.len() > 128 {
            return Ok(None);
        }
        let Some(mut receipt) = state
            .production_maps
            .roll_output_receipt(&self.station, &self.order, &self.operation)
            .await
            .map_err(production_map_error)?
        else {
            return Ok(None);
        };
        if receipt["fingerprint"] != self.fingerprint || receipt["cycle_id"] != self.cycle {
            return Err(conflict("roll_operation_conflict"));
        }
        receipt.as_object_mut().unwrap().remove("fingerprint");
        let states = state
            .production_maps
            .apparatus_queue_states()
            .await
            .map_err(production_map_error)?;
        let mut response = json!({
            "ok":true,"roll_result":"already_saved","roll_receipt":receipt,
            "states":states.get(&self.station).cloned().unwrap_or_default(),
            "progress_event":null,"progress_batch":null,"progress_batches":[],
            "print":null,"prints":[],
        });
        if include_control {
            response["control_state"] = json!(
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
        Ok(Some(json_response(response)))
    }
}
