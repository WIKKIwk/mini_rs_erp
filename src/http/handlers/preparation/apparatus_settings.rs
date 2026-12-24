use crate::core::raw_material_split::machines;
use super::{ApiError, authorize, authorize_admin, error, store};
use crate::db::postgres_preparation::workers::{WorkerApparatus, configured_rezka};
use crate::core::raw_material_split::guided::RezkaSetup;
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
    extract::{Path, Query, State},
    http::HeaderMap,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SettingsQuery {
    master_ref: Option<String>,
    section_id: Option<String>,
}

impl SettingsQuery {
    async fn owner(&self, state: &AppState, headers: &HeaderMap) -> Result<String, ApiError> {
        match (&self.master_ref, &self.section_id) {
            (None, None) => Ok(authorize(state, headers).await?.ref_),
            (Some(id), Some(_)) => Ok(super::director_master(state, headers, id).await?.ref_),
            _ => Err(error(PreparationError::Forbidden)),
        }
    }
}

pub(crate) async fn apparatus_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(scope): Query<SettingsQuery>,
) -> Result<Json<Value>, ApiError> {
    let owner = scope.owner(&state, &headers).await?;
    let locked = store(&state)?.section_access(&owner, scope.section_id.as_deref()).await.map_err(error)?;
    let mut settings = store(&state)?
        .apparatus_settings(&owner)
        .await
        .map_err(error)?;
    if let Some(settings) = &mut settings
        && let Ok(mut setup) = serde_json::from_value::<RezkaSetup>(settings["rezka_setup"].clone())
    {
        setup.use_preparation_apparatus();
        settings["rezka_machines"] = json!(machines::machines(settings, &setup));
        settings["rezka_setup"] = json!(setup);
    }
    let mut settings = settings.unwrap_or_else(|| json!({}));
    if settings.get("roll_limits").is_none() {
        settings["roll_limits"] = crate::core::preparation::default_roll_limits();
    }
    settings["director_locked"] = json!(locked && scope.section_id.is_none());
    Ok(Json(json!({"settings": settings})))
}

pub(crate) async fn save_apparatus_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(scope): Query<SettingsQuery>,
    Json(settings): Json<PreparationApparatusSettings>,
) -> Result<Json<Value>, ApiError> {
    let owner = scope.owner(&state, &headers).await?;
    store(&state)?
        .save_apparatus_settings(&owner, settings, scope.section_id.as_deref())
        .await
        .map_err(error)?;
    Ok(Json(json!({"ok": true})))
}

pub(crate) async fn patch_apparatus_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(scope): Query<SettingsQuery>,
    Json(mut settings): Json<PreparationApparatusSettingsPatch>,
) -> Result<Json<Value>, ApiError> {
    let owner = scope.owner(&state, &headers).await?;
    if settings.queue_policy.is_none()
        && settings.worker_required.is_none()
        && settings.cpp_apparatus_enabled.is_none()
        && settings.rezka_apparatus_enabled.is_none()
        && settings.rezka_diameter_enabled.is_none()
        && settings.rezka_setup.is_none()
        && settings.metalayzer_machine.is_none()
        && settings.rezka_machine.is_none()
    {
        return Err(error(PreparationError::Invalid("Sozlama yuborilmadi")));
    }
    if let Some(setup) = &mut settings.rezka_setup {
        if setup.small.max_width_mm > RezkaSetup::SMALL_MAX_WIDTH_MM {
            return Err(error(PreparationError::Invalid("Kichik Rezkaning maksimal kirish eni 1600 mm.")));
        }
        setup.use_preparation_apparatus();
        if !setup.valid() {
            return Err(error(PreparationError::Invalid(
                "Katta Rezkaning kirish eni Kichik Rezkadan katta bo‘lishi kerak.",
            )));
        }
    }
    store(&state)?
        .patch_scoped_settings(&owner, settings, scope.section_id.as_deref())
        .await
        .map_err(error)?;
    Ok(Json(json!({"ok": true})))
}

pub(crate) async fn rezka_machines(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    if let Some(settings) = store(&state)?.apparatus_settings(&actor.ref_).await.map_err(error)?
        && let Some(setup) = configured_rezka(&settings) {
        let items: Vec<_> = machines::machines(&settings, &setup).into_iter().filter(|m| m.active)
            .map(|m| json!({"id":m.apparatus_id,"name":m.name,"max_width_mm":m.max_width_mm,"stage":m.stage})).collect();
        return Ok(Json(json!({"items":items})));
    }
    Ok(Json(json!({"items": [
        {"id": RezkaSetup::LARGE_APPARATUS_ID, "name": "Katta Rezka", "max_width_mm": null},
        {"id": RezkaSetup::SMALL_APPARATUS_ID, "name": "Kichik Rezka", "max_width_mm": RezkaSetup::SMALL_MAX_WIDTH_MM}
    ]})))
}

#[derive(Deserialize)]
pub(crate) struct LegacyRezkaQuery {
    barcode: String,
}

pub(crate) async fn legacy_rezka_layout(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LegacyRezkaQuery>,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    store(&state)?.legacy_rezka_layout(&actor.ref_, &query.barcode, None).await.map(Json).map_err(error)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LegacyRezkaConfirmation {
    barcode: String,
    revision: String,
    lane_order: Vec<String>,
}

pub(crate) async fn confirm_legacy_rezka_layout(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<LegacyRezkaConfirmation>,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    store(&state)?.legacy_rezka_layout(
        &actor.ref_, &input.barcode, Some((&input.revision, &input.lane_order)),
    ).await.map(Json).map_err(error)
}

pub(crate) async fn workers(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    let store = store(&state)?;
    let members = store
        .team_workers(&actor.ref_)
        .await
        .map_err(error)?;
    let settings = store.apparatus_settings(&actor.ref_).await.map_err(error)?;
    let rezka_configured = settings.as_ref().and_then(configured_rezka).is_some();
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
        "apparatus_by_worker": members.iter().filter(|member| member.preparation_only)
            .map(|member| (&member.id, &member.apparatus)).collect::<std::collections::BTreeMap<_, _>>(),
        "rezka_configured": rezka_configured,
        "metalayzer_machines": settings.as_ref().and_then(|s| s.get("metalayzer_machines")),
        "rezka_machines": settings.as_ref().and_then(|s| configured_rezka(s).map(|setup| machines::machines(s,&setup))).unwrap_or_default(),
        "machine_by_worker": members.iter().filter(|m| m.preparation_only).filter_map(|m| {
            let id = m.rezka_machine_id.as_deref().or_else(|| machines::default_id(m.apparatus.as_deref()?))?;
            Some((&m.id,id))
        }).collect::<std::collections::BTreeMap<_,_>>(),
    })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkerApparatusUpdate {
    apparatus: WorkerApparatus,
    apparatus_id: Option<String>,
}

pub(crate) async fn set_worker_apparatus(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(worker_id): Path<String>,
    Json(input): Json<WorkerApparatusUpdate>,
) -> Result<Json<Value>, ApiError> {
    let actor = authorize(&state, &headers).await?;
    store(&state)?.assign_worker_machine(&actor.ref_, &worker_id, input.apparatus, input.apparatus_id.as_deref())
        .await.map_err(error)?;
    Ok(Json(json!({"apparatus": input.apparatus.as_str()})))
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
