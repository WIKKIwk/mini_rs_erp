use super::PreparationError;
use crate::core::production_map::ApparatusQueuePolicy;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(super) fn apparatus_widths_mm(settings: &Value) -> Option<(f64, f64)> {
    let min = settings["mouth_width_min_m"].as_f64()?;
    let max = settings["mouth_width_max_m"].as_f64()?;
    if min <= 0.0 || max < min {
        return None;
    }
    // Match the mobile planner's interpretation of legacy millimetre inputs.
    Some(if min >= 1000.0 {
        (min, max)
    } else {
        (min * 1000.0, max * 1000.0)
    })
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RollLimit {
    micron: u32,
    max_metres: f64,
}

// Only an absent table inherits the factory defaults. An empty table is intentional.
const DEFAULT_ROLL_LIMITS: &[(u32, u32)] = &[
    (20, 18000), (23, 15000), (25, 12300), (30, 12000), (35, 9000),
    (40, 6200), (45, 6200), (50, 6000), (55, 6000), (60, 6000), (70, 3000),
];

pub(crate) fn default_roll_limits() -> Value {
    Value::Array(DEFAULT_ROLL_LIMITS.iter().map(|&(micron, metres)| {
        serde_json::json!({"micron":micron, "max_metres":metres})
    }).collect())
}

pub(super) fn roll_limit(settings: &Value, micron: u32) -> Option<f64> {
    match settings.get("roll_limits") {
        Some(table) => table.as_array()?.iter()
            .find(|row| row["micron"] == micron)?["max_metres"].as_f64(),
        None => DEFAULT_ROLL_LIMITS.iter()
            .find_map(|&(m, limit)| (m == micron).then_some(f64::from(limit))),
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PreparationApparatusSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    mouth_width_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mouth_width_min_m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mouth_width_max_m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    worker_required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    variant_limit_m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    roll_limits: Option<Vec<RollLimit>>,
    width_rules: Vec<WidthRule>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct WidthRule {
    from_micron: f64,
    to_micron: f64,
    extra_mm: f64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PreparationApparatusSettingsPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_policy: Option<QueuePolicyChange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worker_required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpp_apparatus_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rezka_apparatus_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rezka_diameter_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metalayzer_machine: Option<crate::core::raw_material_split::machines::Machine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rezka_machine: Option<crate::core::raw_material_split::machines::Machine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rezka_setup: Option<crate::core::raw_material_split::guided::RezkaSetup>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QueuePolicyChange {
    pub apparatus_id: String,
    pub expected: ApparatusQueuePolicy,
    pub policy: ApparatusQueuePolicy,
}

// Preserve the operating mode of machines configured before this setting existed.
pub(crate) fn queue_policy(settings: &Value, id: &str) -> ApparatusQueuePolicy {
    settings["queue_policies"][id].as_str().and_then(ApparatusQueuePolicy::parse)
        .unwrap_or(if id == "preparation" {
            ApparatusQueuePolicy::StrictSequence
        } else {
            ApparatusQueuePolicy::FreePick
        })
}

impl PreparationApparatusSettings {
    pub(crate) fn validate_and_normalize(&mut self) -> Result<(), PreparationError> {
        if self
            .variant_limit_m
            .is_some_and(|limit| !limit.is_finite() || limit < 0.0)
        {
            return Err(PreparationError::Invalid(
                "Variant metraji limiti 0 yoki musbat son bo‘lishi kerak",
            ));
        }
        if let Some(rows) = &mut self.roll_limits {
            rows.sort_unstable_by_key(|row| row.micron);
            if rows.iter().any(|row| row.micron == 0
                || crate::core::quantity::positive_erp_quantity(row.max_metres).is_none())
                || rows.windows(2).any(|pair| pair[0].micron == pair[1].micron)
            {
                return Err(PreparationError::Invalid(
                    "Har bir mikron uchun bitta musbat maksimal metraj kiriting",
                ));
            }
        }
        match (self.mouth_width_min_m, self.mouth_width_max_m) {
            (Some(min), Some(max))
                if min.is_finite() && min > 0.0 && max >= min && (max * 1000.0).is_finite() =>
            {
                // Old clients display a single width. Show them the upper limit.
                self.mouth_width_mm = Some(max * 1000.0);
            }
            (None, None)
                if self
                    .mouth_width_mm
                    .is_some_and(|width| width.is_finite() && width > 0.0) => {}
            _ => {
                return Err(PreparationError::Invalid(
                    "Apparat og‘zi uchun metrdagi musbat en oralig‘ini kiriting",
                ));
            }
        }
        for rule in &self.width_rules {
            if !rule.from_micron.is_finite()
                || !rule.to_micron.is_finite()
                || rule.from_micron <= 0.0
                || rule.to_micron < rule.from_micron
                || !rule.extra_mm.is_finite()
                || rule.extra_mm < 0.0
            {
                return Err(PreparationError::Invalid(
                    "Mikron oralig‘i yoki qo‘shimcha en noto‘g‘ri",
                ));
            }
        }
        let mut rules: Vec<_> = self.width_rules.iter().collect();
        rules.sort_unstable_by(|a, b| a.from_micron.total_cmp(&b.from_micron));
        if rules
            .windows(2)
            .any(|pair| pair[0].to_micron >= pair[1].from_micron)
        {
            return Err(PreparationError::Invalid(
                "Mikron oraliqlari bir-birini qoplamasligi kerak",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::PreparationApparatusSettings;
    use serde_json::json;

    #[test]
    fn roll_limits_are_exact_unique_and_can_be_cleared() {
        let mut data = json!({"mouth_width_mm": 2200, "width_rules": []});
        assert_eq!(super::roll_limit(&data, 30), Some(12000.0));
        assert_eq!(super::roll_limit(&data, 31), None);
        let rule = json!({"micron":30, "max_metres":9500.5});
        for (rules, valid) in [
            (json!([rule]), true), (json!([]), true), (json!([rule,rule]), false),
            (json!([{"micron":0,"max_metres":3000}]), false),
            (json!([{"micron":30,"max_metres":0}]), false),
            (json!([{"micron":30,"max_metres":-1}]), false),
        ] {
            data["roll_limits"] = rules;
            let mut settings: PreparationApparatusSettings = serde_json::from_value(data.clone()).unwrap();
            assert_eq!(settings.validate_and_normalize().is_ok(), valid);
            if valid {
                let stored = serde_json::to_value(settings).unwrap();
                assert_eq!(super::roll_limit(&stored, 20), None);
                assert_eq!(super::roll_limit(&stored, 30), data["roll_limits"][0]["max_metres"].as_f64());
            }
        }
    }

    #[test]
    fn preparation_variant_limit_accepts_zero_and_rejects_negative_values() {
        let legacy = json!({
            "mouth_width_min_m": 2.2,
            "mouth_width_max_m": 2.5,
            "width_rules": []
        });
        let mut legacy_settings: PreparationApparatusSettings =
            serde_json::from_value(legacy.clone()).unwrap();
        legacy_settings.validate_and_normalize().unwrap();
        assert!(legacy_settings.variant_limit_m.is_none());

        for (limit, valid) in [(0.0, true), (40_000.0, true), (-1.0, false)] {
            let mut input = legacy.clone();
            input["variant_limit_m"] = json!(limit);
            let mut settings: PreparationApparatusSettings = serde_json::from_value(input).unwrap();
            assert_eq!(settings.validate_and_normalize().is_ok(), valid);
            if valid {
                assert_eq!(
                    serde_json::to_value(settings).unwrap()["variant_limit_m"],
                    limit
                );
            }
        }
    }
}
