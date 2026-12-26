use axum::Json;
use axum::http::{HeaderMap, StatusCode};
use serde::{Deserialize, Serialize};

use crate::app::AppState;
use crate::core::auth::models::Principal;
use crate::core::authz::Capability;
use crate::core::gscale::GscaleServiceError;
use crate::core::qolip::{QolipBlock, QolipError, QolipProductSpec, QolipProductSpecUpsert};
use crate::core::warehouses::WarehouseError;
use crate::http::handlers::auth::bearer_token;

pub(super) async fn can_view_all_molds(state: &AppState, principal: &Principal) -> bool {
    state.admin.principal_has_capability(principal, Capability::DirectorAccess).await
        || state.admin.principal_has_admin_workspace_access(principal).await
}

pub(super) async fn accessible_qolip_block(
    state: &AppState,
    principal: &Principal,
    block: &str,
) -> Result<Option<QolipBlock>, (StatusCode, Json<QolipErrorResponse>)> {
    let block = block.trim();
    if block.is_empty() {
        return Ok(None);
    }
    if can_view_all_molds(state, principal).await
    {
        return Ok(None);
    }
    let assigned = state
        .qolip
        .assigned_blocks(principal)
        .await
        .map_err(qolip_error)?;
    assigned
        .into_iter()
        .find(|item| item.name.trim().eq_ignore_ascii_case(block))
        .ok_or_else(forbidden)
        .map(Some)
}

pub(super) async fn accessible_qolip_warehouse(
    state: &AppState,
    principal: &Principal,
    warehouse: &str,
) -> Result<String, (StatusCode, Json<QolipErrorResponse>)> {
    let warehouse = warehouse.trim();
    if state
        .admin
        .principal_has_admin_workspace_access(principal)
        .await
    {
        if warehouse.is_empty() {
            return Err(bad_request("warehouse_required"));
        }
        return Ok(warehouse.to_string());
    }
    let assigned = state
        .qolip
        .warehouses_for_principal(principal, false)
        .await
        .map_err(qolip_error)?;
    if warehouse.is_empty() && assigned.len() == 1 {
        return Ok(assigned[0].clone());
    }
    assigned
        .into_iter()
        .find(|item| item.trim().eq_ignore_ascii_case(warehouse))
        .ok_or_else(forbidden)
}

pub(super) async fn ensure_qolip_owner_access(
    state: &AppState,
    principal: &Principal,
    spec: &QolipProductSpec,
) -> Result<(), (StatusCode, Json<QolipErrorResponse>)> {
    if state
        .admin
        .principal_has_admin_workspace_access(principal)
        .await
    {
        return Ok(());
    }
    // Unknown legacy ownership is never treated as shared inventory.
    if spec.warehouse.trim().is_empty() {
        return Err(forbidden());
    }
    accessible_qolip_warehouse(state, principal, &spec.warehouse).await?;
    Ok(())
}

pub(super) async fn qolip_code_is_accessible(
    state: &AppState,
    principal: &Principal,
    code: &str,
) -> Result<bool, (StatusCode, Json<QolipErrorResponse>)> {
    if can_view_all_molds(state, principal).await
    {
        return Ok(true);
    }
    let Some(spec) = state
        .qolip
        .product_spec_by_qolip_code(code)
        .await
        .map_err(qolip_error)?
    else {
        return Ok(false);
    };
    match ensure_qolip_owner_access(state, principal, &spec).await {
        Ok(()) => Ok(true),
        Err((StatusCode::FORBIDDEN, _)) => Ok(false),
        Err(error) => Err(error),
    }
}

pub(super) async fn visible_qolip_locations(
    state: &AppState,
    principal: &Principal,
    locations: Vec<crate::core::qolip::QolipLocation>,
) -> Result<Vec<crate::core::qolip::QolipLocation>, (StatusCode, Json<QolipErrorResponse>)> {
    if can_view_all_molds(state, principal).await { return Ok(locations); }
    let mut visible = Vec::new();
    for location in locations {
        if qolip_code_is_accessible(state, principal, &location.qolip_code).await? {
            visible.push(location);
        }
    }
    Ok(visible)
}

pub(super) async fn resolve_qolip_spec_warehouse(
    state: &AppState,
    principal: &Principal,
    input: &mut QolipProductSpecUpsert,
) -> Result<(), (StatusCode, Json<QolipErrorResponse>)> {
    let code = if input.previous_qolip_code.trim().is_empty() {
        &input.qolip_code
    } else {
        &input.previous_qolip_code
    };
    let existing = state
        .qolip
        .product_spec_by_qolip_code(code)
        .await
        .map_err(qolip_error)?;
    if let Some(spec) = existing {
        ensure_qolip_owner_access(state, principal, &spec).await?;
        if !spec.warehouse.trim().is_empty() {
            if !input.warehouse.trim().is_empty()
                && !input
                    .warehouse
                    .trim()
                    .eq_ignore_ascii_case(spec.warehouse.trim())
            {
                return Err(conflict("qolip_warehouse_mismatch"));
            }
            input.warehouse = spec.warehouse;
        }
    }
    if input.warehouse.trim().is_empty() {
        let is_admin = state
            .admin
            .principal_has_admin_workspace_access(principal)
            .await;
        let warehouses = state
            .qolip
            .warehouses_for_principal(principal, is_admin)
            .await
            .map_err(qolip_error)?;
        if warehouses.len() == 1 {
            input.warehouse = warehouses[0].clone();
        } else {
            return Err(bad_request("warehouse_required"));
        }
    }
    input.warehouse = accessible_qolip_warehouse(state, principal, &input.warehouse).await?;
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct QolipSearchQuery {
    pub(super) q: Option<String>,
    pub(super) block: Option<String>,
    pub(super) limit: Option<usize>,
    pub(super) with_qolip: Option<bool>,
    pub(super) with_qolip_only: Option<bool>,
    pub(super) placement_warehouse: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct QolipBlockUpsert {
    #[serde(default)]
    pub(super) warehouse: String,
    #[serde(default)]
    pub(super) block: String,
}

#[derive(Debug, Deserialize)]
pub struct QolipBlockUpdate {
    #[serde(default)]
    pub(super) warehouse: String,
    #[serde(default)]
    pub(super) block: String,
    #[serde(default)]
    pub(super) new_block: String,
}

#[derive(Debug, Deserialize)]
pub struct QolipCheckoutsQuery {
    #[serde(default)]
    pub(super) all_open: bool,
    #[serde(default)]
    pub(super) block: Option<String>,
    #[serde(default)]
    pub(super) status: Option<String>,
    #[serde(default)]
    pub(super) limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct QolipCellQrLookupQuery {
    #[serde(default)]
    pub(super) qr: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct QolipCellQrPrintRequest {
    #[serde(default)]
    pub(super) block: String,
    #[serde(default)]
    pub(super) warehouse: String,
    #[serde(default)]
    pub(super) row_letter: String,
    #[serde(default)]
    pub(super) column_number: Option<i32>,
    #[serde(default)]
    pub(super) driver_url: String,
    #[serde(default)]
    pub(super) printer: String,
    #[serde(default)]
    pub(super) print_mode: String,
    #[serde(default)]
    pub(super) print_count: u32,
    #[serde(default)]
    pub(super) print_transport: String,
}

#[derive(Debug, Deserialize)]
pub struct QolipCodeQrPrintRequest {
    #[serde(default)]
    pub(super) qolip_code: String,
    #[serde(default)]
    pub(super) driver_url: String,
    #[serde(default)]
    pub(super) printer: String,
    #[serde(default)]
    pub(super) print_mode: String,
    #[serde(default)]
    pub(super) print_count: u32,
    #[serde(default)]
    pub(super) print_transport: String,
}

pub(super) async fn authenticated_principal(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Principal, (StatusCode, Json<QolipErrorResponse>)> {
    let token = bearer_token(headers).ok_or_else(unauthorized)?;
    state.sessions.get(&token).await.map_err(|_| unauthorized())
}

pub(super) async fn ensure_qolip_access(
    state: &AppState,
    principal: &Principal,
) -> Result<(), (StatusCode, Json<QolipErrorResponse>)> {
    if state
        .admin
        .principal_has_capability(principal, Capability::QolipManage)
        .await
        || can_view_all_molds(state, principal).await
    {
        Ok(())
    } else {
        Err(forbidden())
    }
}

pub(super) fn qolip_error(error: QolipError) -> (StatusCode, Json<QolipErrorResponse>) {
    match error {
        QolipError::InvalidSetName => bad_request("qolip_set_name_invalid"),
        QolipError::SetNameConflict => conflict("qolip_set_name_conflict"),
        QolipError::AccessDenied => forbidden(),
        QolipError::QolipHistoryLocked => conflict("qolip_history_locked"),
        QolipError::QolipInPaddon => conflict("qolip_in_paddon"),
        QolipError::QolipArchived => conflict("qolip_archived"),
        QolipError::QolipInRework => conflict("qolip_in_rework"),
        QolipError::QolipInTransfer => conflict("qolip_in_transfer"),
        QolipError::ReworkConflict => conflict("qolip_rework_conflict"),
        QolipError::ReworkRequestConflict => conflict("qolip_rework_request_conflict"),
        QolipError::SetChanged => conflict("qolip_set_changed"),
        QolipError::SetAmbiguous => conflict("qolip_set_ambiguous"),
        QolipError::ProductTransferConflict => conflict("qolip_product_transfer_conflict"),
        QolipError::StoreFailed => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(QolipErrorResponse::new("qolip_store_failed")),
        ),
        QolipError::MissingBlock => bad_request("block_required"),
        QolipError::MissingItem => bad_request("item_required"),
        QolipError::ProductNotFound => (
            StatusCode::NOT_FOUND,
            Json(QolipErrorResponse::new("product_not_found")),
        ),
        QolipError::MissingItemGroup => bad_request("item_group_required"),
        QolipError::MissingQolipCode => bad_request("qolip_code_required"),
        QolipError::QolipCodeNotFound => bad_request("qolip_code_not_found"),
        QolipError::QolipCodeMismatch => bad_request("qolip_code_mismatch"),
        QolipError::ComboQolipRequired => bad_request("combo_qolip_required"),
        QolipError::QolipCodeConflict => conflict("qolip_code_conflict"),
        QolipError::PantonLimitExceeded => bad_request("panton_limit_exceeded"),
        QolipError::QolipInUse => (
            StatusCode::CONFLICT,
            Json(QolipErrorResponse::new("qolip_in_use")),
        ),
        QolipError::CheckoutRequired => bad_request("qolip_checkout_required"),
        QolipError::CheckoutAssignedToAnotherWorker => (
            StatusCode::CONFLICT,
            Json(QolipErrorResponse::new(
                "qolip_checkout_assigned_to_another_worker",
            )),
        ),
        QolipError::InvalidSize => bad_request("size_required"),
        QolipError::InvalidColor => bad_request("color_required"),
        QolipError::InvalidQuantity => bad_request("quantity_required"),
        QolipError::InvalidLocation => bad_request("location_invalid"),
        QolipError::LocationNotFound => bad_request("location_not_found"),
        QolipError::MissingWorker => bad_request("worker_required"),
        QolipError::WorkerNotFound => bad_request("worker_not_found"),
        QolipError::InsufficientStock => (
            StatusCode::CONFLICT,
            Json(QolipErrorResponse::new("insufficient_stock")),
        ),
        QolipError::CheckoutNotFound => bad_request("checkout_not_found"),
        QolipError::CheckoutNotReturnable => bad_request("checkout_not_returnable"),
        QolipError::CellQrNotFound => bad_request("cell_qr_not_found"),
        QolipError::LocationIdentityMismatch => (
            StatusCode::CONFLICT,
            Json(QolipErrorResponse::new("location_identity_mismatch")),
        ),
    }
}

pub(super) fn gscale_print_error(
    error: GscaleServiceError,
) -> (StatusCode, Json<QolipErrorResponse>) {
    let status = match error {
        GscaleServiceError::InvalidInput(_) => StatusCode::BAD_REQUEST,
        GscaleServiceError::NotConfigured(_) => StatusCode::SERVICE_UNAVAILABLE,
        GscaleServiceError::PrintFailed { .. } => StatusCode::FAILED_DEPENDENCY,
        GscaleServiceError::EpcGenerationFailed
        | GscaleServiceError::StoreWrite(_)
        | GscaleServiceError::SubmitFailed(_) => StatusCode::FAILED_DEPENDENCY,
    };
    (status, Json(QolipErrorResponse::new(error.code())))
}

fn unauthorized() -> (StatusCode, Json<QolipErrorResponse>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(QolipErrorResponse::new("unauthorized")),
    )
}

pub(super) fn forbidden() -> (StatusCode, Json<QolipErrorResponse>) {
    (
        StatusCode::FORBIDDEN,
        Json(QolipErrorResponse::new("forbidden")),
    )
}

pub(super) fn method_not_allowed() -> (StatusCode, Json<QolipErrorResponse>) {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        Json(QolipErrorResponse::new("method_not_allowed")),
    )
}

pub(super) fn bad_request(error: &'static str) -> (StatusCode, Json<QolipErrorResponse>) {
    (
        StatusCode::BAD_REQUEST,
        Json(QolipErrorResponse::new(error)),
    )
}

pub(super) fn conflict(error: &'static str) -> (StatusCode, Json<QolipErrorResponse>) {
    (StatusCode::CONFLICT, Json(QolipErrorResponse::new(error)))
}

pub(super) fn qolip_block_delete_error(
    error: WarehouseError,
) -> (StatusCode, Json<QolipErrorResponse>) {
    match error {
        WarehouseError::MissingWarehouse => bad_request("block_required"),
        WarehouseError::InvalidApparatus => bad_request("block_not_found"),
        WarehouseError::TypeMismatch => bad_request("block_not_found"),
        WarehouseError::NotFound => bad_request("block_not_found"),
        WarehouseError::NotEmpty(_)
        | WarehouseError::HasActiveReservations(_)
        | WarehouseError::HasWasteReceipts
        | WarehouseError::HasChildren => conflict("block_in_use"),
        WarehouseError::MissingPrincipalRef
        | WarehouseError::AssignmentNotFound
        | WarehouseError::StoreFailed => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(QolipErrorResponse::new("qolip_store_failed")),
        ),
    }
}

#[derive(Debug, Serialize)]
pub struct QolipErrorResponse {
    ok: bool,
    error: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'static str>,
}

impl QolipErrorResponse {
    pub(super) fn new(error: &'static str) -> Self {
        let message = match error {
            "product_not_found" => Some("Mahsulot topilmadi. Mahsulot kodini tekshiring."),
            "qolip_store_failed" => Some("Qoliplarni yuklashda server xatosi. Qayta urinib ko‘ring."),
            _ => None,
        };
        Self {
            ok: false,
            error,
            message,
        }
    }
}
