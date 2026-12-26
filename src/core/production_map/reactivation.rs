//! Explicit correction of a premature Complete. It never reverses production quantities.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReactivationRecloseControl {
    pub session_id: String,
    pub stage_node_id: String,
    pub token: String,
    pub worker_role: String,
    pub worker_ref: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub return_materials: Vec<ProductionQrRawMaterial>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialReturnConfirmation {
    pub materials: Vec<ProductionQrRawMaterial>,
    #[serde(default)]
    pub comment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingMaterialReturn {
    pub return_id: String,
    pub order_id: String,
    pub apparatus: String,
    pub barcode: String,
    pub item_name: String,
    pub qty: f64,
    pub uom: String,
    pub worker: String,
    pub comment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReactivationRecloseTarget {
    pub apparatus: String,
    pub order_id: String,
    pub session_id: String,
    pub stage_node_id: String,
    pub token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_confirmation: Option<MaterialReturnConfirmation>,
}

/// A continuation has no output until its first production cycle. Its
/// provenance belongs to the session; only Reclose is private to the opener.
pub(super) fn resumable_continuation(session: &OrderRunSession) -> bool {
    let payload = &session.payload_json;
    session.status == OrderRunStatus::Paused
        && payload.get("reactivation_token").and_then(serde_json::Value::as_str)
            .is_some_and(|token| token.len() == 64)
        && payload.get("_reactivation_of_session_id").and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.trim().is_empty() && id != session.session_id)
        && (reclose_control(session).is_some() || payload["_reactivation_started"] == true)
}

/// Only a paused continuation that has never started can undo its reopening.
pub(crate) fn reclose_control(session: &OrderRunSession) -> Option<ReactivationRecloseControl> {
    if session.status != OrderRunStatus::Paused
        || session.payload_json.get("_reactivation_started").and_then(serde_json::Value::as_bool) == Some(true)
        || !session.payload_json.get("_reactivation_reclose").is_some_and(serde_json::Value::is_object)
    {
        return None;
    }
    let token = session.payload_json.get("reactivation_token")?.as_str()?;
    if token.len() != 64 { return None; }
    let baseline = session.payload_json.get("_reactivation_reclose")?.get("payload")?;
    for key in ["rezka_output_cycle", "rezka_output_revision", "rezka_output_report", "rezka_reference_frame_index",
        "rezka_active_partial_rolls", "rezka_recorded_kadr_counts", "qolip_code", "qolip_codes", "qolip_set_id", "qolip_set_snapshot", "qolip_confirmation"] {
        if session.payload_json.get(key) != baseline.get(key) { return None; }
    }
    let original = ProductionQrSessionResources::for_session(&OrderRunSession {
        payload_json: baseline.clone(), ..session.clone()
    });
    let mut return_materials = ProductionQrSessionResources::for_session(session).raw_materials;
    return_materials.retain(|r| !original.raw_materials.contains(r));
    Some(ReactivationRecloseControl {
        return_materials,
        session_id: session.session_id.clone(), stage_node_id: session.stage_node_id.clone(),
        token: token.into(), worker_role: session.worker_role.clone(), worker_ref: session.worker_ref.clone(),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReactivationSelector {
    pub apparatus: String,
    pub order_id: String,
    #[serde(default)]
    pub batch_id: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReactivationTarget {
    pub apparatus: String,
    pub order_id: String,
    #[serde(default)]
    pub batch_id: String,
    pub session_id: String,
    pub stage_node_id: String,
    pub token: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReactivationPreview {
    pub available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub denial_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<ReactivationTarget>,
}
impl ReactivationTarget {
    pub(crate) fn checked(&self, expected: &Self) -> Result<(), &'static str> {
        if self == expected { Ok(()) } else { Err("stale_target") }
    }
}

pub(crate) fn check_reactivation_state(lifecycle: &str, control: Option<(String, Option<serde_json::Value>)>,
    busy: bool) -> Result<(), &'static str> {
    if matches!(lifecycle, "closed" | "cancelled")
        || control.is_some_and(|(state, early)| state != "active" || early.is_some()) {
        Err("order_closed")
    } else if busy {
        Err("apparatus_busy")
    } else {
        Ok(())
    }
}

impl ReactivationPreview {
    pub(crate) fn from_target(result: Result<ReactivationTarget, &'static str>) -> Self {
        match result {
            Ok(target) => Self { available: true, denial_reason: None, target: Some(target) },
            Err(reason) => Self::denied(reason),
        }
    }

    pub(crate) fn denied(reason: &str) -> Self {
        Self {
            available: false,
            denial_reason: Some(reason.into()),
            target: None,
        }
    }
}
impl ProductionMapService {
    pub async fn pending_material_returns(&self, groups: &[String], actor: &QueueActionActor)
        -> Result<Vec<PendingMaterialReturn>, ProductionMapError> {
        if actor.role != "material_taminotchi" || actor.ref_.trim().is_empty() {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        self.store.pending_material_returns(groups).await
    }

    pub async fn accept_material_return(&self, id: &str, groups: &[String], actor: &QueueActionActor)
        -> Result<String, ProductionMapError> {
        if actor.role != "material_taminotchi" || actor.ref_.trim().is_empty() || id.is_empty() || id.len() > 256 {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        let warehouse = self.store.accept_material_return(id, groups, actor).await?;
        self.notify_live();
        Ok(warehouse)
    }

    pub async fn reclose_reactivated_work(
        &self, target: &ReactivationRecloseTarget, assigned: &[String], actor: &QueueActionActor,
    ) -> Result<(), ProductionMapError> {
        self.validate_reactivation_selector(&ReactivationSelector {
            apparatus: target.apparatus.clone(), order_id: target.order_id.clone(), batch_id: String::new(),
        }, assigned, actor).await?;
        if target.return_confirmation.as_ref().is_some_and(|c|
            c.materials.is_empty() || c.comment.chars().count() > 500 || c.comment.contains('\0'))
            || target.token.len() != 64 || target.session_id.is_empty() || target.session_id.len() > 4096
            || target.stage_node_id.is_empty() || target.stage_node_id.len() > 512 {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        let _guard = self.queue_action_guard().await;
        self.store.reclose_reactivated_work(target, actor, assigned).await?;
        self.notify_live();
        Ok(())
    }
    async fn validate_reactivation_selector(
        &self,
        selector: &ReactivationSelector,
        assigned: &[String],
        actor: &QueueActionActor,
    ) -> Result<(bool, bool), ProductionMapError> {
        if !matches!(actor.role.as_str(), "aparatchi" | "rezka_master")
            || actor.ref_.trim().is_empty()
            || selector.order_id.trim().is_empty()
            || selector.order_id.starts_with("training-")
            || selector.order_id.len() > 512
            || selector.batch_id.len() > 512
            || !assigned.iter().any(|id| id == &selector.apparatus)
        {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        let canonical = self
            .resolve_order_apparatus(&selector.apparatus, &selector.order_id)
            .await?;
        let is_rezka = apparatus::is_rezka_apparatus(&canonical);
        let is_print = pechat::is_pechat_apparatus(&canonical);
        let is_lamination = apparatus::uses_lamination_workflow(&canonical);
        if (actor.role == "rezka_master" || !(is_print || is_lamination)) && !is_rezka {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        Ok((is_print, is_lamination))
    }
    /// A matching immutable receipt acknowledges a retry without reading or
    /// preparing resources for whatever work is current now.
    pub async fn reactivation_was_applied(
        &self, target: &ReactivationTarget, assigned: &[String], actor: &QueueActionActor,
    ) -> Result<bool, ProductionMapError> {
        self.validate_reactivation_selector(&ReactivationSelector {
            apparatus: target.apparatus.clone(), order_id: target.order_id.clone(),
            batch_id: target.batch_id.clone(),
        }, assigned, actor).await?;
        if target.token.len() != 64 || target.session_id.is_empty() || target.stage_node_id.is_empty() {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        self.store.reactivation_was_applied(target, actor).await
    }
    pub async fn preview_reactivation(
        &self,
        selector: &ReactivationSelector,
        assigned: &[String],
        actor: &QueueActionActor,
    ) -> Result<ReactivationPreview, ProductionMapError> {
        let (is_print, is_lamination) = self
            .validate_reactivation_selector(selector, assigned, actor)
            .await?;
        self.store
            .preview_reactivation(selector, actor, is_print, is_lamination)
            .await
    }
    pub async fn reactivate_completed_work(
        &self,
        target: &ReactivationTarget,
        assigned: &[String],
        actor: &QueueActionActor,
        checkouts: &[crate::core::qolip::QolipCheckout],
    ) -> Result<(), ProductionMapError> {
        let (is_print, is_lamination) = self
            .validate_reactivation_selector(
                &ReactivationSelector {
                    apparatus: target.apparatus.clone(),
                    order_id: target.order_id.clone(),
                    batch_id: target.batch_id.clone(),
                },
                assigned,
                actor,
            )
            .await?;
        if target.token.len() != 64
            || target.session_id.is_empty()
            || target.stage_node_id.is_empty()
        {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        let _guard = self.queue_action_guard().await;
        self.store
            .reactivate_completed_work(target, actor, assigned, checkouts, is_print, is_lamination)
            .await?;
        self.notify_live();
        Ok(())
    }
}
