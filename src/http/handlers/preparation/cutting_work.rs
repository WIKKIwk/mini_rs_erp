use super::{ApiError, authorize, error, store};
use crate::{
    app::AppState,
    core::{
        auth::models::{Principal, PrincipalRole},
        preparation::{
            PreparationError,
            cutting_work::{CuttingCommand, CuttingPlanRequest},
        },
    },
};
use crate::db::postgres_preparation::cutting_work::{
    CompletedCuttingPage, CuttingPlanEdit, CuttingSequenceMove, CuttingWorkMap,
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
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let jobs = store(&state)?
        .cutting_queue(&worker.ref_)
        .await
        .map_err(error)?;
    Ok(Json(json!({"jobs": jobs})))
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
    let job = store(&state)?
        .apply_cutting_command(&worker.ref_, id, command)
        .await
        .map_err(error)?;
    Ok(Json(json!({"job": job})))
}
