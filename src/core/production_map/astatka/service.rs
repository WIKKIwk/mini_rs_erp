use super::*;

use std::time::{SystemTime, UNIX_EPOCH};

use super::progress::unix_seconds;
use crate::core::apparatus_standard::ApparatusId;
use crate::core::quantity::positive_erp_quantity;

impl ProductionMapService {
    #[allow(clippy::too_many_arguments)]
    pub async fn record_laminatsiya_astatka(
        &self,
        apparatus: &str,
        order_id: &str,
        actor: QueueActionActor,
        lamination_print_leftover_rolls: Option<f64>,
        lamination_film_leftover_rolls: Option<f64>,
        waste_split: Option<crate::core::production_map::WasteSplit>,
        total_waste: Option<f64>,
        finished_goods_meter: Option<f64>,
        finished_goods_kg: Option<f64>,
        bobina_kg: Option<f64>,
        description: &str,
    ) -> Result<LaminatsiyaAstatkaReport, ProductionMapError> {
        let apparatus = apparatus.trim();
        let order_id = order_id.trim();
        if apparatus.is_empty() || order_id.is_empty() {
            return Err(ProductionMapError::MissingId);
        }
        let apparatus_id = ApparatusId::new(apparatus.to_string())
            .map_err(|_| ProductionMapError::ProgressInputInvalid)?;
        let canonical = self.resolve_order_apparatus(apparatus, order_id).await?;
        if canonical.runtime.apparatus_id != apparatus_id
            || !super::apparatus::uses_lamination_workflow(&canonical)
        {
            return Err(ProductionMapError::ProgressInputInvalid);
        }
        let lamination_film_leftover_rolls =
            if crate::core::production_map::flexo_lak::is_lak_workflow(&canonical) {
                if lamination_film_leftover_rolls.is_some_and(|value| value != 0.0) {
                    return Err(ProductionMapError::ProgressInputInvalid);
                }
                Some(0.0)
            } else {
                lamination_film_leftover_rolls
            };
        if let Some(split) = waste_split {
            split.validate(&canonical, total_waste)?;
        } else if !total_waste.is_some_and(|kg| kg.is_finite() && kg >= 0.0) {
            return Err(ProductionMapError::LaminatsiyaAstatkaMetricsRequired);
        }
        for metric in [
            lamination_print_leftover_rolls,
            lamination_film_leftover_rolls,
        ] {
            if !metric.is_some_and(|value| value.is_finite() && value >= 0.0) {
                return Err(ProductionMapError::LaminatsiyaAstatkaMetricsRequired);
            }
        }
        for metric in [finished_goods_meter, finished_goods_kg, bobina_kg] {
            if metric.is_some_and(|value| positive_erp_quantity(value).is_none()) {
                return Err(ProductionMapError::LaminatsiyaAstatkaMetricsRequired);
            }
        }

        let order_id = self.astatka_order_id(order_id).await?;

        // Astatka is order-level audit data. Serialize the anchor lookup and
        // insert so two quick reports cannot receive the same interval.
        let _guard = self.queue_action_guard().await;
        let anchor = self.astatka_execution_anchor(&order_id, apparatus).await?;
        let previous_reports = self
            .store
            .laminatsiya_astatka_reports_for_order(&order_id)
            .await?;
        let previous_to = previous_reports
            .iter()
            .filter(|report| report.apparatus == apparatus)
            .map(|report| report.to_at_unix)
            .max();
        let from_at_unix = if let Some(previous_to) = previous_to {
            Some(previous_to)
        } else {
            self.astatka_initial_from_at(&order_id, apparatus).await?
        }
        .ok_or(ProductionMapError::OrderNotStarted)?;

        let to_at_unix = unix_seconds();
        if to_at_unix < from_at_unix {
            return Err(ProductionMapError::ProgressInputInvalid);
        }

        let created_at_unix = to_at_unix;
        let entropy = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let report = LaminatsiyaAstatkaReport {
            report_id: format!("laminatsiya-astatka:{entropy}:{order_id}"),
            order_id: order_id.to_string(),
            apparatus: apparatus.to_string(),
            from_at_unix,
            to_at_unix,
            lamination_print_leftover_rolls: lamination_print_leftover_rolls
                .expect("validated laminatsiya astatka metric"),
            lamination_film_leftover_rolls: lamination_film_leftover_rolls
                .expect("validated laminatsiya astatka metric"),
            waste_split,
            total_waste,
            finished_goods_meter,
            finished_goods_kg,
            bobina_kg,
            worker_role: actor.role.trim().to_string(),
            worker_ref: actor.ref_.trim().to_string(),
            worker_display_name: actor.display_name.trim().to_string(),
            description: description.trim().to_string(),
            created_at_unix,
        };
        self.store.commit_stage_astatka_report(StageAstatkaReport::Laminate(report.clone()), anchor, actor).await?;
        self.notify_live();
        Ok(report)
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn record_rezka_astatka(
        &self,
        apparatus: &str,
        order_id: &str,
        actor: QueueActionActor,
        total_waste: Option<f64>,
        rezka_bosma_waste: Option<f64>,
        rezka_lamination_waste: Option<f64>,
        rezka_edge_waste: Option<f64>,
        finished_goods_meter: Option<f64>,
        finished_goods_kg: Option<f64>,
        bobina_kg: Option<f64>,
        description: &str,
        expected_stage_node_id: &str,
        expected_session_id: &str,
        request_id: &str,
    ) -> Result<RezkaAstatkaReport, ProductionMapError> {
        let apparatus = apparatus.trim();
        let order_id = order_id.trim();
        if apparatus.is_empty() || order_id.is_empty() {
            return Err(ProductionMapError::MissingId);
        }
        let apparatus_id = ApparatusId::new(apparatus.to_string())
            .map_err(|_| ProductionMapError::ProgressInputInvalid)?;
        let canonical = self.resolve_canonical_apparatus(&apparatus_id).await?;
        if canonical.runtime.apparatus_id != apparatus_id
            || !super::apparatus::is_rezka_apparatus(&canonical)
        {
            return Err(ProductionMapError::ProgressInputInvalid);
        }
        if !total_waste.is_some_and(|value| value.is_finite() && value >= 0.0) {
            return Err(ProductionMapError::RezkaAstatkaMetricsRequired);
        }
        for metric in [finished_goods_meter, finished_goods_kg, bobina_kg] {
            if metric.is_some_and(|value| positive_erp_quantity(value).is_none()) {
                return Err(ProductionMapError::RezkaAstatkaMetricsRequired);
            }
        }

        let request_id = request_id.trim();
        let expected_session_id = expected_session_id.trim();
        if !(8..=128).contains(&request_id.len()) || expected_session_id.is_empty()
            || actor.ref_.trim().is_empty()
        {
            return Err(ProductionMapError::ProgressInputInvalid);
        }
        let order_id = self.astatka_order_id(order_id).await?;
        let request_json = serde_json::json!({
            "apparatus": apparatus, "order_id": order_id,
            "session_id": expected_session_id, "stage_node_id": expected_stage_node_id.trim(),
            "total_waste": total_waste, "rezka_bosma_waste": rezka_bosma_waste,
            "rezka_lamination_waste": rezka_lamination_waste, "rezka_edge_waste": rezka_edge_waste,
            "finished_goods_meter": finished_goods_meter, "finished_goods_kg": finished_goods_kg,
            "bobina_kg": bobina_kg, "description": description.trim(),
        });
        let _guard = self.queue_action_guard().await;
        // Recognize a committed request before looking at mutable execution state.
        if let Some((previous, report)) = self.store.rezka_astatka_commit_by_request_id(&actor, request_id).await? {
            return if previous == request_json { Ok(report) }
                else { Err(ProductionMapError::ProgressInputInvalid) };
        }
        let anchor = self.astatka_execution_anchor(&order_id, apparatus).await?;
        if anchor.as_ref().is_none_or(|session| session.session_id != expected_session_id) {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        let saved = self.map(&order_id).await?.ok_or(ProductionMapError::MapNotFound)?;
        // Use the execution occurrence, since one machine can be both an
        // intermediate and the final Rezka in the same order. Unresolved legacy
        // sessions retain the full-report requirement.
        let stage = anchor.as_ref().and_then(|session| {
            (!session.stage_node_id.trim().is_empty()).then(|| {
                chain::work_stage_for_station(&saved.map, apparatus, &session.stage_node_id)
            }).flatten()
        });
        if !expected_stage_node_id.trim().is_empty()
            && !stage.as_ref().is_some_and(|stage| {
                chain::stage_node_ids_match_for_map(
                    &saved.map, &stage.node_id, expected_stage_node_id,
                )
            })
        {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
        let total_waste_only = stage.as_ref().is_some_and(|stage| {
            !chain::is_final_work_stage_node(&saved.map, &stage.node_id)
        });
        let waste_category = |value: Option<f64>| {
            // Existing SQL columns remain numeric. Only a proven intermediate
            // stage may omit categories; older clients' supplied values survive.
            value.or(total_waste_only.then_some(0.0))
                .filter(|value| value.is_finite() && *value >= 0.0)
                .ok_or(ProductionMapError::RezkaAstatkaMetricsRequired)
        };
        let rezka_bosma_waste = waste_category(rezka_bosma_waste)?;
        let rezka_lamination_waste = waste_category(rezka_lamination_waste)?;
        let rezka_edge_waste = waste_category(rezka_edge_waste)?;
        let previous_reports = self
            .store
            .rezka_astatka_reports_for_order(&order_id)
            .await?;
        let previous_to = previous_reports
            .iter()
            .filter(|report| report.apparatus == apparatus)
            .map(|report| report.to_at_unix)
            .max();
        let from_at_unix = if let Some(previous_to) = previous_to {
            Some(previous_to)
        } else {
            self.astatka_initial_from_at(&order_id, apparatus).await?
        }
        .ok_or(ProductionMapError::OrderNotStarted)?;

        let to_at_unix = unix_seconds();
        if to_at_unix < from_at_unix {
            return Err(ProductionMapError::ProgressInputInvalid);
        }
        let created_at_unix = to_at_unix;
        let entropy = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let report = RezkaAstatkaReport {
            report_id: format!("rezka-astatka:{entropy}:{order_id}"),
            order_id: order_id.to_string(),
            apparatus: apparatus.to_string(),
            from_at_unix,
            to_at_unix,
            total_waste: total_waste.expect("validated rezka astatka metric"),
            rezka_bosma_waste,
            rezka_lamination_waste,
            rezka_edge_waste,
            finished_goods_meter,
            finished_goods_kg,
            bobina_kg,
            worker_role: actor.role.trim().to_string(),
            worker_ref: actor.ref_.trim().to_string(),
            worker_display_name: actor.display_name.trim().to_string(),
            description: description.trim().to_string(),
            created_at_unix,
        };
        let report = self.store.commit_rezka_astatka_report(
            request_id.to_string(), request_json, report, anchor.expect("validated session"), actor,
        ).await?;
        self.notify_live();
        Ok(report)
    }

    pub async fn rezka_astatka_snapshot(
        &self,
        apparatus: &str,
        order_id: &str,
        actor: &QueueActionActor,
        request_id: &str,
    ) -> Result<serde_json::Value, ProductionMapError> {
        let order_id = self.astatka_order_id(order_id.trim()).await?;
        if !request_id.trim().is_empty() {
            if let Some((_, report)) = self
                .store
                .rezka_astatka_commit_by_request_id(actor, request_id.trim())
                .await?
            {
                if report.order_id != order_id || report.apparatus != apparatus.trim() {
                    return Err(ProductionMapError::ProgressInputInvalid);
                }
                return Ok(
                    serde_json::json!({"ok": true, "request_result": {"ok": true, "report": report}}),
                );
            }
        }
        let session = self
            .astatka_execution_anchor(&order_id, apparatus.trim())
            .await?
            .ok_or(ProductionMapError::OrderNotStarted)?;
        Ok(
            serde_json::json!({"ok": true, "session_id": session.session_id,
            "stage_node_id": session.stage_node_id, "request_result": null}),
        )
    }

    pub(super) async fn astatka_order_id(&self, order_id: &str) -> Result<String, ProductionMapError> {
        self.store
            .maps()
            .await?
            .into_iter()
            .find(|map| map.id.trim().eq_ignore_ascii_case(order_id))
            .map(|map| map.id.trim().to_string())
            .ok_or(ProductionMapError::MapNotFound)
    }

    pub(super) async fn astatka_initial_from_at(
        &self,
        order_id: &str,
        apparatus: &str,
    ) -> Result<Option<i64>, ProductionMapError> {
        let session_start = self
            .store
            .order_run_sessions_for_order(order_id)
            .await?
            .into_iter()
            .filter(|session| session.apparatus == apparatus)
            .map(|session| session.started_at_unix)
            .filter(|value| *value > 0)
            .min();
        let order_ids = vec![order_id.to_string()];
        let log_start = self
            .store
            .queue_action_logs_for_orders(&order_ids)
            .await?
            .get(order_id)
            .into_iter()
            .flatten()
            .filter(|log| log.apparatus == apparatus && log.action == queue_state::ApparatusQueueAction::Start)
            .map(|log| log.created_at_unix)
            .filter(|value| *value > 0)
            .min();
        Ok(session_start.into_iter().chain(log_start).min())
    }
}
