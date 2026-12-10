use super::{ApiError, authorize, error, store};
use crate::{
    app::AppState,
    core::{
        auth::models::{Principal, PrincipalRole},
        gscale::{GscaleServiceError, models::MaterialReceiptPrintResponse},
        preparation::{
            PreparationError,
            cutting_work::{CuttingCommand, CuttingPlanRequest},
        },
    },
};
use crate::db::postgres_preparation::cutting_work::{
    CompletedCuttingPage, CuttingPlanEdit, CuttingQueue, CuttingSequenceMove, CuttingWorkMap,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};

async fn cutting_worker(state: &AppState, headers: &HeaderMap) -> Result<Principal, ApiError> {
    let token = super::super::auth::bearer_token(headers).unwrap_or_default();
    let principal = state.sessions.get(&token).await.map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"unauthorized"})),
        )
    })?;
    if principal.role != PrincipalRole::TayyorlovIshchisi
        || !state
            .admin
            .principal_is_active(&principal)
            .await
            .map_err(|_| error(PreparationError::StoreFailed))?
    {
        return Err(error(PreparationError::Forbidden));
    }
    Ok(principal)
}

async fn cutting_master(state: &AppState, headers: &HeaderMap) -> Result<Principal, ApiError> {
    let master = authorize(state, headers).await?;
    if !state
        .admin
        .principal_is_active(&master)
        .await
        .map_err(|_| error(PreparationError::StoreFailed))?
    {
        return Err(error(PreparationError::Forbidden));
    }
    Ok(master)
}

pub(crate) async fn submit_cutting_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(plan): Json<CuttingPlanRequest>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?
        .submit_cutting_job(&master.ref_, plan)
        .await
        .map_err(error)?;
    Ok(Json(json!({"job": job})))
}

pub(crate) async fn cutting_work_map(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<CuttingWorkMap>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    store(&state)?.cutting_work_map(&master.ref_).await.map(Json).map_err(error)
}

pub(crate) async fn cutting_edit_source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?.cutting_edit_source(&master.ref_, id).await.map_err(error)?;
    Ok(Json(json!({"job": job})))
}

pub(crate) async fn edit_cutting_plan(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(edit): Json<CuttingPlanEdit>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?.edit_cutting_plan(&master.ref_, id, edit).await.map_err(error)?;
    Ok(Json(json!({"job": job})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LegacyCuttingWarehouse {
    revision: i64,
    warehouse: String,
}

pub(crate) async fn set_legacy_cutting_warehouse(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(input): Json<LegacyCuttingWarehouse>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?
        .set_legacy_cutting_warehouse(&master.ref_, id, input.revision, &input.warehouse)
        .await.map_err(error)?;
    Ok(Json(json!({"job": job})))
}

pub(crate) async fn move_cutting_sequence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(command): Json<CuttingSequenceMove>,
) -> Result<Json<CuttingWorkMap>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    store(&state)?.move_cutting_sequence(&master.ref_, command).await.map(Json).map_err(error)
}

#[derive(Deserialize)]
pub(crate) struct CompletedCuttingQuery {
    before_id: Option<i64>,
    #[serde(default)]
    q: String,
}

pub(crate) async fn completed_cutting_work(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CompletedCuttingQuery>,
) -> Result<Json<CompletedCuttingPage>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    store(&state)?
        .completed_cutting_work(&master.ref_, query.before_id, query.q.trim())
        .await
        .map(Json)
        .map_err(error)
}

pub(crate) async fn cutting_queue(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<CuttingQueue>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    store(&state)?.cutting_queue(&worker.ref_).await.map(Json).map_err(error)
}

#[derive(Deserialize)]
pub(crate) struct CuttingHistoryQuery {
    limit: Option<u16>,
    #[serde(default)]
    q: String,
}

pub(crate) async fn cutting_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CuttingHistoryQuery>,
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let limit = match query.limit.unwrap_or(10) {
        0 => None,
        limit @ (5 | 10 | 20 | 50) => Some(i64::from(limit)),
        _ => return Err(error(PreparationError::Invalid("Ro‘yxat chegarasi noto‘g‘ri"))),
    };
    let search = query.q.trim().trim_start_matches('#').trim();
    let jobs = store(&state)?
        .cutting_history(&worker.ref_, search, limit)
        .await
        .map_err(error)?;
    Ok(Json(json!({"jobs": jobs})))
}

pub(crate) async fn worker_apparatus(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let apparatus = store(&state)?.worker_apparatus(&worker.ref_).await.map_err(error)?;
    Ok(Json(json!({"apparatus": apparatus})))
}

#[derive(Deserialize)]
pub(crate) struct CuttingDay {
    date: Option<String>,
}

pub(crate) async fn cutting_daily(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CuttingDay>,
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let day = match query.date {
        Some(date) => chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")
            .map_err(|_| error(PreparationError::Invalid("Sana noto‘g‘ri")))?,
        None => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| error(PreparationError::StoreFailed))?;
            chrono::DateTime::from_timestamp(now.as_secs() as i64, 0)
                .ok_or_else(|| error(PreparationError::StoreFailed))?
                .with_timezone(&chrono_tz::Asia::Tashkent)
                .date_naive()
        }
    };
    let jobs = store(&state)?
        .cutting_daily(&worker.ref_, day)
        .await
        .map_err(error)?;
    Ok(Json(json!({"date": day.to_string(), "jobs": jobs})))
}

pub(crate) async fn apply_cutting_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(command): Json<CuttingCommand>,
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let printer = command.bluetooth_printer.clone();
    let preparation = store(&state)?;
    let applied = preparation
        .apply_cutting_command(&worker, id, command)
        .await
        .map_err(error)?;
    if let Some((master, warehouse)) = applied.receipt_scope {
        state.warehouse_events.notify_updated(&warehouse, "raw_material_stock");
        state.warehouse_events.invalidate_preparation_journal(&master);
    }
    let mut response = json!({"job": applied.job});
    if let Some(printer) = printer {
        let mut print = None;
        if let Some(barcode) = applied.label_barcode {
            match preparation.cutting_roll_label(id, &worker.ref_, &barcode).await {
                Ok(mut label) => {
                    label.printer = printer.printer;
                    label.print_mode = printer.print_mode;
                    match state.gscale.label_saved_material_receipt(&label, &barcode, true).await {
                        Ok(label) => print = Some(label),
                        Err(failure) => tracing::warn!(job_id = id, %failure, "Cutting label preparation failed"),
                    }
                }
                Err(failure) => tracing::warn!(job_id = id, ?failure, "Cutting label receipt lookup failed"),
            }
        }
        response["print"] = json!(print);
    }
    Ok(Json(response))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingRollLabel {
    barcode: String,
    printer: String,
    print_mode: String,
    driver_url: Option<String>,
}

pub(crate) async fn cutting_roll_label(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(input): Json<CuttingRollLabel>,
) -> Result<Json<MaterialReceiptPrintResponse>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let mut label = store(&state)?.cutting_roll_label(id, &worker.ref_, &input.barcode)
        .await.map_err(error)?;
    let local = input.driver_url.is_none();
    label.driver_url = input.driver_url.unwrap_or_default();
    label.printer = input.printer;
    label.print_mode = input.print_mode;
    state.gscale.label_saved_material_receipt(&label, &input.barcode, local)
        .await
        .map(Json)
        .map_err(|failure| {
            let status = match failure {
                GscaleServiceError::InvalidInput(_) => StatusCode::BAD_REQUEST,
                GscaleServiceError::NotConfigured(_) => StatusCode::SERVICE_UNAVAILABLE,
                _ => StatusCode::BAD_GATEWAY,
            };
            (status, Json(json!({"code": failure.code(), "error": failure.to_string()})))
        })
}
