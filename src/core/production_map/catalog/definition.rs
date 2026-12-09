use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::core::apparatus_standard::ApparatusId;
use crate::core::quantity::deserialize_optional_integer_count;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionMapDefinition {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combo: Option<crate::core::combo::ComboReference>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub products: Vec<crate::core::order_layout::OrderProduct>,
    pub id: String,
    pub product_code: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub order_number: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub customer_name: String,
    /// Calculate-page photo of the order, stored as bounded WebP.
    /// Empty for orders created before photo support or without a photo.
    /// Mobile readers ignore unknown fields, so old clients keep working.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub image_id: String,
    #[serde(
        default,
        deserialize_with = "deserialize_optional_integer_count",
        skip_serializing_if = "Option::is_none"
    )]
    pub roll_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_mm: Option<f64>,
    /// Optional val size for print compatibility, never the material or Rezka width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print_val_size_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_kg: Option<f64>,
    /// Planned production meters including waste and rounding; legacy wire name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_length: Option<f64>,
    /// Whether each finished Rezka roll needs two copies of its label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_rezka_labels: Option<bool>,
    /// Sell final Rezka output including its bobina in the labelled net weight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_bobina_in_net: Option<bool>,
    /// Rezka master's print side selection for this order, if decided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standard_print_side: Option<bool>,
    #[serde(default)]
    pub nodes: Vec<ProductionMapNode>,
    #[serde(default)]
    pub edges: Vec<ProductionMapEdge>,
}

impl ProductionMapDefinition {
    pub(crate) fn validate_print_side_update(
        &self, assigned: &[String], standard: bool, previous: Option<bool>,
    ) -> Result<(), super::super::ProductionMapError> {
        use super::super::{ProductionMapError, chain};
        if self.id.starts_with("training-") || self.id.starts_with("template-")
            || !chain::linear_work_stages(self).iter().any(|stage| {
                stage.apparatus_id.as_ref().is_some_and(|id| assigned.contains(id))
            })
        {
            return Err(ProductionMapError::MapNotFound);
        }
        let current = self.standard_print_side;
        if current != previous && current != Some(standard) {
            return Err(ProductionMapError::PrintSideChanged);
        }
        Ok(())
    }

    pub(crate) fn includes_bobina_in_output_net(
        &self,
        is_rezka: bool,
        stage_node_id: &str,
    ) -> bool {
        self.include_bobina_in_net == Some(true)
            && is_rezka
            && crate::core::production_map::chain::is_final_work_stage_node(self, stage_node_id)
    }

    pub fn layout_lanes(&self) -> Vec<crate::core::order_layout::OrderLane> {
        crate::core::order_layout::lanes(&self.products, &self.id, &self.order_number)
    }

    pub fn layout_widths(&self) -> Vec<f64> {
        self.layout_lanes().iter().map(|lane| lane.width_mm).collect()
    }

    pub fn useful_width_mm(&self) -> Option<f64> {
        if self.products.is_empty() { self.width_mm }
        else { Some(crate::core::order_layout::useful_width(&self.products)) }
    }

    pub fn print_compatibility_width_mm(&self) -> Option<f64> {
        self.print_val_size_mm.or(self.width_mm)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionMapNode {
    pub id: String,
    pub kind: ProductionMapNodeKind,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flexo_lak: bool,
    pub title: String,
    /// Immutable canonical apparatus identity. It is required when `kind` is
    /// `Apparatus`; `title` is a display/history snapshot only.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub apparatus_id: String,
    #[serde(default)]
    pub formula: Option<ProductionFormula>,
    #[serde(default)]
    pub role_code: String,
    #[serde(default)]
    pub item_code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub qty_formula: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from_location: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub to_location: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alternative_group_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alternative_group_label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alternative_assigned_title: String,
    /// Canonical identity selected for an alternative group. The title above
    /// remains display/history metadata and is never used for selection.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alternative_assigned_apparatus_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rezka_kadr_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rezka_frame_groups: Vec<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rezka_label_length: Option<f64>,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
}

impl ProductionMapNode {
    /// Resolve the effective apparatus reference without consulting the
    /// display title. The string field is retained only for serde/API
    /// compatibility; live map logic must use this validated ID.
    pub fn canonical_apparatus_id(&self) -> Option<ApparatusId> {
        let assigned = self.alternative_assigned_apparatus_id.trim();
        let value = if assigned.is_empty() {
            self.apparatus_id.trim()
        } else {
            assigned
        };
        ApparatusId::new(value.to_string()).ok()
    }

    /// Resolve the unassigned/base apparatus reference for alternative-group
    /// topology checks.
    pub fn base_apparatus_id(&self) -> Option<ApparatusId> {
        ApparatusId::new(self.apparatus_id.trim().to_string()).ok()
    }

    pub fn set_apparatus_id(&mut self, apparatus_id: &ApparatusId) {
        self.apparatus_id = apparatus_id.to_string();
    }

    pub fn set_alternative_assigned_apparatus_id(&mut self, apparatus_id: &ApparatusId) {
        self.alternative_assigned_apparatus_id = apparatus_id.to_string();
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductionMapNodeKind {
    Start,
    Location,
    Material,
    Apparatus,
    KkProduct,
    Formula,
    Condition,
    Task,
    Wait,
    Output,
    End,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionFormula {
    pub target: String,
    pub expression: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductionMapEdge {
    pub from: String,
    pub to: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub branch: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductionMapProgram {
    pub map_id: String,
    pub product_code: String,
    pub operations: Vec<ProductionMapOperation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductionMapOperation {
    pub order: usize,
    pub node_id: String,
    pub op_code: String,
    pub args: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionMapSaved {
    pub map: ProductionMapDefinition,
    pub program: ProductionMapProgram,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionMapMoveRequest {
    #[serde(default)]
    pub map_id: String,
    #[serde(default)]
    pub from_apparatus: String,
    #[serde(default)]
    pub to_apparatus: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionMapBatchMoveRequest {
    #[serde(default)]
    pub from_apparatus: String,
    #[serde(default)]
    pub to_apparatus: String,
    #[serde(default)]
    pub map_ids: Vec<String>,
}

/// Explicit emergency failover for an order which has already started and
/// was paused on its original apparatus. This is intentionally separate from
/// the normal map move request: an active production flow must move together
/// with its queue, progress, and custody state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionMapApparatusTransferRequest {
    #[serde(default)]
    pub order_id: String,
    #[serde(default)]
    pub from_apparatus: String,
    #[serde(default)]
    pub to_apparatus: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub idempotency_key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionMapRunRequest {
    #[serde(default)]
    pub map_id: String,
    #[serde(default)]
    pub product_code: String,
    pub order_qty: f64,
    #[serde(default)]
    pub variables: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionTaskDraft {
    pub order: usize,
    pub node_id: String,
    pub task_kind: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub role_code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub item_code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from_location: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub to_location: String,
    pub qty: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionMapRunResult {
    pub map_id: String,
    pub product_code: String,
    pub order_qty: f64,
    pub variables: BTreeMap<String, f64>,
    pub tasks: Vec<ProductionTaskDraft>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub visited_node_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub awaiting_node_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub awaiting_variable: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub awaiting_expression: String,
}
