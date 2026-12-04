use super::PreparationError;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PreparationApparatusSettings {
    mouth_width_mm: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    worker_required: Option<bool>,
    width_rules: Vec<WidthRule>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct WidthRule {
    from_micron: f64,
    to_micron: f64,
    extra_mm: f64,
}

impl PreparationApparatusSettings {
    pub(crate) fn validate(&self) -> Result<(), PreparationError> {
        if !self.mouth_width_mm.is_finite() || self.mouth_width_mm <= 0.0 {
            return Err(PreparationError::Invalid(
                "Apparat og‘zi eni musbat son bo‘lishi kerak",
            ));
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
