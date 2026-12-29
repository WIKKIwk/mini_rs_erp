use super::*;
use crate::core::session::{
    manager::devices::{Action, ResultView},
    models::DeviceInfo,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

pub(super) type Peer = Option<axum::Extension<std::net::SocketAddr>>;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Client {
    id: String,
    model: String,
    os: String,
    app_version: String,
}

// Missing or malformed optional metadata must not lock out an older client.
pub(crate) fn device(headers: &HeaderMap) -> Option<DeviceInfo> {
    let value = headers.get("x-accord-device")?.as_bytes();
    if value.len() > 2048 {
        return None;
    }
    let client: Client = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(value).ok()?).ok()?;
    if !(16..=80).contains(&client.id.len())
        || !client
            .id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        || [&client.model, &client.os, &client.app_version]
            .iter()
            .any(|s| s.len() > 160 || s.chars().any(char::is_control))
    {
        return None;
    }
    Some(DeviceInfo {
        id: client.id,
        model: client.model,
        os: client.os,
        app_version: client.app_version,
        ..Default::default()
    })
}

pub(crate) async fn manage(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<ResultView>, (StatusCode, Json<ErrorResponse>)> {
    let token = bearer_token(&headers).ok_or_else(unauthorized)?;
    let principal = state.sessions.get(&token).await.map_err(session_error)?;
    if principal.role != PrincipalRole::Admin || principal.ref_.trim().is_empty() {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                error: "admin_required",
            }),
        ));
    }
    let action = match method {
        Method::GET => Action::List,
        Method::POST => parse_json(&body)?,
        _ => return Err(method_not_allowed()),
    };
    if let Action::Rename { name, .. } = &action
        && (name.trim().is_empty()
            || name.chars().count() > 64
            || name.chars().any(char::is_control))
    {
        return Err(bad_request("invalid_device_name"));
    }
    state
        .sessions
        .manage_devices(&token, action)
        .await
        .map_err(session_error)?
        .map(Json)
        .ok_or((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "session_not_found",
            }),
        ))
}
