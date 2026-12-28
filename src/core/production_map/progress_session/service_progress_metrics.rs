use super::*;
use crate::core::apparatus_standard::RuntimeApparatusConfiguration;
use crate::core::quantity::positive_erp_quantity;

#[derive(Clone, Copy, Default, serde::Serialize)]
pub(super) struct ProgressMetrics {
    pub(super) return_ink_kg: Option<f64>,
    pub(super) lamination_print_leftover_rolls: Option<f64>,
    pub(super) lamination_film_leftover_rolls: Option<f64>,
    pub(super) rezka_bosma_waste: Option<f64>,
    pub(super) rezka_lamination_waste: Option<f64>,
    pub(super) rezka_edge_waste: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waste_split: Option<crate::core::production_map::WasteSplit>,
    pub(super) total_waste: Option<f64>,
    pub(super) finished_goods_kg: Option<f64>,
    pub(super) bobina_kg: Option<f64>,
    pub(super) finished_goods_meter: Option<f64>,
    pub(super) diameter: Option<f64>,
}

impl ProgressMetrics {
    pub(super) fn reported_waste_kg(self) -> f64 {
        reported_waste_kg(
            self.total_waste,
            [self.rezka_bosma_waste, self.rezka_lamination_waste, self.rezka_edge_waste],
        )
    }

    pub(super) fn write_payload_fields(
        self,
        payload: &mut serde_json::Value,
        description: &str,
    ) {
        if !payload.is_object() {
            *payload = serde_json::json!({});
        }
        let fields = serde_json::to_value(self)
            .expect("progress metrics serialize")
            .as_object()
            .expect("progress metrics object")
            .clone();
        payload.as_object_mut().expect("progress payload").extend(fields);
        payload["total_waste_uom"] = serde_json::json!("kg");
        payload["description"] = serde_json::json!(description);
    }

    pub(super) fn write_event_fields(self, event: &mut OrderProgressEvent) {
        event.return_ink_kg = self.return_ink_kg;
        event.lamination_print_leftover_rolls = self.lamination_print_leftover_rolls;
        event.lamination_film_leftover_rolls = self.lamination_film_leftover_rolls;
        event.rezka_bosma_waste = self.rezka_bosma_waste;
        event.rezka_lamination_waste = self.rezka_lamination_waste;
        event.rezka_edge_waste = self.rezka_edge_waste;
        event.total_waste = self.total_waste;
        event.finished_goods_kg = self.finished_goods_kg;
        event.bobina_kg = self.bobina_kg;
        event.finished_goods_meter = self.finished_goods_meter;
        event.diameter = self.diameter;
    }
}

/// A reported total covers the category breakdown. Category-only Rezka reports
/// are also valid and contribute the sum of their measured parts.
pub(crate) fn reported_waste_kg(total: Option<f64>, categories: [Option<f64>; 3]) -> f64 {
    total.filter(|kg| *kg > 0.0).unwrap_or_else(|| {
        categories.into_iter().flatten().filter(|kg| *kg > 0.0).sum()
    })
}

pub(super) fn validated_progress_metrics(
    canonical: &RuntimeApparatusConfiguration,
    action: queue_state::ApparatusQueueAction,
    progress: &QueueProgressInput,
    rezka_total_waste_only_completion: bool,
) -> Result<ProgressMetrics, ProductionMapError> {
    let is_complete = action == queue_state::ApparatusQueueAction::Complete;
    let is_rezka_completion = matches!(
        action,
        queue_state::ApparatusQueueAction::Complete
            | queue_state::ApparatusQueueAction::RollComplete
    );
    let rezka_gross_qty = if apparatus::is_rezka_apparatus(canonical) {
        valid_optional_progress_qty(progress.gross_qty.or(progress.finished_goods_kg))?
    } else {
        None
    };
    let is_rezka = apparatus::is_rezka_apparatus(canonical);
    let is_laminatsiya = apparatus::uses_lamination_workflow(canonical);
    let is_pechat = pechat::is_pechat_apparatus(canonical);
    let is_flexo_lak = crate::core::production_map::flexo_lak::is_lak_workflow(canonical);
    if is_flexo_lak && progress.lamination_film_leftover_rolls.is_some_and(|v| v != 0.0) {
        return Err(ProductionMapError::ProgressInputInvalid);
    }
    let allow_partial_station_completion =
        (is_laminatsiya || is_rezka) && is_complete && progress.allow_partial_station_completion;
    if let Some(split) = progress.waste_split {
        split.validate(canonical, progress.total_waste)?;
        if !is_complete || allow_partial_station_completion {
            return Err(ProductionMapError::ProgressInputInvalid);
        }
    }
    let metrics = ProgressMetrics {
        waste_split: progress.waste_split,
        return_ink_kg: if is_complete {
            valid_optional_progress_qty(progress.return_ink_kg)?
        } else {
            None
        },
        lamination_print_leftover_rolls: if is_complete && !allow_partial_station_completion {
            if is_flexo_lak || (is_laminatsiya && progress.lamination_layer_dispositions_attached) {
                valid_non_negative_optional_progress_qty(progress.lamination_print_leftover_rolls)?
            } else {
                valid_optional_progress_qty(progress.lamination_print_leftover_rolls)?
            }
        } else {
            None
        },
        lamination_film_leftover_rolls: if is_complete && !allow_partial_station_completion && !is_flexo_lak {
            if is_laminatsiya && progress.lamination_layer_dispositions_attached {
                valid_non_negative_optional_progress_qty(progress.lamination_film_leftover_rolls)?
            } else {
                valid_optional_progress_qty(progress.lamination_film_leftover_rolls)?
            }
        } else {
            None
        },
        rezka_bosma_waste: if is_rezka_completion
            && !allow_partial_station_completion
            && !rezka_total_waste_only_completion
        {
            valid_optional_progress_qty(progress.rezka_bosma_waste)?
        } else {
            None
        },
        rezka_lamination_waste: if is_rezka_completion
            && !allow_partial_station_completion
            && !rezka_total_waste_only_completion
        {
            valid_optional_progress_qty(progress.rezka_lamination_waste)?
        } else {
            None
        },
        rezka_edge_waste: if is_rezka_completion
            && !allow_partial_station_completion
            && !rezka_total_waste_only_completion
        {
            valid_optional_progress_qty(progress.rezka_edge_waste)?
        } else {
            None
        },
        total_waste: if (is_rezka && !is_rezka_completion)
            || ((is_laminatsiya || is_pechat) && (!is_complete || allow_partial_station_completion))
        {
            None
        } else {
            if is_flexo_lak || rezka_total_waste_only_completion
                || (is_laminatsiya && progress.lamination_layer_dispositions_attached)
            {
                valid_non_negative_optional_progress_qty(progress.total_waste)?
            } else {
                valid_optional_progress_qty(progress.total_waste)?
            }
        },
        finished_goods_kg: if is_rezka {
            valid_optional_progress_qty(progress.finished_goods_kg.or(progress.gross_qty))?
        } else {
            valid_optional_progress_qty(progress.finished_goods_kg)?
        },
        bobina_kg: valid_optional_progress_qty(progress.bobina_kg)?,
        finished_goods_meter: if is_rezka {
            valid_optional_progress_qty(progress.finished_goods_meter.or(progress.produced_qty))?
        } else {
            valid_optional_progress_qty(progress.finished_goods_meter)?
        },
        diameter: if is_rezka {
            valid_optional_progress_qty(progress.diameter)?
        } else {
            None
        },
    };
    validate_progress_metrics(
        canonical,
        action,
        progress,
        rezka_gross_qty,
        metrics,
        progress.returned_paint_report_attached,
        allow_partial_station_completion,
        rezka_total_waste_only_completion,
    )?;
    Ok(metrics)
}

pub(super) fn validated_laminatsiya_worker_handoff_metrics(
    canonical: &RuntimeApparatusConfiguration,
    progress: &QueueProgressInput,
) -> Result<ProgressMetrics, ProductionMapError> {
    if !apparatus::uses_lamination_workflow(canonical) {
        return Err(ProductionMapError::ProgressInputInvalid);
    }
    if let Some(split) = progress.waste_split {
        split.validate(canonical, progress.total_waste)?;
    }
    let metrics = ProgressMetrics {
        waste_split: progress.waste_split,
        return_ink_kg: None,
        lamination_print_leftover_rolls: valid_non_negative_optional_progress_qty(
            progress.lamination_print_leftover_rolls,
        )?,
        lamination_film_leftover_rolls: valid_non_negative_optional_progress_qty(
            progress.lamination_film_leftover_rolls,
        )?,
        rezka_bosma_waste: None,
        rezka_lamination_waste: None,
        rezka_edge_waste: None,
        total_waste: valid_non_negative_optional_progress_qty(progress.total_waste)?,
        finished_goods_kg: None,
        bobina_kg: valid_optional_progress_qty(progress.bobina_kg)?,
        finished_goods_meter: None,
        diameter: None,
    };
    let is_flexo_lak = crate::core::production_map::flexo_lak::is_lak_workflow(canonical);
    if is_flexo_lak && metrics.lamination_film_leftover_rolls.is_some_and(|v| v != 0.0) {
        return Err(ProductionMapError::ProgressInputInvalid);
    }
    if metrics.lamination_print_leftover_rolls.is_none()
        || (!is_flexo_lak && metrics.lamination_film_leftover_rolls.is_none())
        || (metrics.total_waste.is_none() && metrics.waste_split.is_none())
    {
        return Err(ProductionMapError::LaminatsiyaCompletionMetricsRequired);
    }
    Ok(metrics)
}

pub(super) fn validated_laminatsiya_removed_roll_metrics(
    canonical: &RuntimeApparatusConfiguration,
    progress: &QueueProgressInput,
) -> Result<ProgressMetrics, ProductionMapError> {
    if !apparatus::uses_lamination_workflow(canonical) {
        return Err(ProductionMapError::ProgressInputInvalid);
    }
    let finished_goods_meter =
        valid_optional_progress_qty(progress.finished_goods_meter.or(progress.produced_qty))?;
    let finished_goods_kg =
        valid_optional_progress_qty(progress.finished_goods_kg.or(progress.gross_qty))?;
    if finished_goods_meter.is_none() || finished_goods_kg.is_none() {
        return Err(ProductionMapError::LaminatsiyaCompletionMetricsRequired);
    }
    Ok(ProgressMetrics {
        return_ink_kg: None,
        lamination_print_leftover_rolls: None,
        lamination_film_leftover_rolls: None,
        rezka_bosma_waste: None,
        rezka_lamination_waste: None,
        rezka_edge_waste: None,
        waste_split: None,
        total_waste: None,
        finished_goods_kg,
        bobina_kg: valid_optional_progress_qty(progress.bobina_kg)?,
        finished_goods_meter,
        diameter: None,
    })
}

#[allow(clippy::too_many_arguments)]
fn validate_progress_metrics(
    canonical: &RuntimeApparatusConfiguration,
    action: queue_state::ApparatusQueueAction,
    progress: &QueueProgressInput,
    rezka_gross_qty: Option<f64>,
    metrics: ProgressMetrics,
    returned_paint_report_attached: bool,
    allow_partial_station_completion: bool,
    rezka_total_waste_only_completion: bool,
) -> Result<(), ProductionMapError> {
    let is_complete = action == queue_state::ApparatusQueueAction::Complete;
    let is_rezka = apparatus::is_rezka_apparatus(canonical);
    if is_rezka {
        crate::core::production_map::paddon_weights::validate_bobina_weight(
            rezka_gross_qty,
            metrics.bobina_kg,
        )?;
    }
    if is_complete
        && pechat::is_pechat_apparatus(canonical)
        && !bosma_completion_metrics_are_complete(
            metrics.return_ink_kg.is_some() || returned_paint_report_attached,
            metrics.total_waste.is_some() || metrics.waste_split.is_some(),
            metrics.finished_goods_kg,
            metrics.finished_goods_meter,
        )
    {
        return Err(ProductionMapError::BosmaCompletionMetricsRequired);
    }
    if is_complete
        && apparatus::uses_lamination_workflow(canonical)
        && !allow_partial_station_completion
        && !laminatsiya_completion_metrics_are_complete(
            metrics.lamination_print_leftover_rolls,
            metrics.lamination_film_leftover_rolls,
            metrics.total_waste.is_some() || metrics.waste_split.is_some(),
            metrics.finished_goods_kg,
            metrics.finished_goods_meter,
        )
    {
        return Err(ProductionMapError::LaminatsiyaCompletionMetricsRequired);
    }
    if is_complete
        && apparatus::uses_lamination_workflow(canonical)
        && allow_partial_station_completion
        && (metrics.finished_goods_kg.is_none() || metrics.finished_goods_meter.is_none())
    {
        return Err(ProductionMapError::LaminatsiyaCompletionMetricsRequired);
    }
    let missing_rezka_waste = is_complete
        && !allow_partial_station_completion
        && if rezka_total_waste_only_completion {
            metrics.total_waste.is_none()
        } else {
            !rezka_progress_metrics_are_complete(
                metrics.total_waste,
                metrics.rezka_bosma_waste,
                metrics.rezka_lamination_waste,
                metrics.rezka_edge_waste,
            )
        };
    let missing_rezka_quantity = !rezka_quantity_metrics_are_complete(
        progress.produced_qty,
        rezka_gross_qty,
        metrics.finished_goods_kg,
        metrics.finished_goods_meter,
    );
    let missing_rezka_diameter = is_rezka && metrics.diameter.is_none();
    if is_rezka && (missing_rezka_waste || missing_rezka_quantity || missing_rezka_diameter) {
        return Err(ProductionMapError::RezkaProgressMetricsRequired);
    }
    Ok(())
}

fn valid_optional_progress_qty(value: Option<f64>) -> Result<Option<f64>, ProductionMapError> {
    match value {
        Some(value) => positive_erp_quantity(value)
            .map(Some)
            .ok_or(ProductionMapError::ProgressInputInvalid),
        None => Ok(None),
    }
}

fn valid_non_negative_optional_progress_qty(
    value: Option<f64>,
) -> Result<Option<f64>, ProductionMapError> {
    match value {
        Some(value) if value.is_finite() && value >= 0.0 => Ok(Some(value)),
        Some(_) => Err(ProductionMapError::ProgressInputInvalid),
        None => Ok(None),
    }
}

pub(crate) fn bosma_completion_metrics_are_complete(
    has_return_ink_or_report: bool,
    has_waste: bool,
    finished_goods_kg: Option<f64>,
    finished_goods_meter: Option<f64>,
) -> bool {
    has_return_ink_or_report
        && has_waste
        && finished_goods_kg.is_some()
        && finished_goods_meter.is_some()
}

pub(crate) fn laminatsiya_completion_metrics_are_complete(
    lamination_print_leftover_rolls: Option<f64>,
    lamination_film_leftover_rolls: Option<f64>,
    has_waste: bool,
    finished_goods_kg: Option<f64>,
    finished_goods_meter: Option<f64>,
) -> bool {
    (lamination_print_leftover_rolls.is_some() || lamination_film_leftover_rolls.is_some())
        && has_waste
        && finished_goods_kg.is_some()
        && finished_goods_meter.is_some()
}

fn rezka_progress_metrics_are_complete(
    total_waste: Option<f64>,
    rezka_bosma_waste: Option<f64>,
    rezka_lamination_waste: Option<f64>,
    rezka_edge_waste: Option<f64>,
) -> bool {
    total_waste.is_some()
        || rezka_bosma_waste.is_some()
        || rezka_lamination_waste.is_some()
        || rezka_edge_waste.is_some()
}

fn rezka_quantity_metrics_are_complete(
    produced_qty: Option<f64>,
    gross_qty: Option<f64>,
    finished_goods_kg: Option<f64>,
    finished_goods_meter: Option<f64>,
) -> bool {
    (produced_qty.is_some() || finished_goods_meter.is_some())
        && (gross_qty.is_some() || finished_goods_kg.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::apparatus_standard::test_support::{
        TestApparatusSpec, runtime_configuration,
    };

    fn rezka_pause_progress(diameter: Option<f64>) -> QueueProgressInput {
        QueueProgressInput {
            produced_qty: Some(10.0),
            gross_qty: Some(11.0),
            diameter,
            ..QueueProgressInput::default()
        }
    }

    fn rezka_canonical() -> RuntimeApparatusConfiguration {
        runtime_configuration(TestApparatusSpec::cut(
            "apparatus:default:asset-010",
            "Renamed rezka",
        ))
    }

    #[test]
    fn rezka_pause_requires_positive_finite_diameter() {
        let canonical = rezka_canonical();
        let valid = validated_progress_metrics(
            &canonical,
            queue_state::ApparatusQueueAction::Pause,
            &rezka_pause_progress(Some(45.5)),
            false,
        )
        .expect("positive finite diameter");
        assert_eq!(valid.diameter, Some(45.5));

        for diameter in [Some(0.0), Some(-1.0), Some(f64::NAN), Some(f64::INFINITY)] {
            assert!(matches!(
                validated_progress_metrics(
                    &canonical,
                    queue_state::ApparatusQueueAction::Pause,
                    &rezka_pause_progress(diameter),
                    false,
                ),
                Err(ProductionMapError::ProgressInputInvalid)
            ));
        }
        assert!(matches!(
            validated_progress_metrics(
                &canonical,
                queue_state::ApparatusQueueAction::Pause,
                &rezka_pause_progress(None),
                false,
            ),
            Err(ProductionMapError::RezkaProgressMetricsRequired)
        ));
    }

    #[test]
    fn rezka_output_rejects_bobina_above_effective_gross() {
        let canonical = rezka_canonical();
        let mut input = rezka_pause_progress(Some(45.5));
        input.gross_qty = Some(55.0);
        input.finished_goods_kg = Some(40.0);
        for bobina in [None, Some(0.808), Some(55.0), Some(55.0000002)] {
            input.bobina_kg = bobina;
            assert!(validated_progress_metrics(&canonical,
                queue_state::ApparatusQueueAction::Pause, &input, false).is_ok());
        }
        for bobina in [808.0, 55.000001] {
            input.bobina_kg = Some(bobina);
            assert!(matches!(validated_progress_metrics(&canonical,
                queue_state::ApparatusQueueAction::Pause, &input, false),
                Err(ProductionMapError::BobinaExceedsGross)));
        }
        input.gross_qty = None;
        input.bobina_kg = Some(41.0);
        assert!(matches!(validated_progress_metrics(&canonical,
            queue_state::ApparatusQueueAction::Pause, &input, false),
            Err(ProductionMapError::BobinaExceedsGross)));
    }
}
