use serde::{Deserialize, Serialize};

use crate::core::quantity::deserialize_optional_integer_count;

mod calculation;
mod materials;
mod request_layers;
pub(crate) mod runtime_mix;
mod scan_plan;

pub use self::calculation::{calculate, calculate_with_material_catalog, derive_width_mm};
pub(crate) use self::calculation::rubber_size;
pub use self::materials::planned_material_kg;
pub(crate) use self::request_layers::validate_micron_options;
pub(crate) use self::scan_plan::match_scanned_roll;
pub use self::scan_plan::{ScannedRollSpec, select_planned_layers_from_scans};
use self::calculation::{close, normalize, parse_micron_parts, split_parts};

pub const DEFAULT_EDGE_ALLOWANCE_MM: f64 = 15.0;
pub const MIN_MOLD_EXTRA_MM: f64 = 50.0;
pub const DEFAULT_ADHESIVE_GSM_PER_BOND: f64 = 2.5;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CalculateRequest {
    #[serde(default)]
    pub products: Vec<crate::core::order_layout::OrderProduct>,
    #[serde(default)]
    pub order_number: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub customer: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub material_display: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub kg: Option<f64>,
    #[serde(default)]
    pub frame_product_size_mm: Option<f64>,
    #[serde(default)]
    pub frame_count: Option<f64>,
    #[serde(default = "default_edge_allowance_option")]
    pub edge_allowance_mm: Option<f64>,
    #[serde(default)]
    pub waste_percent: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_integer_count")]
    pub roll_count: Option<i64>,
    #[serde(default)]
    pub layers: Vec<LayerInput>,
    #[serde(default)]
    pub first_layer: LayerInput,
    #[serde(default)]
    pub second_layer: LayerInput,
    #[serde(default)]
    pub third_layer: LayerInput,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LayerAlternative {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub material_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub material: String,
    pub micron: u32,
}

impl LayerAlternative {
    pub fn new(material: impl Into<String>, micron: u32) -> Self {
        Self {
            material_id: String::new(),
            material: material.into(),
            micron,
        }
    }

    pub fn with_material_id(
        material_id: impl Into<String>,
        material: impl Into<String>,
        micron: u32,
    ) -> Self {
        Self {
            material_id: material_id.into(),
            material: material.into(),
            micron,
        }
    }

    pub fn resolved(&self, fallback_material_id: &str, fallback_material: &str) -> Self {
        let material_id = self.material_id.trim();
        let material = self.material.trim();
        if material_id.is_empty() && material.is_empty() {
            Self {
                material_id: fallback_material_id.trim().to_string(),
                material: fallback_material.trim().to_string(),
                micron: self.micron,
            }
        } else {
            Self {
                material_id: material_id.to_string(),
                material: if material.is_empty() {
                    fallback_material.trim().to_string()
                } else {
                    material.to_string()
                },
                micron: self.micron,
            }
        }
    }

    pub fn same_material(&self, other_id: &str, other_name: &str) -> bool {
        let a_id = self.material_id.trim();
        let b_id = other_id.trim();
        if !a_id.is_empty() && !b_id.is_empty() {
            return a_id.eq_ignore_ascii_case(b_id);
        }
        let a_name = crate::core::calculate_materials::normalize_key(&self.material);
        let b_name = crate::core::calculate_materials::normalize_key(other_name);
        !a_name.is_empty() && a_name == b_name
    }

    pub fn matches_spec(&self, other: &Self) -> bool {
        self.micron == other.micron && self.same_material(&other.material_id, &other.material)
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct LayerInput {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub material_id: String,
    #[serde(default)]
    pub material: String,
    #[serde(default)]
    pub micron: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternative_microns: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<LayerAlternative>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_micron: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_alternative: Option<LayerAlternative>,
}

impl LayerInput {
    pub fn new(material: impl Into<String>, micron: impl Into<String>) -> Self {
        Self {
            material: material.into(),
            micron: micron.into(),
            ..Self::default()
        }
    }

    pub fn with_material_id(
        material_id: impl Into<String>,
        material: impl Into<String>,
        micron: impl Into<String>,
    ) -> Self {
        Self {
            material_id: material_id.into(),
            material: material.into(),
            micron: micron.into(),
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.material.trim().is_empty()
            && self.micron.trim().is_empty()
            && self.alternative_microns.is_empty()
            && self.alternatives.is_empty()
            && self.planned_micron.is_none()
            && self.planned_alternative.is_none()
    }

    pub fn has_alternatives(&self) -> bool {
        !self.alternatives.is_empty() || !self.alternative_microns.is_empty()
    }

    pub fn primary_option(&self) -> Option<LayerAlternative> {
        let micron = self.micron.trim().parse::<u32>().ok().filter(|v| *v > 0)?;
        let material = self.material.trim();
        if material.is_empty() {
            return None;
        }
        Some(LayerAlternative {
            material_id: self.material_id.trim().to_string(),
            material: material.to_string(),
            micron,
        })
    }

    pub fn effective_alternatives(&self) -> Vec<LayerAlternative> {
        if !self.alternatives.is_empty() {
            return self
                .alternatives
                .iter()
                .map(|alt| alt.resolved(&self.material_id, &self.material))
                .collect();
        }
        self.alternative_microns
            .iter()
            .map(|&micron| LayerAlternative {
                material_id: self.material_id.trim().to_string(),
                material: self.material.trim().to_string(),
                micron,
            })
            .collect()
    }

    pub fn effective_planned(&self) -> Option<LayerAlternative> {
        if let Some(planned) = &self.planned_alternative {
            return Some(planned.resolved(&self.material_id, &self.material));
        }
        self.planned_micron.map(|micron| LayerAlternative {
            material_id: self.material_id.trim().to_string(),
            material: self.material.trim().to_string(),
            micron,
        })
    }

    pub(crate) fn planned_material_id(&self) -> String {
        self.effective_planned()
            .map(|planned| planned.material_id)
            .unwrap_or_else(|| self.material_id.trim().to_string())
    }

    pub(crate) fn planned_material(&self) -> String {
        self.effective_planned()
            .map(|planned| planned.material)
            .unwrap_or_else(|| self.material.trim().to_string())
    }

    pub(crate) fn planned_micron_text(&self) -> std::borrow::Cow<'_, str> {
        self.effective_planned().map_or_else(
            || std::borrow::Cow::Borrowed(self.micron.trim()),
            |planned| std::borrow::Cow::Owned(planned.micron.to_string()),
        )
    }

    pub fn set_planned_option(&mut self, option: &LayerAlternative) {
        let resolved = option.resolved(&self.material_id, &self.material);
        if self
            .primary_option()
            .is_some_and(|primary| primary.matches_spec(&resolved))
        {
            self.planned_micron = None;
            self.planned_alternative = None;
            return;
        }
        let same_mat = resolved.same_material(&self.material_id, &self.material);
        self.planned_micron = same_mat.then_some(resolved.micron);
        self.planned_alternative = if same_mat && self.alternatives.is_empty() {
            None
        } else {
            Some(resolved)
        };
    }

    pub fn normalize_alternatives(&mut self) {
        self.material_id = self.material_id.trim().to_string();
        self.material = self.material.trim().to_string();
        self.micron = self.micron.trim().to_string();
        if !self.alternatives.is_empty() {
            self.alternatives = self
                .alternatives
                .iter()
                .map(|alt| alt.resolved(&self.material_id, &self.material))
                .collect();
            self.alternative_microns = self
                .alternatives
                .iter()
                .filter(|alt| alt.same_material(&self.material_id, &self.material))
                .map(|alt| alt.micron)
                .collect();
        }
        if let Some(planned) = self.planned_alternative.take() {
            let resolved = planned.resolved(&self.material_id, &self.material);
            let same_mat = resolved.same_material(&self.material_id, &self.material);
            self.planned_micron = same_mat.then_some(resolved.micron);
            self.planned_alternative = Some(resolved);
        }
    }
}

impl CalculateRequest {
    pub fn effective_layers(&self) -> Vec<LayerInput> {
        if !self.layers.is_empty() {
            return self.layers.clone();
        }
        [
            self.first_layer.clone(),
            self.second_layer.clone(),
            self.third_layer.clone(),
        ]
        .into_iter()
        .filter(|layer| !layer.is_empty())
        .collect()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CalculateResponse {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub products: Vec<crate::core::order_layout::OrderProduct>,
    pub ok: bool,
    pub order_number: Option<String>,
    pub date: Option<String>,
    pub customer: Option<String>,
    pub product: Option<String>,
    pub status: Option<String>,
    pub material_display: Option<String>,
    pub color: Option<String>,
    pub kg: f64,
    pub frame_product_size_mm: f64,
    pub frame_count: f64,
    pub edge_allowance_mm: f64,
    pub width_mm: f64,
    pub min_mold_size_mm: f64,
    pub rubber_size_mm: u32,
    pub waste_percent: f64,
    pub roll_count: Option<i64>,
    pub layers: Vec<LayerInput>,
    pub results: Vec<CalcResult>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalcResult {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub micron_overrides: Vec<MicronOverride>,
    pub film_gsm: f64,
    pub adhesive_gsm: f64,
    pub total_gsm: f64,
    pub first_coeff: f64,
    pub other_coeff: f64,
    pub coeff_sum: f64,
    pub width_sm: f64,
    pub base_length: f64,
    pub waste_length: f64,
    pub rounded_length: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MicronOverride {
    pub layer_index: usize,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub material_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub material: String,
    pub micron: u32,
}

fn default_edge_allowance_option() -> Option<f64> {
    Some(DEFAULT_EDGE_ALLOWANCE_MM)
}
