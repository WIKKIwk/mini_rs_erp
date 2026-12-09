use super::{ApiError, authorize, error, store};
use crate::{
    app::AppState,
    core::{
        auth::{
            access_codes::PREPARATION_WORKER_CODE_PREFIX, models::PrincipalRole,
            password::hash_password, service::normalize_phone,
        },
        preparation::PreparationError,
    },
    db::postgres_preparation::WorkerLoginChange,
};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, header},
    response::IntoResponse,
};
use serde::Deserialize;
use serde_json::{Value, json};

fn private_profile(body: Value) -> impl IntoResponse {
    ([(header::CACHE_CONTROL, "private, no-store")], Json(body))
}

pub(crate) async fn worker_login_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(worker): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let master = authorize(&state, &headers).await?;
    let (profile, _) = store(&state)?
        .worker_login_profile(&master.ref_, &worker, None)
        .await
        .map_err(error)?;
    let code = profile.access_code(&worker).map_err(error)?;
    Ok(private_profile(profile_response(profile, code)))
}

fn profile_response(profile: impl serde::Serialize, code: Option<String>) -> Value {
    let mut response = json!({"profile": profile});
    if let Some(code) = code {
        response["code"] = json!(code);
    }
    response
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum WorkerLoginRequest {
    Phone { phone: String },
    Generate,
    Disable,
}

pub(crate) async fn change_worker_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(worker): Path<String>,
    Json(input): Json<WorkerLoginRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let master = authorize(&state, &headers).await?;
    let preparation = store(&state)?;
    let change = match input {
        WorkerLoginRequest::Phone { phone } => {
            let phone = normalize_phone(&phone.replace([' ', '-', '(', ')'], ""))
                .map_err(|_| error(PreparationError::Invalid("Telefon raqami noto‘g‘ri")))?;
            WorkerLoginChange::Phone(phone)
        }
        WorkerLoginRequest::Generate => {
            preparation
                .worker_login_profile(&master.ref_, &worker, None)
                .await
                .map_err(error)?;
            let suffix = rand::random_range(0..10_000_000_000_u64);
            let code = format!("{PREPARATION_WORKER_CODE_PREFIX}{suffix:010}");
            let hash = hash_password(code.clone())
                .await
                .map_err(|_| error(PreparationError::StoreFailed))?;
            WorkerLoginChange::Code { hash, code }
        }
        WorkerLoginRequest::Disable => WorkerLoginChange::Disable,
    };
    let (profile, changed) = preparation
        .worker_login_profile(&master.ref_, &worker, Some(change))
        .await
        .map_err(error)?;
    if changed {
        state
            .sessions
            .delete_for_principal(&PrincipalRole::TayyorlovIshchisi, &worker)
            .await
            .map_err(|_| error(PreparationError::StoreFailed))?;
    }
    let code = profile.access_code(&worker).map_err(error)?;
    Ok(private_profile(profile_response(profile, code)))
}
