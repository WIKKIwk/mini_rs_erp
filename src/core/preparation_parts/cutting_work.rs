use super::PreparationError;
use crate::core::quantity::positive_erp_quantity;
use crate::core::raw_material_split::{decimal_text, guided::{GuidedRoll, LaneOverrun, RezkaLane, RezkaSetup}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const EPS: f64 = 1e-7;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingPlanRequest {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub manual_cut: bool,
    pub request_id: String,
    pub material_id: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mixed_materials: bool,
    pub micron: u32,
    pub width_mm: f64,
    pub parent_metres: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll_limit_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warehouse: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula_variant_id: Option<String>,
    pub orders: Vec<CuttingOrderInput>,
    #[serde(default)]
    pub variants: Vec<CuttingVariantInput>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lane_order: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingOrderInput {
    pub order_id: String,
    pub lanes: u32,
    pub width_mm: f64,
    pub metres: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingVariantInput {
    /// One order-free stock lane. Its metres are the target, not the overrun.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hadavoy: bool,
    pub order_id: Option<String>,
    /// Zero-based occurrence within this order. Absent on legacy uniform tails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lane_index: Option<u32>,
    pub lanes: u32,
    pub width_mm: f64,
    pub metres_per_lane: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct CuttingPlan {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lane_order: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub manual_cut: bool,
    pub material_id: String,
    pub material_name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mixed_materials: bool,
    pub micron: u32,
    pub width_mm: f64,
    pub parent_metres: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll_limit_m: Option<f64>,
    pub extra_width_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warehouse: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preparation_formula: Option<Value>,
    pub orders: Vec<CuttingPlanOrder>,
    pub variants: Vec<CuttingVariantInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guided_roll: Option<GuidedRoll>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct CuttingPlanOrder {
    pub order_id: String,
    pub code: String,
    pub title: String,
    #[serde(flatten)]
    pub dimensions: CuttingPlanDimensions,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct CuttingPlanDimensions {
    pub lanes: u32,
    pub width_mm: f64,
    pub metres: f64,
}

pub(crate) struct CuttingCandidate {
    pub code: String,
    pub title: String,
    pub width_mm: f64,
    pub metres: f64,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= EPS
}

pub(crate) fn valid_request_id(input: &str) -> bool {
    (8..=128).contains(&input.len())
        && input
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

impl CuttingPlanRequest {
    pub(crate) fn validate(&self) -> Result<(), PreparationError> {
        if !valid_request_id(&self.request_id)
            || self.material_id.is_empty()
            || self.material_id.len() > 256
            || self.micron == 0
            || !positive(self.width_mm)
            || !positive(self.parent_metres)
            || self.orders.is_empty()
            || self.orders.len() > 200
            || self.variants.len() > 200
            || self.lane_order.len() > 100
        {
            return Err(PreparationError::Invalid("Bichim ma’lumotlari noto‘g‘ri"));
        }
        if self
            .formula_variant_id
            .as_ref()
            .is_some_and(|id| id.is_empty() || id.len() > 160 || id.trim() != id)
        {
            return Err(PreparationError::Invalid("Shnek formulasi noto‘g‘ri"));
        }
        let mut order_ids = BTreeSet::new();
        if self.orders.iter().any(|order| {
            !order.order_id.starts_with("zakaz-")
                || order.order_id.len() > 256
                || !order_ids.insert(&order.order_id)
                || order.lanes == 0
                || !positive(order.metres)
                || !positive(order.width_mm)
        }) || self.variants.iter().any(|variant| {
            variant.lanes == 0 || !positive(variant.width_mm) || !positive(variant.metres_per_lane)
        }) {
            return Err(PreparationError::Invalid("Bichim kadrlari noto‘g‘ri"));
        }
        Ok(())
    }

    pub(crate) fn resolve(
        &self,
        material_name: String,
        candidates: &BTreeMap<String, CuttingCandidate>,
        settings: &Value,
        previous_layout: Option<&GuidedRoll>,
    ) -> Result<CuttingPlan, PreparationError> {
        let changed = || PreparationError::Conflict("Bichim o‘zgargan. Qayta hisoblang.");
        let (min, max, extra, budget) = limits(settings, self.micron)?;
        let roll_limit_m = super::apparatus_settings::roll_limit(settings, self.micron);
        // New clients send zero for an explicitly unlimited micron. Older clients omit it.
        if self.roll_limit_m.is_some_and(|seen| seen != roll_limit_m.unwrap_or_default()) {
            return Err(changed());
        }
        let mut width = extra;
        let mut variant_total = 0.0;
        let mut conversions = BTreeMap::<&str, (BTreeSet<Option<u32>>, f64)>::new();
        for variant in &self.variants {
            if variant.hadavoy {
                if variant.order_id.is_some() || variant.lane_index.is_some() || variant.lanes != 1
                    || positive_erp_quantity(variant.width_mm).is_none()
                    || positive_erp_quantity(variant.metres_per_lane).is_none()
                    || variant.metres_per_lane > self.parent_metres + EPS
                {
                    return Err(PreparationError::Invalid("Hadavoy kadr o‘lchamlari noto‘g‘ri"));
                }
                width += variant.width_mm;
                variant_total += (self.parent_metres - variant.metres_per_lane).max(0.);
                continue;
            }
            // A manual order tail describes part of an existing physical roll.
            if !self.manual_cut || variant.order_id.is_none() {
                variant_total += variant.metres_per_lane * f64::from(variant.lanes);
            }
            if let Some(id) = &variant.order_id {
                let order = self
                    .orders
                    .iter()
                    .find(|order| &order.order_id == id)
                    .ok_or_else(changed)?;
                let (indices, tail) = conversions.entry(id.as_str()).or_default();
                let valid_lanes = match variant.lane_index {
                    Some(i) => i < order.lanes && order.lanes <= 100
                        && variant.lanes == 1 && !indices.contains(&None),
                    None => variant.lanes == order.lanes && indices.is_empty(),
                };
                if !same(variant.width_mm, order.width_mm) || !valid_lanes
                    || !positive(variant.metres_per_lane) || variant.metres_per_lane >= self.parent_metres
                    || !indices.insert(variant.lane_index)
                {
                    return Err(changed());
                }
                *tail += variant.metres_per_lane * f64::from(variant.lanes);
            } else {
                if variant.lane_index.is_some() || !same(variant.metres_per_lane, self.parent_metres)
                    || !candidates
                        .values()
                        .any(|order| same(order.width_mm, variant.width_mm))
                {
                    return Err(changed());
                }
                width += variant.width_mm * f64::from(variant.lanes);
            }
        }
        if variant_total > budget + EPS {
            return Err(changed());
        }

        let mut orders = Vec::with_capacity(self.orders.len());
        for input in &self.orders {
            let candidate = candidates.get(&input.order_id).ok_or_else(changed)?;
            let tail = conversions.get(input.order_id.as_str()).map_or(0., |(_, total)| *total);
            let expected = self.parent_metres * f64::from(input.lanes) - tail;
            if !same(input.width_mm, candidate.width_mm)
                || expected > candidate.metres + EPS
                || !same(expected, input.metres)
            {
                return Err(changed());
            }
            width += candidate.width_mm * f64::from(input.lanes);
            orders.push(CuttingPlanOrder {
                order_id: input.order_id.clone(),
                code: candidate.code.clone(),
                title: candidate.title.clone(),
                dimensions: CuttingPlanDimensions {
                    lanes: input.lanes,
                    width_mm: candidate.width_mm,
                    metres: input.metres,
                },
            });
        }
        if width < min - EPS || width > max + EPS || !same(width, self.width_mm) {
            return Err(changed());
        }
        // A longer feed is justified only by a physical lane reaching its end.
        if (self.manual_cut || self.variants.iter().any(|v| v.hadavoy))
            && !self.variants.iter().any(|v| v.order_id.is_none() && same(v.metres_per_lane, self.parent_metres))
            && self.orders.iter().all(|order| {
                conversions.get(order.order_id.as_str()).is_some_and(|(indices, _)| {
                    indices.contains(&None) || indices.len() == order.lanes as usize
                })
            })
        {
            return Err(changed());
        }
        let guided_roll = self.guided_roll(settings, &orders, extra, previous_layout)?;
        Ok(CuttingPlan {
            lane_order: self.lane_order.clone(),
            manual_cut: self.manual_cut,
            material_id: self.material_id.clone(),
            material_name,
            mixed_materials: self.mixed_materials,
            micron: self.micron,
            width_mm: self.width_mm,
            parent_metres: self.parent_metres,
            roll_limit_m,
            warehouse: None,
            extra_width_mm: extra,
            preparation_formula: None,
            orders,
            variants: self.variants.clone(),
            guided_roll,
        })
    }

    fn guided_roll(
        &self,
        settings: &Value,
        orders: &[CuttingPlanOrder],
        extra: f64,
        previous_layout: Option<&GuidedRoll>,
    ) -> Result<Option<GuidedRoll>, PreparationError> {
        if !self.lane_order.is_empty() {
            let ids: Vec<_> = self.lane_order.iter().map(String::as_str).collect();
            if settings["rezka_apparatus_enabled"] != true {
                lane_permutation(orders, &self.variants, &ids)?;
                return Ok(None);
            }
            return guided_roll_for_order(rezka_setup(settings)?, orders, &self.variants,
                &ids, extra, self.width_mm).map(Some);
        }
        if settings["rezka_apparatus_enabled"] != true || !needs_rezka(orders, &self.variants) {
            return Ok(None);
        }
        automatic_guided_roll(rezka_setup(settings)?, orders, &self.variants, extra,
            self.width_mm, previous_layout)
    }
}

pub(crate) fn needs_rezka(orders: &[CuttingPlanOrder], variants: &[CuttingVariantInput]) -> bool {
    (variants.is_empty() || variants.iter().any(|v| v.order_id.is_some() || v.hadavoy))
        && lane_count(orders, variants) >= 2
}

fn lane_count(orders: &[CuttingPlanOrder], variants: &[CuttingVariantInput]) -> u64 {
    orders.iter().map(|o| u64::from(o.dimensions.lanes)).sum::<u64>()
        + variants.iter().filter(|v| v.order_id.is_none()).map(|v| u64::from(v.lanes)).sum::<u64>()
}

pub(crate) fn automatic_guided_roll(
    setup: RezkaSetup,
    orders: &[CuttingPlanOrder],
    variants: &[CuttingVariantInput],
    extra: f64,
    width: f64,
    previous_layout: Option<&GuidedRoll>,
) -> Result<Option<GuidedRoll>, PreparationError> {
    if !needs_rezka(orders, variants) {
        return Ok(None);
    }
    let count = lane_count(orders, variants);
    if count > 100 {
        return Err(PreparationError::Invalid("Rezka sxemasida ko‘pi bilan 100 ta kadr bo‘lishi mumkin"));
    }
    let mut remaining: BTreeMap<_, _> = orders
        .iter()
        .map(|order| (order.order_id.as_str(), order.dimensions.lanes))
        .collect();
    let mut lane_order = Vec::with_capacity(count as usize);
    // Keep the existing layout of a pending job while retaining its surviving lanes.
    if let Some(previous) = previous_layout {
        for lane in &previous.lanes {
            if let Some(left) = remaining.get_mut(lane.order_id.as_str())
                && *left > 0
            {
                lane_order.push(lane.order_id.as_str());
                *left -= 1;
            }
        }
    }
    for order in orders {
        lane_order.extend(std::iter::repeat_n(
            order.order_id.as_str(),
            remaining[order.order_id.as_str()] as usize,
        ));
    }
    guided_roll_for_order(setup, orders, variants, &lane_order, extra, width).map(Some)
}

pub(crate) fn build_guided_roll(
    settings: &Value,
    orders: &[CuttingPlanOrder],
    variants: &[CuttingVariantInput],
    lane_order: &[String],
    extra: f64,
    width: f64,
) -> Result<GuidedRoll, PreparationError> {
    if settings["rezka_apparatus_enabled"] != true || !needs_rezka(orders, variants) {
        return Err(PreparationError::Invalid(
            "Rezka uchun apparat va kamida ikkita kadr kerak",
        ));
    }
    let lane_order: Vec<_> = lane_order.iter().map(String::as_str).collect();
    guided_roll_for_order(rezka_setup(settings)?, orders, variants, &lane_order, extra, width)
}

fn rezka_setup(settings: &Value) -> Result<RezkaSetup, PreparationError> {
    let mut setup: RezkaSetup = serde_json::from_value(settings["rezka_setup"].clone())
        .map_err(|_| PreparationError::Invalid("Katta va Kichik Rezka apparatlarini sozlang"))?;
    setup.use_preparation_apparatus();
    Ok(setup)
}

// Repeated order IDs consume their indexed lanes from left to right. @N is
// the zero-based physical stock lane, independent of the number of order tails.
fn lane_permutation(
    orders: &[CuttingPlanOrder],
    variants: &[CuttingVariantInput],
    lane_order: &[&str],
) -> Result<Vec<usize>, PreparationError> {
    let count = lane_count(orders, variants);
    if !(2..=100).contains(&count) {
        return Err(PreparationError::Invalid("Rezka sxemasida 2–100 ta kadr bo‘lishi kerak"));
    }
    let invalid = || PreparationError::Invalid("Kadrlar tartibi bichimdagi buyurtma va sonlarga mos emas");
    let mut keys = Vec::with_capacity(count as usize);
    for order in orders {
        keys.extend(std::iter::repeat_n(order.order_id.clone(), order.dimensions.lanes as usize));
    }
    let stock = count as usize - keys.len();
    keys.extend((0..stock).map(|i| format!("@{i}")));
    let mut available: Vec<_> = keys.into_iter().enumerate().collect();
    let mut indices = Vec::with_capacity(count as usize);
    for &id in lane_order {
        let i = available.iter().position(|(_, key)| key == id).ok_or_else(invalid)?;
        indices.push(available.remove(i).0);
    }
    // Older clients sent order lanes only, followed implicitly by all stock.
    if !available.is_empty() && (available.len() != stock || available.iter().any(|(_, key)| !key.starts_with('@'))) {
        return Err(invalid());
    }
    indices.extend(available.into_iter().map(|(i, _)| i));
    Ok(indices)
}

pub(crate) fn guided_roll_for_order(
    setup: RezkaSetup,
    orders: &[CuttingPlanOrder],
    variants: &[CuttingVariantInput],
    lane_order: &[&str],
    extra: f64,
    width: f64,
) -> Result<GuidedRoll, PreparationError> {
    let positions = lane_permutation(orders, variants, lane_order)?;
    let mut lanes = Vec::with_capacity(positions.len());
    let invalid =
        || PreparationError::Invalid("Kadrlar tartibi bichimdagi buyurtma va sonlarga mos emas");
    let parent_metres = |order: &CuttingPlanOrder| {
        let tail = variants.iter().filter(|v| v.order_id.as_ref() == Some(&order.order_id))
            .map(|v| v.metres_per_lane * f64::from(v.lanes)).sum::<f64>();
        (order.dimensions.metres + tail) / f64::from(order.dimensions.lanes)
    };
    let parent = parent_metres(orders.first().ok_or_else(invalid)?);
    for (order, index) in orders.iter().flat_map(|order|
        (0..order.dimensions.lanes).map(move |index| (order, index)))
    {
        let width = crate::core::quantity::erp_quantity_to_units(order.dimensions.width_mm)
            .filter(|n| *n > 0)
            .ok_or_else(invalid)?;
        lanes.push(RezkaLane {
            order_id: order.order_id.clone(),
            astatka: variants.iter().find(|v| v.order_id.as_ref() == Some(&order.order_id)
                && v.lane_index.is_none_or(|i| i == index))
                .map(|v| {
                    let after = parent - v.metres_per_lane;
                    Ok::<_, PreparationError>(LaneOverrun {
                        after_m: decimal_text(crate::core::quantity::erp_quantity_to_units(after).ok_or_else(invalid)?),
                        metres: decimal_text(crate::core::quantity::erp_quantity_to_units(v.metres_per_lane).ok_or_else(invalid)?),
                    })
                }).transpose()?,
            code: order.code.clone(),
            width_mm: decimal_text(width),
        });
    }
    // A filler is a real lane, unlike the excess tail of an existing order lane.
    for (index, v) in variants.iter().enumerate().filter(|(_, v)| v.order_id.is_none()) {
        let width = crate::core::quantity::erp_quantity_to_units(v.width_mm).ok_or_else(invalid)?;
        lanes.extend(std::iter::repeat_n(RezkaLane {
            order_id: String::new(),
            code: if v.hadavoy { "Hadavoy".into() } else { format!("Variant {}", index + 1) },
            width_mm: decimal_text(width),
            astatka: if v.hadavoy {
                let units = |m| crate::core::quantity::erp_quantity_to_units(m).ok_or_else(invalid);
                LaneOverrun::segment(units(v.metres_per_lane)?, 0, units(parent)?)
            } else {
                None
            },
        }, v.lanes as usize));
    }
    let maximum_trim = crate::core::quantity::erp_quantity_to_units(extra).unwrap_or_default();
    let raw_width = crate::core::quantity::erp_quantity_to_units(width).ok_or_else(invalid)?;
    let roll = GuidedRoll {
        setup,
        lanes: positions.into_iter().map(|i| lanes[i].clone()).collect(),
        max_trim_mm: decimal_text(maximum_trim),
    };
    roll.cut(&decimal_text(raw_width))
        .map_err(|error| match error {
            crate::core::raw_material_split::SplitError::Invalid(message) => {
                PreparationError::Invalid(message)
            }
            _ => invalid(),
        })?;
    Ok(roll)
}

fn limits(settings: &Value, micron: u32) -> Result<(f64, f64, f64, f64), PreparationError> {
    use super::apparatus_settings::apparatus_widths_mm;
    let (min, max) = apparatus_widths_mm(settings)
        .ok_or(PreparationError::Conflict("Apparat enini sozlang."))?;
    let micron = f64::from(micron);
    let extra = settings["width_rules"]
        .as_array()
        .into_iter()
        .flatten()
        .find_map(|rule| {
            let low = rule["from_micron"].as_f64()?;
            let high = rule["to_micron"].as_f64()?;
            (low <= micron && micron <= high)
                .then(|| rule["extra_mm"].as_f64())
                .flatten()
        })
        .unwrap_or_default();
    Ok((
        min,
        max,
        extra,
        settings["variant_limit_m"].as_f64().unwrap_or_default(),
    ))
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CuttingAction {
    Start,
    Pause,
    Resume,
    Remainder,
    DetachRoll,
    Complete,
}

impl CuttingAction {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Pause => "pause",
            Self::Resume => "resume",
            Self::Remainder => "remainder",
            Self::DetachRoll => "detach_roll",
            Self::Complete => "complete",
        }
    }

    pub(crate) fn next(self, status: &str) -> Option<&'static str> {
        match (self, status) {
            (Self::Start, "pending") | (Self::Resume, "paused") => Some("in_progress"),
            (Self::Pause, "in_progress") => Some("paused"),
            (Self::Remainder, "in_progress") => Some("in_progress"),
            (Self::Remainder, "paused") => Some("paused"),
            (Self::DetachRoll, "in_progress" | "paused") => Some("paused"),
            (Self::Complete, "in_progress" | "paused") => Some("completed"),
            _ => None,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingCommand {
    pub request_id: String,
    pub revision: i64,
    pub action: CuttingAction,
    pub remainder_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remainder_order_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bluetooth_printer: Option<CuttingBluetoothPrinter>,
    #[serde(default)]
    pub rolls: Vec<CuttingActualRoll>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingBluetoothPrinter {
    pub printer: String,
    pub print_mode: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingActualRoll {
    // An explicit destination identifies a measured, order-sized output.
    pub order_id: Option<String>,
    pub variant_index: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_mm: Option<f64>,
    pub metres: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kg: Option<f64>,
}

impl CuttingCommand {
    pub(crate) fn validate_for_plan(
        &self, has_detached_rolls: bool, plan: &CuttingPlan,
    ) -> Result<(), PreparationError> {
        self.validate(has_detached_rolls)?;
        if self.remainder_m.is_some_and(|m| m > 0.) {
            if !plan.orders.iter().any(|o| Some(&o.order_id) == self.remainder_order_id.as_ref()) {
                return Err(PreparationError::Invalid("Astatka uchun shu bichimdagi buyurtmani tanlang"));
            }
        } else if self.remainder_order_id.is_some() {
            return Err(PreparationError::Invalid("Astatka metraji kiritilmagan"));
        }
        if let Some(limit) = plan.roll_limit_m
            && self.rolls.iter().any(|roll| roll.metres > limit)
        {
            return Err(PreparationError::Invalid("Rulon metraji mikron uchun belgilangan chegaradan oshdi"));
        }
        Ok(())
    }

    pub(crate) fn validate(&self, has_detached_rolls: bool) -> Result<(), PreparationError> {
        let invalid = PreparationError::Invalid("Bichim hisoboti noto‘g‘ri");
        if !valid_request_id(&self.request_id)
            || self.revision < 0
            || self.note.chars().count() > 1000
            || self.rolls.len() > 500
            || self.bluetooth_printer.as_ref().is_some_and(|device| {
                self.rolls.len() != 1 || device.printer != "xp-p323b" || device.print_mode != "label"
            })
            || self.warehouse_id.as_ref().is_some_and(|id| {
                id.trim().is_empty() || self.rolls.is_empty()
            })
        {
            return Err(invalid);
        }
        match self.action {
            CuttingAction::Remainder | CuttingAction::Complete => {
                let remainder = self.remainder_m.ok_or(PreparationError::Invalid(
                    "Astatkani kiriting. Qolmagan bo‘lsa 0 yozing.",
                ))?;
                if !remainder.is_finite()
                    || remainder < 0.0
                    || (self.action == CuttingAction::Remainder
                        && (remainder == 0.0 || !self.rolls.is_empty()))
                    || (self.action == CuttingAction::Complete
                        && !has_detached_rolls
                        && self.rolls.is_empty()
                        && self.note.trim().is_empty())
                {
                    return Err(invalid);
                }
            }
            CuttingAction::DetachRoll => {
                if self.remainder_m.is_some() || self.rolls.is_empty() {
                    return Err(invalid);
                }
            }
            _ if self.remainder_m.is_some() || !self.rolls.is_empty() || !self.note.is_empty() => {
                return Err(invalid);
            }
            _ => {}
        }
        for roll in &self.rolls {
            if roll.variant_index.is_some() || roll.order_id.as_ref().is_some_and(|id| !id.starts_with("zakaz-") || id.len() > 256) {
                return Err(PreparationError::Invalid(
                    "Rulon buyurtmasi yoki varianti noto‘g‘ri",
                ));
            }
            if roll.width_mm.and_then(positive_erp_quantity).is_none() {
                return Err(PreparationError::Invalid(
                    "Har bir keng rulonning enini mm da kiriting",
                ));
            }
            if positive_erp_quantity(roll.metres).is_none() {
                return Err(invalid);
            }
            if roll.kg.and_then(positive_erp_quantity)
                .is_none_or(|kg| kg < crate::core::gscale::MIN_BATCH_QTY_KG)
            {
                return Err(PreparationError::Invalid(
                    "Har bir rulonning sof kg qiymatini kiriting",
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{CuttingCandidate, CuttingCommand, CuttingPlanRequest, PreparationError};
    use serde_json::{Value, json};
    use std::collections::BTreeMap;

    #[test]
    fn hadavoy_is_unassigned_stock_with_its_own_width_and_cutoff() {
        let settings = json!({
            "mouth_width_min_m":1.0, "mouth_width_max_m":2.5, "variant_limit_m":2000,
            "rezka_apparatus_enabled":true,
            "rezka_setup":{"small":{"max_width_mm":1600},"large":{"max_width_mm":2500}}
        });
        let candidates = BTreeMap::from([("zakaz-a".into(), CuttingCandidate {
            code:"A".into(), title:String::new(), width_mm:800., metres:5000.,
        })]);
        let mut input = json!({
            "request_id":"hadavoy-1","material_id":"film","micron":50,
            "width_mm":1350,"parent_metres":5000,
            "orders":[{"order_id":"zakaz-a","width_mm":800,"lanes":1,"metres":5000}],
            "variants":[{"hadavoy":true,"width_mm":550,"lanes":1,"metres_per_lane":3000}]
        });
        let resolve = |value: &Value| {
            let request: CuttingPlanRequest = serde_json::from_value(value.clone()).unwrap();
            request.validate()?;
            request.resolve("Film".into(), &candidates, &settings, None)
        };
        let plan = resolve(&input).unwrap();
        assert_eq!(plan.orders.len(), 1);
        let layout = plan.guided_roll.unwrap();
        let cut = layout.cut("1350").unwrap().unwrap();
        assert_eq!(cut.outputs[0].order_id, Some("zakaz-a"));
        assert_eq!(cut.outputs[1].order_id, None);
        let stock = layout.child(cut.outputs[1].lanes);
        assert_eq!(stock.actual_astatka().unwrap()["metres"], "2000.000000");
        assert!(stock.segment(0, 3_000_000_000).unwrap().actual_astatka().is_none());

        input["lane_order"] = json!(["@0", "zakaz-a"]);
        let moved = resolve(&input).unwrap();
        assert_eq!(moved.lane_order, ["@0", "zakaz-a"]);
        let layout = moved.guided_roll.unwrap();
        assert_eq!(layout.lanes[0].code, "Hadavoy");
        assert_eq!(layout.lanes[0].astatka.as_ref().unwrap().metres, "2000.000000");
        assert_eq!(layout.lanes[1].order_id, "zakaz-a");
        for invalid in [json!(["@1", "zakaz-a"]), json!(["@0", "@0"]), json!(["zakaz-a", "zakaz-a"])] {
            input["lane_order"] = invalid;
            assert!(resolve(&input).is_err());
        }
        input.as_object_mut().unwrap().remove("lane_order");

        input["variants"][0]["metres_per_lane"] = json!(5000);
        assert!(resolve(&input).unwrap().guided_roll.is_some());
        input["variants"][0]["hadavoy"] = json!(false);
        assert!(resolve(&input).is_err()); // Legacy fillers still require a catalog width.
        input["variants"][0]["hadavoy"] = json!(true);
        for bad in [0, 2999, 5001] {
            input["variants"][0]["metres_per_lane"] = json!(bad);
            assert!(resolve(&input).is_err());
        }
        input["variants"][0]["metres_per_lane"] = json!(7000);
        input["parent_metres"] = json!(7000);
        input["variants"].as_array_mut().unwrap().push(json!({
            "order_id":"zakaz-a","width_mm":800,"lanes":1,"metres_per_lane":2000
        }));
        let plan = resolve(&input).unwrap();
        assert_eq!(plan.orders[0].dimensions.metres, 5000.);
        assert_eq!(plan.guided_roll.unwrap().lanes[0].astatka.as_ref().unwrap().after_m, "5000.000000");
        input["variants"][0]["metres_per_lane"] = json!(6999);
        assert!(resolve(&input).is_err());
        input["variants"][0]["metres_per_lane"] = json!(7000);
        input["variants"][1]["hadavoy"] = json!(true);
        assert!(resolve(&input).is_err());
    }

    #[test]
    fn physical_roll_limit_is_frozen_per_job_and_checked_per_output() {
        let mut settings = json!({"mouth_width_min_m":1.0,"mouth_width_max_m":2.5});
        let candidates = BTreeMap::from([("zakaz-1".into(), CuttingCandidate {
            code:"1".into(), title:String::new(), width_mm:2100.0, metres:30000.0,
        })]);
        let request: CuttingPlanRequest = serde_json::from_value(json!({
            "request_id":"roll-limit", "material_id":"film", "micron":30,
            "width_mm":2100, "parent_metres":30000, "roll_limit_m":12000,
            "orders":[{"order_id":"zakaz-1","width_mm":2100,"lanes":1,"metres":30000}]
        })).unwrap();
        let resolve = |settings: &Value| request.resolve("Film".into(), &candidates, settings, None);
        let plan = resolve(&settings).unwrap();
        assert_eq!(plan.parent_metres, 30000.0);
        assert_eq!(plan.roll_limit_m, Some(12000.0));
        settings["roll_limits"] = json!([]);
        assert!(matches!(resolve(&settings), Err(PreparationError::Conflict(_))));
        let mut command: CuttingCommand = serde_json::from_value(json!({
            "request_id":"detach-roll", "revision":1, "action":"detach_roll",
            "rolls":[{"width_mm":2100,"metres":12000,"kg":123},{"width_mm":2100,"metres":6000,"kg":60}]
        })).unwrap();
        assert!(command.validate_for_plan(false, &plan).is_ok());
        command.rolls[1].metres = 12001.0;
        assert!(command.validate_for_plan(false, &plan).is_err());
        let mut legacy = json!(plan);
        legacy.as_object_mut().unwrap().remove("roll_limit_m");
        assert!(command.validate_for_plan(false, &serde_json::from_value(legacy).unwrap()).is_ok());
    }

    #[test]
    fn rezka_layout_is_saved_without_lane_confirmation_and_selects_the_machine() {
        let settings = json!({
            "mouth_width_min_m": 1.0, "mouth_width_max_m": 2.52,
            "rezka_apparatus_enabled": true,
            "rezka_setup": {"small":{"max_width_mm":1600}, "large":{"max_width_mm":2500}}
        });
        let plan = |widths: &[u32], enabled: bool| {
            let mut orders = Vec::new();
            let mut candidates = BTreeMap::new();
            for (i, &width_mm) in widths.iter().enumerate() {
                let id = format!("zakaz-{i}");
                orders.push(json!({"order_id":id,"width_mm":width_mm,"lanes":1,"metres":100}));
                candidates.insert(id.clone(), CuttingCandidate {
                    code: id, title: String::new(), width_mm: f64::from(width_mm), metres: 100.0,
                });
            }
            let request: CuttingPlanRequest = serde_json::from_value(json!({
                "request_id":"auto-rezka", "material_id":"film", "micron":20,
                "width_mm":widths.iter().sum::<u32>(), "parent_metres":100, "orders":orders
            })).unwrap();
            let mut settings = settings.clone();
            settings["rezka_apparatus_enabled"] = json!(enabled);
            request.validate().unwrap();
            request.resolve("Film".into(), &candidates, &settings, None)
        };

        let small = plan(&[700, 900], true).unwrap().guided_roll.unwrap();
        let cut = small.cut("1600").unwrap().unwrap();
        assert_eq!(cut.stage, "small");
        assert_eq!(cut.cut_positions_mm, ["700.000000"]);

        let large = plan(&[600, 700, 400, 800], true).unwrap().guided_roll.unwrap();
        let cut = large.cut("2500").unwrap().unwrap();
        assert_eq!(cut.stage, "large");
        assert_eq!(cut.cut_positions_mm, ["1300.000000"]);
        assert_eq!(large.child(cut.outputs[0].lanes).cut("1300").unwrap().unwrap().stage, "small");
        assert!(matches!(plan(&[1020, 750, 750], true),
            Err(PreparationError::Invalid("Rulon Katta Rezkaning kirish enidan oshadi"))));
        assert!(plan(&[700, 900], false).unwrap().guided_roll.is_none());
    }

    #[test]
    fn manual_cut_keeps_order_tails_out_of_the_filler_budget() {
        let settings = json!({
            "mouth_width_min_m":2.2, "mouth_width_max_m":2.53, "variant_limit_m":0,
            "rezka_apparatus_enabled":true,
            "rezka_setup":{"small":{"max_width_mm":1600},"large":{"max_width_mm":2530}}
        });
        let candidates = [("zakaz-a",7500.),("zakaz-b",5000.),("zakaz-c",2500.)].into_iter()
            .map(|(id,metres)| (id.to_owned(), CuttingCandidate {
                code:id.into(), title:id.into(), width_mm:775., metres,
            })).collect();
        let mut r: CuttingPlanRequest = serde_json::from_value(json!({
            "request_id":"manual-1","material_id":"film","micron":65,
            "manual_cut":true,"width_mm":2325,"parent_metres":7500,
            "orders":[{"order_id":"zakaz-a","width_mm":775,"lanes":1,"metres":7500},
                      {"order_id":"zakaz-b","width_mm":775,"lanes":1,"metres":5000},
                      {"order_id":"zakaz-c","width_mm":775,"lanes":1,"metres":2500}],
            "variants":[{"order_id":"zakaz-b","width_mm":775,"lanes":1,"metres_per_lane":2500},
                        {"order_id":"zakaz-c","width_mm":775,"lanes":1,"metres_per_lane":5000}]
        })).unwrap();
        let resolve = |r: &CuttingPlanRequest| r.resolve("Film".into(), &candidates, &settings, None);
        r.validate().unwrap();
        let plan = resolve(&r).unwrap();
        assert!(plan.manual_cut);
        let layout = plan.guided_roll.unwrap();
        assert_eq!(layout.lanes.iter().filter(|lane| lane.astatka.is_some()).count(), 2);
        r.manual_cut = false;
        assert!(resolve(&r).is_err());
        r.manual_cut = true;
        r.orders[2].metres = 2501.;
        assert!(resolve(&r).is_err());
        r.orders.pop();
        r.variants.pop();
        r.variants.push(super::CuttingVariantInput { hadavoy:false, order_id:None,
            lane_index:None, lanes:1, width_mm:775., metres_per_lane:7500. });
        assert!(resolve(&r).is_err());
    }

    #[test]
    fn manual_rolls_keep_each_order_tail_on_its_physical_lane() {
        let settings = json!({
            "mouth_width_min_m":2.2, "mouth_width_max_m":2.53, "variant_limit_m":0,
            "roll_limits":[{"micron":12,"max_metres":5000}],
            "rezka_apparatus_enabled":true,
            "rezka_setup":{"small":{"max_width_mm":1600},"large":{"max_width_mm":2530}}
        });
        let candidates = [("zakaz-a",14000.),("zakaz-b",20000.)].into_iter()
            .map(|(id,metres)| (id.to_owned(), CuttingCandidate {
                code:id.into(), title:id.into(), width_mm:1200., metres,
            })).collect();
        let r: CuttingPlanRequest = serde_json::from_value(json!({
            "request_id":"manual-2","material_id":"film","manual_cut":true,"micron":12,
            "width_mm":2400,"parent_metres":20000,"roll_limit_m":5000,
            "orders":[{"order_id":"zakaz-a","width_mm":1200,"lanes":1,"metres":14000},
                      {"order_id":"zakaz-b","width_mm":1200,"lanes":1,"metres":20000}],
            "variants":[{"order_id":"zakaz-a","width_mm":1200,"lanes":1,"metres_per_lane":6000}]
        })).unwrap();
        r.validate().unwrap();
        let plan = r.resolve("Film".into(), &candidates, &settings, None).unwrap();
        assert_eq!(plan.roll_limit_m, Some(5000.));
        let layout = plan.guided_roll.unwrap();
        for (n, expected) in [None,None,Some("1000.000000"),Some("5000.000000")].into_iter().enumerate() {
            let roll = layout.clone().segment(n as i64 * 5_000_000_000, 5_000_000_000).unwrap();
            let cut = roll.direct("2400").unwrap().unwrap();
            assert_eq!(cut.outputs.len(), 2);
            for out in cut.outputs {
                let actual = roll.child(out.lanes).actual_astatka();
                if out.order_id == Some("zakaz-a") {
                    assert_eq!(actual, expected.map(|metres| json!({
                        "order_id":"zakaz-a","code":"zakaz-a","metres":metres
                    })));
                } else {
                    assert!(actual.is_none());
                }
            }
        }
    }

    #[test]
    fn individual_lane_tails_follow_order_occurrences_and_respect_demand_and_budget() {
        let settings = json!({
            "mouth_width_min_m":2.2, "mouth_width_max_m":2.53, "variant_limit_m":5500,
            "rezka_apparatus_enabled":true,
            "rezka_setup":{"small":{"max_width_mm":1600},"large":{"max_width_mm":2530}}
        });
        let candidates = BTreeMap::from([("zakaz-0270".into(), CuttingCandidate {
            code:"0270".into(), title:"Film".into(), width_mm:600., metres:14500.,
        })]);
        let request = json!({
            "request_id":"lane-test","material_id":"film","micron":55,
            "width_mm":2400,"parent_metres":5000,
            "orders":[{"order_id":"zakaz-0270","width_mm":600,"lanes":4,"metres":14500}],
            "variants":[
                {"order_id":"zakaz-0270","width_mm":600,"lanes":1,"lane_index":3,"metres_per_lane":1834},
                {"order_id":"zakaz-0270","width_mm":600,"lanes":1,"lane_index":1,"metres_per_lane":1833},
                {"order_id":"zakaz-0270","width_mm":600,"lanes":1,"lane_index":2,"metres_per_lane":1833}
            ]
        });
        let resolve = |data, config: &serde_json::Value| {
            let r: CuttingPlanRequest = serde_json::from_value(data).unwrap();
            r.validate()?;
            r.resolve("Film".into(), &candidates, config, None)
        };
        let plan = resolve(request.clone(), &settings).unwrap();
        let layout = plan.guided_roll.unwrap();
        assert!(layout.lanes[0].astatka.is_none());
        assert_eq!(layout.lanes[1].astatka.as_ref().unwrap().after_m, "3167.000000");
        assert_eq!(layout.lanes[3].astatka.as_ref().unwrap().after_m, "3166.000000");
        let end = layout.segment(3_166_000_000, 1_834_000_000).unwrap();
        assert_eq!(end.lanes[1].astatka.as_ref().unwrap().after_m, "1.000000");
        assert_eq!(end.lanes[3].astatka.as_ref().unwrap().after_m, "0.000000");
        for index in [1, 4] {
            let mut invalid = request.clone();
            invalid["variants"][0]["lane_index"] = json!(index);
            assert!(resolve(invalid, &settings).is_err());
        }
        let mut over = request.clone();
        over["variants"][0]["metres_per_lane"] = json!(1833);
        over["orders"][0]["metres"] = json!(14501);
        assert!(resolve(over, &settings).is_err());
        let mut limited = settings.clone();
        limited["variant_limit_m"] = json!(5499);
        assert!(resolve(request, &limited).is_err());
    }

    #[test]
    fn order_overrun_keeps_the_same_lanes_and_allows_both_rezka_stages() {
        let settings = json!({
            "mouth_width_min_m":1.0, "mouth_width_max_m":2.52, "variant_limit_m":10000,
            "rezka_apparatus_enabled":true,
            "rezka_setup":{"small":{"max_width_mm":1600},"large":{"max_width_mm":2520}}
        });
        let mut candidates = BTreeMap::new();
        for (id, metres) in [("zakaz-a",10000.), ("zakaz-b",20000.)] {
            candidates.insert(id.into(), CuttingCandidate {
                code:id.into(), title:id.into(), width_mm:600., metres,
            });
        }
        let mut request: CuttingPlanRequest = serde_json::from_value(json!({
            "request_id":"order-excess", "material_id":"film", "micron":20,
            "width_mm":2400, "parent_metres":10000,
            "orders":[{"order_id":"zakaz-a","width_mm":600,"lanes":2,"metres":10000},
                      {"order_id":"zakaz-b","width_mm":600,"lanes":2,"metres":20000}],
            "variants":[{"order_id":"zakaz-a","lanes":2,"width_mm":600,"metres_per_lane":5000}]
        })).unwrap();
        let resolve = |r: &CuttingPlanRequest| r.resolve("Film".into(), &candidates, &settings, None);
        let plan = resolve(&request).unwrap();
        let mut report: CuttingCommand = serde_json::from_value(json!({
            "request_id":"astatka-1","action":"remainder","revision":1,"remainder_m":20
        })).unwrap();
        assert!(report.validate_for_plan(false, &plan).is_err());
        report.remainder_order_id = Some("zakaz-foreign".into());
        assert!(report.validate_for_plan(false, &plan).is_err());
        report.remainder_order_id = Some("zakaz-a".into());
        report.validate_for_plan(false, &plan).unwrap();
        let layout = plan.guided_roll.expect("astatka needs a rezka layout");
        assert_eq!(layout.lanes.len(), 4);
        let large = layout.cut("2400").unwrap().unwrap();
        assert_eq!(large.stage, "large");
        let child = layout.child(large.outputs[0].lanes);
        assert_eq!(child.cut("1200").unwrap().unwrap().stage, "small");
        assert_eq!(layout.direct("2400").unwrap().unwrap().outputs.len(), 4);
        request.lane_order = ["zakaz-b","zakaz-a","zakaz-a","zakaz-b"].map(String::from).to_vec();
        assert_eq!(resolve(&request).unwrap().guided_roll.unwrap().lanes[0].order_id, "zakaz-b");
        let mut mixed = request.clone();
        mixed.orders[0].lanes = 1;
        mixed.orders[0].metres = 5000.;
        mixed.lane_order.clear();
        mixed.variants[0].lanes = 1;
        mixed.variants.push(super::CuttingVariantInput { hadavoy: false, order_id: None, lane_index: None, lanes: 1, width_mm: 600., metres_per_lane: 10000. });
        let mut higher_limit = settings.clone();
        higher_limit["variant_limit_m"] = json!(15000);
        let mixed = mixed.resolve("Film".into(), &candidates, &higher_limit, None).unwrap().guided_roll.unwrap();
        let outputs = mixed.direct("2400").unwrap().unwrap().outputs;
        assert_eq!(outputs.len(), 4);
        assert!(outputs[3].order_id.is_none() && outputs[3].lanes[0].astatka.is_none());
        request.variants[0].metres_per_lane += 1.;
        assert!(resolve(&request).is_err());
    }

    #[test]
    fn bluetooth_print_requires_one_roll_and_supported_printer() {
        let roll = json!({"width_mm": 2520, "metres": 4750, "kg": 230.5});
        let mut payload = json!({
            "request_id": "print-roll",
            "revision": 1,
            "action": "detach_roll",
            "rolls": [roll.clone()],
        });
        let command: CuttingCommand = serde_json::from_value(payload.clone()).unwrap();
        assert!(command.validate(false).is_ok());
        assert!(serde_json::to_value(command).unwrap().get("bluetooth_printer").is_none());

        payload["bluetooth_printer"] = json!({"printer": "xp-p323b", "print_mode": "label"});
        let validate = |value| {
            serde_json::from_value::<CuttingCommand>(value).unwrap().validate(false)
        };
        assert!(validate(payload.clone()).is_ok());

        let mut unsupported = payload.clone();
        unsupported["bluetooth_printer"]["print_mode"] = json!("rfid");
        assert!(validate(unsupported).is_err());
        payload["rolls"] = json!([roll.clone(), roll]);
        assert!(validate(payload.clone()).is_err());
        payload["rolls"] = json!([]);
        assert!(validate(payload).is_err());
    }

    #[test]
    fn roll_reports_require_measurements_and_valid_order_ids() {
        for action in ["detach_roll", "complete"] {
            let mut payload = json!({
                "request_id": "wide-roll",
                "revision": 1,
                "action": action,
                "rolls": [{"width_mm": 2510.0, "metres": 4750.0, "kg": 230.5}],
            });
            if action == "complete" {
                payload["remainder_m"] = json!(0);
            }
            let validate = |value| {
                serde_json::from_value::<CuttingCommand>(value).unwrap().validate(false)
            };
            assert!(validate(payload.clone()).is_ok());

            let mut invalid = payload.clone();
            for width in [Value::Null, json!(0), json!(-1)] {
                invalid["rolls"][0]["width_mm"] = width;
                assert!(validate(invalid.clone()).is_err());
            }
            let mut ordered = payload.clone();
            ordered["rolls"][0]["order_id"] = json!("zakaz-1");
            assert!(validate(ordered).is_ok());
            for (field, value) in [("order_id", json!("order-1")), ("variant_index", json!(0))] {
                let mut invalid = payload.clone();
                invalid["rolls"][0][field] = value;
                assert!(validate(invalid).is_err());
            }
        }
    }
}
