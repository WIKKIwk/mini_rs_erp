//! A cut consumes the scanned inputs as a group. A splice has no measured split
//! between its sources, so never give each child the full weight of both rolls.
use super::*;
use crate::core::quantity::{erp_quantity_from_units, erp_quantity_to_units};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Only an operator-approved snapshot of this exact input group may be closed.
/// Changing or returning an input makes the approval stale.
pub(crate) fn closed_group<'a>(
    payload: &'a Value,
    session_id: &str,
    parent: &str,
) -> Option<&'a Value> {
    let approval = payload.get("_closed_wip_group")?;
    (approval["reason"] == "legacy_overrun"
        && approval["session_id"] == session_id
        && approval["last_input"] == parent
        && approval["lineage"] == payload["input_lineage"]
        && payload["input_lineage"].as_array().is_some_and(|v| !v.is_empty()))
    .then_some(approval)
}

pub(crate) struct Balance {
    pub(crate) sources: BTreeSet<String>,
    inputs: BTreeMap<String, i64>,
    outputs: BTreeMap<String, (i64, bool)>,
    frames: usize,
    meters: bool,
    requested: i128,
    require_input: bool,
}

fn net(gross: Option<f64>, tare: Option<f64>) -> Option<i64> {
    let gross = erp_quantity_to_units(gross?)?;
    let tare = erp_quantity_to_units(tare.unwrap_or_default())?;
    (gross > 0 && tare >= 0 && gross >= tare).then_some(gross - tare)
}

pub(super) fn batch_net(batch: &OrderProgressBatch) -> Option<i64> {
    let (gross, measured) = paddon_weights::product_weights(batch, None);
    // Older rolls can carry only one measured kg field, without separate tare.
    if gross.is_none() && batch.uom.eq_ignore_ascii_case("kg") {
        return net(Some(batch.produced_qty), batch.bobina_kg);
    }
    if batch.bobina_kg.is_none() {
        gross
    } else {
        measured
    }
}

pub(super) fn opening_net(batch: &OpeningWipBatch) -> Option<i64> {
    let kg = batch.finished_goods_kg.or_else(|| {
        if batch.uom.eq_ignore_ascii_case("kg") {
            batch.quantity
        } else {
            None
        }
    });
    net(kg, batch.bobina_kg)
}

fn length(batch: &OrderProgressBatch) -> Option<i64> {
    erp_quantity_to_units(batch.finished_goods_meter.or_else(|| {
        batch
            .uom
            .eq_ignore_ascii_case("m")
            .then_some(batch.produced_qty)
    })?)
    .filter(|n| *n > 0)
}

impl Balance {
    fn measure(&self, batch: &OrderProgressBatch) -> Option<i64> {
        if self.meters {
            length(batch)
        } else {
            batch_net(batch)
        }
    }

    fn new(
        payload: &Value,
        parent: &str,
        frames: usize,
    ) -> Result<Option<Self>, ProductionMapError> {
        let mut sources: BTreeSet<_> = order_run_input_links_from_payload(payload)
            .map_err(|_| ProductionMapError::ProgressInputInvalid)?
            .into_iter()
            .map(|link| link.input_batch_id)
            .collect();
        // Keep each physical splice group independent after switching the input.
        for group in payload["wip_previous_inputs"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let links = order_run_input_links_from_payload(group)
                .map_err(|_| ProductionMapError::ProgressInputInvalid)?;
            if links.iter().any(|link| link.input_batch_id == parent) {
                sources = links.into_iter().map(|l| l.input_batch_id).collect();
                break;
            }
        }
        if !parent.is_empty() {
            sources.insert(parent.to_owned());
        }
        Ok((!sources.is_empty()).then_some(Self {
            sources,
            inputs: BTreeMap::new(),
            outputs: BTreeMap::new(),
            frames,
            meters: false,
            requested: 0,
            require_input: false,
        }))
    }

    pub(crate) fn for_write(
        write: &QueueActionProgressWrite,
    ) -> Result<Option<Self>, ProductionMapError> {
        let (Some(session), Some(event)) = (&write.session, &write.progress_event) else {
            return Ok(None);
        };
        let meters = write
            .progress_batches
            .iter()
            .any(|b| b.payload_json["lamination_output"] == true);
        let count = match event.payload_json["rezka_output_count"].as_u64() {
            Some(n) => n,
            None if meters => 0,
            None => return Ok(None),
        };
        let frames = if matches!(
            event.action,
            queue_state::ApparatusQueueAction::Pause
                | queue_state::ApparatusQueueAction::DetachRoll
        ) {
            count as usize
        } else {
            0
        };
        let parent = session.payload_json["input_progress_batch_id"]
            .as_str()
            .unwrap_or_default();
        let Some(mut balance) = Self::new(&session.payload_json, parent, frames)? else {
            return Ok(None);
        };
        balance.meters = meters;
        for batch in &write.progress_batches {
            balance.add_output(batch)?;
        }
        Ok(Some(balance))
    }

    pub(crate) fn increased(current: &OrderProgressBatch, corrected: &OrderProgressBatch) -> bool {
        !current.parent_batch_id.is_empty()
            && ((current.payload_json["rezka_output_kind"].is_string()
                && batch_net(corrected) > batch_net(current))
                || (current.payload_json["lamination_output"] == true
                    && length(corrected) > length(current)))
    }

    pub(crate) fn for_move(write: &MoveWipWrite) -> Result<Self, ProductionMapError> {
        let mut balance = Self::for_correction(&write.session.payload_json, &write.output)?;
        balance.require_input = true;
        Ok(balance)
    }

    pub(crate) fn for_correction(
        payload: &Value,
        corrected: &OrderProgressBatch,
    ) -> Result<Self, ProductionMapError> {
        let mut balance = Self::new(payload, &corrected.parent_batch_id, 0)?
            .ok_or(ProductionMapError::ProgressInputInvalid)?;
        balance.meters = corrected.payload_json["lamination_output"] == true;
        balance.add_output(corrected)?;
        Ok(balance)
    }

    fn add_output(&mut self, batch: &OrderProgressBatch) -> Result<(), ProductionMapError> {
        let kg = self.measure(batch).ok_or(if self.meters {
            ProductionMapError::ProgressInputInvalid
        } else {
            ProductionMapError::RezkaProgressMetricsRequired
        })?;
        self.requested += i128::from(kg);
        self.outputs.insert(
            batch.batch_id.clone(),
            (
                kg,
                batch.wip_status != OrderProgressBatchWipStatus::Peremotka,
            ),
        );
        Ok(())
    }

    pub(crate) fn existing(&mut self, batch: &OrderProgressBatch) {
        if self.sources.contains(&batch.batch_id) {
            if let Some(kg) = self.measure(batch) {
                self.inputs.insert(batch.batch_id.clone(), kg);
            }
        } else if self.sources.contains(&batch.parent_batch_id)
            && (batch.payload_json["rezka_output_kind"].is_string()
                || (self.meters
                    && !batch.is_layer_remainder()
                    && batch.action.records_progress_output()))
            && let Some(kg) = self.measure(batch)
        {
            self.outputs.entry(batch.batch_id.clone()).or_insert((
                kg,
                batch.wip_status != OrderProgressBatchWipStatus::Peremotka,
            ));
        }
    }

    pub(crate) fn opening(&mut self, batch: &OpeningWipBatch) {
        if self.sources.contains(&batch.batch_id) {
            let value = if self.meters {
                batch
                    .finished_goods_meter
                    .or_else(|| {
                        if batch.uom.eq_ignore_ascii_case("m") {
                            batch.quantity
                        } else {
                            None
                        }
                    })
                    .and_then(erp_quantity_to_units)
                    .filter(|n| *n > 0)
            } else {
                opening_net(batch)
            };
            if let Some(weight) = value {
                self.inputs.insert(batch.batch_id.clone(), weight);
            }
        }
    }

    pub(crate) fn check(self, order: &str) -> Result<Option<Value>, ProductionMapError> {
        let exempt = std::env::var("MINI_ERP_REZKA_NET_LIMIT_EXEMPT_ORDER_ID").ok();
        self.check_with_exemption(order, exempt.as_deref())
    }

    fn check_with_exemption(
        self,
        order: &str,
        exempt: Option<&str>,
    ) -> Result<Option<Value>, ProductionMapError> {
        // Meter-only historical inputs have no trustworthy kg limit.
        if self.inputs.len() != self.sources.len() {
            if self.require_input {
                return Err(ProductionMapError::WipMoveDenied);
            }
            return Ok(None);
        }
        // An explicit server-side exception only skips the kg cap and forecast.
        // The meter limit and mandatory WIP source checks still apply.
        if !self.meters && !order.is_empty() && exempt == Some(order) {
            return Ok(None);
        }
        let input: i128 = self.inputs.values().map(|&n| i128::from(n)).sum();
        let mut remaining = input;
        let mut measured = 0i128;
        let mut rolls = 0i128;
        for (kg, healthy) in self.outputs.into_values() {
            remaining -= i128::from(kg);
            if healthy {
                measured += i128::from(kg);
                rolls += 1;
            }
        }
        if remaining < 0 {
            return Err(ProductionMapError::WipOutputLimit {
                meters: self.meters,
                input,
                used: input - remaining - self.requested,
                requested: self.requested,
            });
        }
        let estimate = measured * self.frames as i128;
        if rolls == 0 || remaining * rolls >= estimate {
            return Ok(None);
        }
        let kg = |units: i128| erp_quantity_from_units(i64::try_from(units).unwrap_or(i64::MAX));
        Ok(Some(json!({
            "remaining_kg": kg(remaining),
            "next_kg": kg((estimate + rolls / 2) / rolls),
            "frame_count": self.frames,
        })))
    }
}

#[cfg(any(test, feature = "verification"))]
impl Balance {
    pub(crate) fn check_memory(
        mut self,
        order: &str,
        batches: &BTreeMap<String, OrderProgressBatch>,
        opening: &BTreeMap<String, OpeningWipRecord>,
    ) -> Result<Option<Value>, ProductionMapError> {
        for batch in batches.values().filter(|b| b.order_id == order) {
            self.existing(batch);
        }
        for batch in opening
            .values()
            .flat_map(|r| &r.batches)
            .filter(|b| b.order_id == order)
        {
            self.opening(batch);
        }
        self.check(order)
    }
}

#[cfg(test)]
mod exemption_tests {
    use super::*;

    fn balance(meters: bool) -> Balance {
        Balance {
            sources: BTreeSet::from(["input".into()]),
            inputs: BTreeMap::from([("input".into(), 10_000_000)]),
            outputs: BTreeMap::from([("roll".into(), (11_000_000, true))]),
            frames: 1,
            meters,
            requested: 11_000_000,
            require_input: false,
        }
    }

    #[test]
    fn only_exact_rezka_order_ignores_the_net_limit() {
        let order = "zakaz-0767";
        let exempt = Some(order);
        assert_eq!(balance(false).check_with_exemption(order, exempt).unwrap(), None);
        for (id, setting, meters) in [
            (order, None, false),
            ("zakaz-0766", exempt, false),
            (order, exempt, true),
            ("", Some(""), false),
        ] {
            assert!(matches!(
                balance(meters).check_with_exemption(id, setting),
                Err(ProductionMapError::WipOutputLimit { .. })
            ));
        }
        let mut missing = balance(false);
        missing.require_input = true;
        missing.inputs.clear();
        assert!(matches!(
            missing.check_with_exemption(order, exempt),
            Err(ProductionMapError::WipMoveDenied)
        ));
    }
}
