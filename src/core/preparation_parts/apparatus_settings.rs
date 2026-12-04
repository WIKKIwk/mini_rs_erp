use super::PreparationError;
use serde::{Deserialize, Serialize};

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
    pub(crate) fn validate_and_normalize(&mut self) -> Result<(), PreparationError> {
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
