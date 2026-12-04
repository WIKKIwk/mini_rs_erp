use super::{ApiError, authorize, error, store};
use crate::{
    app::AppState,
    core::{auth::models::PrincipalRole, preparation::PreparationApparatusSettings},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;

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
        .save_apparatus_settings(&actor.ref_, &settings)
        .await
        .map_err(error)?;
    Ok(Json(json!({"ok": true})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkerRequirement {
    worker_required: bool,
}

pub(crate) async fn save_worker_requirement(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<WorkerRequirement>,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    store(&state)?
        .save_worker_requirement(&actor.ref_, input.worker_required)
        .await
        .map_err(error)?;
    Ok(Json(json!({"ok": true})))
}

pub(crate) async fn workers(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    let settings = store(&state)?
        .apparatus_settings(&actor.ref_)
        .await
        .map_err(error)?;
    if settings
        .as_ref()
        .and_then(|settings| settings["worker_required"].as_bool())
        != Some(true)
    {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({"error":"Ishchilar bo‘limi o‘chiq"})),
        ));
    }

    let scope = state.principal_assigned_apparatus(&actor).await;
    if scope.is_empty() {
        return Ok(Json(json!({"workers": []})));
    }
    let assignments = state
        .admin
        .role_assignments()
        .await
        .map_err(|_| error(crate::core::preparation::PreparationError::StoreFailed))?;
    let ids: BTreeSet<_> = assignments
        .into_iter()
        .filter(|row| {
            row.principal_role == PrincipalRole::Aparatchi
                && row.assigned_apparatus.iter().any(|id| scope.contains(id))
        })
        .map(|row| row.principal_ref)
        .collect();
    let mut workers = state
        .workers
        .workers_by_ids(&ids.into_iter().collect::<Vec<_>>())
        .await
        .map_err(|_| error(crate::core::preparation::PreparationError::StoreFailed))?;
    workers.sort_by_cached_key(|worker| (worker.name.to_lowercase(), worker.id.clone()));
    Ok(Json(json!({"workers": workers})))
}
