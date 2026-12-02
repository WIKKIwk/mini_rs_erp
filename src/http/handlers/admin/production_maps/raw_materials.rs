use super::raw_material_details::{
    apparatus_id_matches_text, apparatus_id_matches_text_value, assigned_apparatus_contains,
    fill_raw_material_assignment_input, item_group_path, lookup_raw_material_detail,
    raw_material_rulon_match_metrics, require_material_item_group_scope,
    require_material_warehouse_scope, resolve_raw_material_stock_item, roll_width_allowance_mm,
    rulon_width_bounds, rulon_width_restriction_applies, validate_rulon_size_for_apparatus_map,
};
use super::*;
use crate::core::apparatus_standard::{MaterialExecutionPolicy, ToolingExecutionPolicy};
use crate::core::gscale::models::RawMaterialStockEntry;
use crate::core::inventory_movements::RawMaterialStatePlacement;
use crate::core::werka::models::SupplierItem;
use crate::db::postgres_raw_material_events::{
    RawMaterialEventDraft, RawMaterialEventQuery, RawMaterialEventScope,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) async fn validate_receipt_order_assignment(
    state: &AppState,
    principal: &Principal,
    order_id: &str,
    apparatus: &str,
    item_code: &str,
    warehouse: &str,
    width_mm: Option<f64>,
    micron: Option<f64>,
) -> Result<Option<serde_json::Value>, AdminError> {
    if order_id.trim().is_empty() { return Ok(None); }
    if !matches!(
        principal.role,
        PrincipalRole::TayyorlovMasteri | PrincipalRole::MaterialTaminotchi
    ) {
        return Err(forbidden());
    }
    require_capability(state, principal, Capability::RawMaterialAssign).await?;
    let destination = state.warehouses.warehouse(warehouse).await.map_err(warehouse_error)?;
    if !destination.is_some_and(|warehouse| !warehouse.is_group) {
        return Err(bad_request("warehouse_not_found"));
    }
    require_tayyorlov_order_scope(state, principal, order_id).await?;
    if !state.production_maps.raw_material_assignment_orders().await.map_err(production_map_error)?
        .iter().any(|saved| saved.map.id == order_id.trim()) {
        return Err(bad_request("raw_material_order_not_active"));
    }
    let item = state.admin.items_by_codes(&[item_code.trim().to_string()]).await
        .map_err(|_| server_error("material item lookup failed"))?
        .into_iter().next().ok_or_else(|| bad_request("material_item_not_found"))?;
    let stock = RawMaterialStockEntry {
        warehouse: warehouse.trim().into(), item_code: item.code.clone(),
        item_name: item.name.clone(), status: "available".into(), qty: 1.0,
        width_mm, micron, ..Default::default()
    };
    let (input, _) = super::raw_material_details::fill_raw_material_assignment_for_stock(
        state, principal, RawMaterialAssignmentInput {
            order_id: order_id.trim().into(), apparatus: apparatus.trim().into(), ..Default::default()
        }, stock, item,
    ).await?;
    let actor = queue_action_actor(principal);
    Ok(Some(serde_json::json!({
        "order_id":input.order_id,"apparatus":input.apparatus,"apparatus_id":input.apparatus,
        "barcode":"","item_code":input.item_code,"item_name":input.item_name,"item_group":input.item_group,
        "assigned_by_role":actor.role,"assigned_by_ref":actor.ref_,
        "assigned_by_display_name":actor.display_name,
        "assigned_at":time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
    })))
}

#[derive(Debug, serde::Deserialize)]
pub struct RawMaterialStartRequirementsQuery {
    #[serde(default)]
    order_id: String,
    #[serde(default)]
    apparatus: String,
    #[serde(default)]
    material_barcodes: String,
}

impl RawMaterialStartRequirementsQuery {
    pub(super) fn for_bootstrap(order_id: &str, apparatus: &str, material_barcodes: &str) -> Self {
        Self {
            order_id: order_id.to_string(),
            apparatus: apparatus.to_string(),
            material_barcodes: material_barcodes.to_string(),
        }
    }
}

#[derive(Debug, Default, serde::Deserialize)]
pub struct RawMaterialAssignmentsQuery {
    #[serde(default)]
    order_id: String,
    #[serde(default)]
    apparatus: String,
    #[serde(default)]
    barcode: String,
}

impl RawMaterialAssignmentsQuery {
    pub(super) fn for_bootstrap(order_id: &str, apparatus: &str) -> Self {
        Self {
            order_id: order_id.to_string(),
            apparatus: apparatus.to_string(),
            ..Default::default()
        }
    }
}

#[derive(Debug, serde::Serialize)]
struct RawMaterialAssignmentCandidateResponse {
    barcode: String,
    warehouse: String,
    item_code: String,
    item_name: String,
    item_group: String,
    qty: f64,
    uom: String,
    apparatus_options: Vec<String>,
    order_width_mm: Option<f64>,
    roll_width_mm: Option<f64>,
    leftover_width_mm: Option<f64>,
    match_type: String,
}

#[derive(Debug, serde::Serialize)]
struct RawMaterialAssignmentOrderCandidateResponse {
    order: crate::core::production_map::ProductionMapSaved,
    apparatus_options: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
struct RawMaterialAssignmentDiagnosticResponse {
    barcode: String,
    compatible: bool,
    reason: String,
    item_code: String,
    item_name: String,
    item_group: String,
    warehouse: String,
    stock_status: String,
    reserved_order_id: String,
    apparatus_options: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    order_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    order_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    apparatus: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    order_width_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    roll_width_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    minimum_width_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    maximum_width_mm: Option<f64>,
}

impl RawMaterialAssignmentDiagnosticResponse {
    fn from_stock(stock: &RawMaterialStockEntry, item: &SupplierItem) -> Self {
        Self {
            barcode: stock.barcode.trim().to_string(),
            compatible: false,
            reason: "no_compatible_active_order".to_string(),
            item_code: stock.item_code.trim().to_string(),
            item_name: item.name.trim().to_string(),
            item_group: item.item_group.trim().to_string(),
            warehouse: stock.warehouse.trim().to_string(),
            stock_status: stock.status.trim().to_string(),
            reserved_order_id: stock.reserved_order_id.trim().to_string(),
            apparatus_options: Vec::new(),
            order_id: None,
            order_title: None,
            apparatus: None,
            order_width_mm: None,
            roll_width_mm: None,
            minimum_width_mm: None,
            maximum_width_mm: None,
        }
    }
}

pub async fn raw_material_start_requirements(
    State(state): State<AppState>,
    Query(query): Query<RawMaterialStartRequirementsQuery>,
    method: Method,
    headers: HeaderMap,
) -> Result<Response, AdminError> {
    let principal = authorize_any_capability(
        &state,
        &headers,
        &[
            Capability::AdminAccess,
            Capability::ProductionMapManage,
            Capability::ApparatusQueueRead,
            Capability::ApparatusQueueManage,
        ],
    )
    .await?;
    if method != Method::GET {
        return Err(method_not_allowed());
    }
    if query.order_id.trim().is_empty() || query.apparatus.trim().is_empty() {
        return Err(bad_request("apparatus and order_id are required"));
    }
    if principal.role == PrincipalRole::RezkaMaster {
        super::super::rezka_master::require_order_scope(&state, &principal, &query.order_id).await?;
        if !state.principal_assigned_apparatus(&principal).await.contains(&query.apparatus) {
            return Err(forbidden());
        }
    }
    if let Some(training_requirements) =
        super::super::training::training_raw_material_start_requirements(
            &state,
            &principal,
            &query.order_id,
            &query.apparatus,
            &query.material_barcodes,
        )
        .await
        .map_err(super::super::training::training_workspace_error)?
    {
        return Ok(json_response(training_requirements));
    }
    let mut assignments = state.production_maps.raw_material_assignments_for_order(&query.order_id)
        .await.map_err(production_map_error)?;
    assignments.retain(|row| row.order_id.trim() == query.order_id.trim());
    sort_raw_material_assignments(&mut assignments);
    let (current, other): (Vec<_>, Vec<_>) = assignments.iter().cloned().partition(|row|
        apparatus_id_matches_text(&row.apparatus_id, &query.apparatus));
    let scan = ScanMaterials::load(&state, &query.order_id, &current).await?;
    let usable = scan.usable_barcodes(&state, &query.order_id, &query.apparatus).await?;
    let requirements = state.production_maps.raw_material_start_requirements_for_assignments(
        &query.apparatus, current, &scan.staged_barcodes, &query.material_barcodes, Some(&usable),
    ).await.map_err(production_map_error)?;
    let eligible: BTreeSet<_> = requirements.eligible_barcodes.iter()
        .map(|barcode| barcode.trim().to_ascii_uppercase()).collect();
    // Rows for other machines are display-only. Preserve their per-row best-effort
    // behavior if a catalog or stock lookup for one of those machines fails.
    let other_scan = if other.is_empty() { None } else {
        ScanMaterials::load(&state, &query.order_id, &other).await.ok()
    };
    let mut responses = Vec::with_capacity(assignments.len());
    let mut start_assignments = Vec::new();
    for assignment in assignments {
        let current = apparatus_id_matches_text(&assignment.apparatus_id, &query.apparatus);
        let response = if current {
            scan.response(&assignment)
        } else if let Some(other_scan) = &other_scan {
            other_scan.response(&assignment)
        } else {
            raw_material_assignment_response(&state, assignment.clone()).await
        };
        if current && eligible.contains(&assignment.barcode.trim().to_ascii_uppercase()) {
            start_assignments.push(response.clone());
        }
        responses.push(response);
    }
    Ok(json_response(serde_json::json!({
        "policy": requirements.policy,
        "requires_material": requirements.requires_material,
        "material_scan_required": requirements.material_scan_required,
        "requirement_groups": requirements.requirement_groups,
        "assigned_barcodes": requirements.assigned_barcodes,
        "staged_barcodes": requirements.staged_barcodes,
        "eligible_barcodes": requirements.eligible_barcodes,
        "required_scan_count": requirements.required_scan_count,
        "matched_scan_count": requirements.matched_scan_count,
        "assignments_satisfied": requirements.assignments_satisfied,
        "scan_satisfied": requirements.scan_satisfied,
        "assignments": responses,
        "start_assignments": start_assignments,
    })))
}

pub(super) async fn raw_material_state_barcodes_for_order_apparatus(
    state: &AppState,
    order_id: &str,
    apparatus: &str,
) -> Result<Vec<String>, AdminError> {
    let assignment_barcodes = state.production_maps.raw_material_assignments_for_order(order_id)
        .await.map_err(production_map_error)?.into_iter()
        .filter(|assignment| apparatus_id_matches_text(&assignment.apparatus_id, apparatus))
        .map(|assignment| assignment.barcode).collect::<Vec<_>>();
    let placements = state
        .inventory_movements
        .raw_material_state_placements(&assignment_barcodes)
        .await
        .map_err(|_| server_error("raw material state placements failed"))?;
    Ok(placements
        .into_iter()
        .filter(|placement| state_placement_matches_apparatus(placement, apparatus))
        .map(|placement| placement.barcode)
        .collect())
}

include!("raw_materials_parts/scan_read.rs");

pub(super) async fn start_material_barcodes(
    state: &AppState, order_id: &str, apparatus: &str,
) -> Result<(Vec<String>, Vec<String>), AdminError> {
    let mut assignments = state.production_maps.raw_material_assignments_for_order(order_id)
        .await.map_err(production_map_error)?;
    assignments.retain(|row| row.order_id.trim() == order_id.trim()
        && apparatus_id_matches_text(&row.apparatus_id, apparatus));
    let scan = ScanMaterials::load(state, order_id, &assignments).await?;
    let usable = scan.usable_barcodes(state, order_id, apparatus).await?;
    Ok((usable, scan.staged_barcodes))
}

pub(super) async fn raw_material_execution_status(
    state: &AppState,
    assignment: &RawMaterialAssignment,
    stock: Option<&RawMaterialStockEntry>,
) -> Result<&'static str, AdminError> {
    let stock = match stock_eligibility(assignment, stock) {
        StockEligibility::Decided(status) => return Ok(status),
        StockEligibility::CheckItem(stock) => stock,
    };
    let (_, item) = resolve_raw_material_stock_item(state, &assignment.barcode).await?;
    let groups = state.admin.item_group_tree().await
        .map_err(|_| server_error("item group tree fetch failed"))?;
    if !is_roll_item(&groups, &item) {
        return Ok("compatible");
    }
    let Some(allowance) = roll_width_allowance_mm(state, assignment.apparatus_id.as_str()).await? else {
        return Ok("compatible");
    };
    let map = state.production_maps.raw_map(&assignment.order_id).await
        .map_err(production_map_error)?.ok_or_else(|| production_map_error(ProductionMapError::MapNotFound))?;
    Ok(roll_execution_status(map.width_mm, super::raw_material_details::roll_width_mm(stock, &item), allowance))
}

enum StockEligibility<'a> {
    Decided(&'static str),
    CheckItem(&'a RawMaterialStockEntry),
}

fn stock_eligibility<'a>(
    assignment: &RawMaterialAssignment, stock: Option<&'a RawMaterialStockEntry>,
) -> StockEligibility<'a> {
    let Some(stock) = stock else { return StockEligibility::Decided("unavailable"); };
    if stock.reserved_order_id == assignment.order_id && stock.status == "in_use" {
        return StockEligibility::Decided("in_use");
    }
    if stock.status == "consumed" { return StockEligibility::Decided("consumed"); }
    if stock.status != "available" || !stock.reserved_order_id.is_empty() || stock.qty <= 0.0 {
        return StockEligibility::Decided("unavailable");
    }
    StockEligibility::CheckItem(stock)
}

fn is_roll_item(groups: &[crate::core::admin::models::AdminItemGroup], item: &SupplierItem) -> bool {
    item_group_path(groups, &item.item_group).iter().any(|group| group.eq_ignore_ascii_case("Rulon"))
}

fn roll_execution_status(order_width: Option<f64>, roll_width: Option<f64>, allowance: f64) -> &'static str {
    match (order_width, roll_width) {
        (Some(order), Some(roll)) if order.is_finite() && roll.is_finite() && order > 0.0 && roll > 0.0 => {
            let (minimum, maximum) = rulon_width_bounds(order, allowance);
            if roll > maximum + f64::EPSILON { "needs_cutting" }
            else if roll + f64::EPSILON < minimum { "width_mismatch" }
            else { "compatible" }
        }
        _ => "dimensions_missing",
    }
}

fn state_placement_matches_apparatus(
    placement: &RawMaterialStatePlacement,
    apparatus: &str,
) -> bool {
    placement
        .apparatus_ids
        .iter()
        .any(|candidate| apparatus_id_matches_text_value(candidate, apparatus))
}

pub async fn raw_material_rules(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_any_capability(
        &state,
        &headers,
        &[
            Capability::AdminAccess,
            Capability::ProductionMapManage,
            Capability::RawMaterialRuleManage,
        ],
    )
    .await?;
    match method {
        Method::GET => {
            require_capability(&state, &principal, Capability::RawMaterialRuleManage).await?;
            let rules = state
                .apparatus
                .list_runtime_configurations()
                .await
                .map_err(canonical_apparatus_error)?
                .into_iter()
                .map(|configuration| configuration.material)
                .collect::<Vec<_>>();
            Ok(json_response(rules))
        }
        Method::PUT => {
            require_capability(&state, &principal, Capability::RawMaterialRuleManage).await?;
            let input: CanonicalMaterialPatchRequest = parse_json(&body)?;
            let current = state
                .apparatus
                .current_configuration(&input.apparatus_id)
                .await
                .map_err(canonical_apparatus_error)?
                .ok_or_else(|| not_found("apparatus_not_found"))?;
            let committed = state
                .apparatus
                .patch(
                    input.apparatus_id,
                    input.expected_revision,
                    CanonicalApparatusPatch {
                        policies: Some(ApparatusOperationalPolicies {
                            worker_material_assignment_allowed: current.runtime.worker_material_assignment_allowed,
                            queue: current.queue.discipline,
                            material: input.material,
                            tooling: input.tooling,
                        }),
                        ..CanonicalApparatusPatch::default()
                    },
                    canonical_command_metadata(&principal, &headers)?,
                )
                .await
                .map_err(canonical_apparatus_error)?;
            state.production_maps.notify_live();
            Ok(json_response(committed))
        }
        _ => Err(method_not_allowed()),
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CanonicalMaterialPatchRequest {
    apparatus_id: ApparatusId,
    expected_revision: u64,
    material: MaterialExecutionPolicy,
    tooling: ToolingExecutionPolicy,
}

include!("raw_materials_parts/raw_material_assignments.rs");

include!("raw_materials_parts/raw_material_assignment_diagnostics.rs");

include!("raw_materials_parts/raw_material_intake_candidates.rs");

#[cfg(test)]
#[path = "raw_material_assignment_quantity_tests.rs"]
mod raw_material_assignment_quantity_tests;

include!("raw_materials_parts/raw_material_stock.rs");
