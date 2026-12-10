use super::{ApiError, authorize, authorize_admin, error, store};
use crate::{
    app::AppState,
    core::{
        auth::models::{Principal, PrincipalRole},
        preparation::{
            PreparationApparatusSettings, PreparationApparatusSettingsPatch, PreparationError,
        },
    },
};
use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub(crate) async fn apparatus_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    let settings = store(&state)?
        .apparatus_settings(&actor.ref_)
        .await
        .map_err(error)?;
    Ok(Json(json!({"settings": settings})))
}

pub(crate) async fn save_apparatus_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(settings): Json<PreparationApparatusSettings>,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    store(&state)?
        .save_apparatus_settings(&actor.ref_, settings)
        .await
        .map_err(error)?;
    Ok(Json(json!({"ok": true})))
}

pub(crate) async fn patch_apparatus_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(settings): Json<PreparationApparatusSettingsPatch>,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    if settings.worker_required.is_none() && settings.rezka_apparatus_enabled.is_none() {
        return Err(error(PreparationError::Invalid("Sozlama yuborilmadi")));
    }
    store(&state)?
        .patch_apparatus_settings(&actor.ref_, settings)
        .await
        .map_err(error)?;
    Ok(Json(json!({"ok": true})))
}

pub(crate) async fn workers(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    let members = store(&state)?
        .team_workers(&actor.ref_)
        .await
        .map_err(error)?;
    let workers: Vec<_> = members.iter().map(|member| member.worker()).collect();
    let renameable_worker_ids: Vec<_> = members
        .iter()
        .filter(|member| member.preparation_only)
        .map(|member| &member.id)
        .collect();
    let editable_worker_ids: Vec<_> = members.iter().map(|member| &member.id).collect();
    Ok(Json(json!({
        "workers": workers,
        "editable_worker_ids": editable_worker_ids,
        "renameable_worker_ids": renameable_worker_ids,
        "login_worker_ids": members.iter().filter(|member| member.can_manage_login)
            .map(|member| &member.id).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkerCreate {
    request_id: String,
    name: String,
    level: String,
}

pub(crate) async fn create_worker(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<WorkerCreate>,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    let worker = store(&state)?
        .create_worker(
            &actor.ref_,
            input.request_id.trim(),
            &input.name,
            &input.level,
        )
        .await
        .map_err(error)?;
    Ok(Json(json!({"worker": worker})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkerUpdate {
    name: Option<String>,
    level: Option<String>,
}

pub(crate) async fn update_worker(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(worker_id): Path<String>,
    Json(input): Json<WorkerUpdate>,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    let worker = store(&state)?
        .update_worker(
            &actor.ref_,
            &worker_id,
            input.name.as_deref(),
            input.level.as_deref(),
        )
        .await
        .map_err(error)?;
    Ok(Json(json!({"worker": worker})))
}

async fn authorize_team_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Principal, ApiError> {
    let actor = authorize_admin(state, headers).await?;
    if actor.role != PrincipalRole::Admin {
        return Err(error(PreparationError::Forbidden));
    }
    Ok(actor)
}

pub(crate) async fn admin_preparation_teams(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    authorize_team_admin(&state, &headers).await?;
    let teams = store(&state)?.preparation_teams().await.map_err(error)?;
    Ok(Json(json!(teams)))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TeamWorkerAssignment {
    master_ref: String,
    expected_team_id: Option<i64>,
    level: String,
}

pub(crate) async fn admin_assign_team_worker(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(worker_id): Path<String>,
    Json(input): Json<TeamWorkerAssignment>,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize_team_admin(&state, &headers).await?;
    store(&state)?
        .assign_team_worker(
            &actor.ref_,
            &worker_id,
            &input.master_ref,
            input.expected_team_id,
            &input.level,
        )
        .await
        .map_err(error)?;
    Ok(Json(json!({"ok": true})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TeamMasterAssignment {
    master_ref: String,
    expected_master_ref: Option<String>,
}

pub(crate) async fn admin_replace_team_master(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(team_id): Path<i64>,
    Json(input): Json<TeamMasterAssignment>,
) -> Result<Json<Value>, ApiError> {
    authorize_team_admin(&state, &headers).await?;
    store(&state)?
        .replace_team_master(
            team_id,
            input.expected_master_ref.as_deref(),
            &input.master_ref,
        )
        .await
        .map_err(error)?;
    Ok(Json(json!({"ok": true})))
}
