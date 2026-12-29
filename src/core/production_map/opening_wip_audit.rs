use super::{OpeningWipBatch, OpeningWipDeleteWrite, ProductionMapError};
use crate::core::session::models::SessionAudit;

#[derive(Debug, Clone)]
pub struct OpeningWipCancellation {
    pub order_id: String,
    pub qr_payload: String,
    pub request_id: String,
    pub reason: String,
    pub confirmed: bool,
    pub source: String,
    pub session: SessionAudit,
}

impl OpeningWipCancellation {
    pub(super) fn validate(&self) -> Result<(), ProductionMapError> {
        if !self.confirmed
            || self.reason.trim().is_empty()
            || self.reason.chars().count() > 500
            || self.reason.chars().any(char::is_control)
            || self.order_id.trim().is_empty()
            || self.qr_payload.trim().is_empty()
            || !matches!(self.source.as_str(), "long_press" | "api")
            || self.request_id.is_empty()
            || self.request_id.len() > 128
            || !self
                .request_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
            || self.session.session_id.is_empty()
        {
            return Err(ProductionMapError::OpeningWipInvalidInput);
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn fixture(batch: &OpeningWipBatch) -> Self {
        Self {
            order_id: batch.order_id.clone(),
            qr_payload: batch.qr_payload.clone(),
            request_id: format!("cancel-{}", batch.sequence_no),
            reason: "wrong weight".into(),
            source: "api".into(),
            confirmed: true,
            session: SessionAudit {
                session_id: "test-session".into(),
                ..Default::default()
            },
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct OpeningWipAudit {
    pub sequence: i64,
    pub action_id: String,
    pub request_id: String,
    pub action_type: String,
    pub order_id: String,
    pub batch_id: String,
    pub qr_payload: String,
    pub actor_ref: String,
    pub actor_role: String,
    pub actor_display_name: String,
    pub session_id: String,
    pub device_id: String,
    pub device_name: String,
    pub device_model: String,
    pub platform: String,
    pub os: String,
    pub app_version: String,
    pub ip_address: String,
    pub previous_status: String,
    pub new_status: String,
    pub reason: String,
    pub confirmed: bool,
    pub source: String,
    #[serde(rename = "created_at")]
    pub created_at_unix: i64,
}

impl OpeningWipDeleteWrite {
    // Bind the confirmation to the locked row. Snapshot actor and session data
    // so subsequent renames, logouts and order resets cannot rewrite history.
    pub(crate) fn audit(
        &self,
        batch: &OpeningWipBatch,
    ) -> Result<OpeningWipAudit, ProductionMapError> {
        let input = &self.cancellation;
        input.validate()?;
        if batch.order_id != input.order_id.trim()
            || batch.qr_payload != input.qr_payload.trim()
            || batch.batch_id != self.batch_id
        {
            return Err(ProductionMapError::OpeningWipInvalidInput);
        }
        let session = &input.session;
        Ok(OpeningWipAudit {
            sequence: 0,
            action_id: format!("{:032x}", rand::random::<u128>()),
            request_id: input.request_id.clone(),
            action_type: "opening_wip_cancel".into(),
            order_id: batch.order_id.clone(),
            batch_id: batch.batch_id.clone(),
            qr_payload: batch.qr_payload.clone(),
            actor_ref: self.actor.ref_.trim().into(),
            actor_role: self.actor.role.trim().into(),
            actor_display_name: self.actor.display_name.trim().into(),
            session_id: session.session_id.clone(),
            device_id: session.device_id.clone(),
            device_name: session.device_name.clone(),
            device_model: session.device_model.clone(),
            platform: session.platform.clone(),
            os: session.os.clone(),
            app_version: session.app_version.clone(),
            ip_address: session.ip_address.clone(),
            previous_status: batch.wip_status.as_str().into(),
            new_status: "void".into(),
            reason: input.reason.trim().into(),
            confirmed: input.confirmed,
            source: input.source.clone(),
            created_at_unix: self.deleted_at_unix,
        })
    }
}
