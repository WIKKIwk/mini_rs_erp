use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

use crate::app::AppState;
use crate::core::auth::models::{LoginRequest, LoginResponse, Principal, PrincipalRole};
use crate::core::auth::service::AuthError;
use crate::core::authz::Capability;
use crate::error::AppError;
use crate::core::session::scoped_ticket::{TicketScope, issue_ticket};

pub(crate) mod google;
pub(crate) mod credentials;
pub(crate) mod devices;

pub async fn login(
    State(state): State<AppState>,
    peer: devices::Peer,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<LoginResponse>, (StatusCode, Json<ErrorResponse>)> {
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let request: LoginRequest = parse_json(&body)?;
    let (principal, _guard) = state
        .auth
        .login_guarded(request.phone.trim(), request.code.trim())
        .await
        .map_err(login_error)?;
    finish_login(&state, &headers, principal, Some(request.code.trim()), peer).await
}

async fn finish_login(
    state: &AppState, headers: &HeaderMap, principal: Principal, code: Option<&str>, peer: devices::Peer,
) -> Result<Json<LoginResponse>, (StatusCode, Json<ErrorResponse>)> {
    let principal = state.profiles.refresh(principal).await;
    if principal.role == PrincipalRole::Qolipchi
        && !state
            .admin
            .principal_has_capability(&principal, Capability::QolipManage)
            .await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::Boyoqchi
        && !state
            .admin
            .principal_has_capability(&principal, Capability::BoyoqchiAccess)
            .await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::TayyorlovMasteri
        && !state
            .admin
            .principal_has_capability(&principal, Capability::PreparationAccess)
            .await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::HomashyoRezkachi
        && !state
            .admin
            .principal_has_capability(&principal, Capability::RawMaterialSplitAccess)
            .await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::SalesManager
        && !state
            .admin
            .principal_has_capability(&principal, Capability::SalesAccess)
            .await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::Brigader
        && !state
            .admin
            .principal_has_capability(&principal, Capability::BrigaderAccess)
            .await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::RezkaMaster
        && !state.admin.principal_has_capability(&principal, Capability::RezkaMasterAccess).await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::Metalayzer
        && !state
            .admin
            .principal_has_capability(&principal, Capability::MetalayzerAccess)
            .await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::Otk
        && !state.admin.principal_has_capability(&principal, Capability::OtkAccess).await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::Hr
        && !state.admin.principal_has_capability(&principal, Capability::HrAccess).await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::Director
        && !state.admin.principal_has_capability(&principal, Capability::DirectorAccess).await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    if principal.role == PrincipalRole::ChiqindiQabulchi
        && !state.admin.principal_has_capability(&principal, Capability::WasteReceive).await
    {
        return Err(login_error(AuthError::InvalidCredentials));
    }
    let werka_home = if principal.role == PrincipalRole::Werka {
        state.werka.home(20).await.map_err(|error| {
            tracing::error!(%error, "werka home lookup failed during login");
            internal_error("werka home lookup failed")
        })?
    } else {
        None
    };
    let capabilities = state.admin.principal_capability_codes(&principal).await;
    let assigned_apparatus = state.principal_assigned_apparatus(&principal).await;
    let assigned_apparatus_labels = assigned_apparatus_labels(state, &assigned_apparatus).await;
    let assigned_item_groups = state.admin.principal_assigned_item_groups(&principal).await;
    let assigned_warehouses = state
        .warehouses
        .assigned_warehouse_names(&principal)
        .await
        .map_err(|error| {
            tracing::error!(
                %error,
                role = ?principal.role,
                principal_ref = %principal.ref_,
                "warehouse scope lookup failed during login"
            );
            internal_error("warehouse scope lookup failed")
        })?;
    let mut device = devices::device(headers).unwrap_or_default();
    device.ip = peer.map(|addr| addr.0.ip().to_string()).unwrap_or_default();
    let token = state
        .sessions
        .create_with_device(principal.clone(), device, code)
        .await
        .map_err(session_error)?;

    if principal.role == PrincipalRole::TayyorlovIshchisi && let Some(code) = code {
        // A credential change may have committed between verification and token creation.
        let current = state.auth.login_preparation_worker(&principal.phone, crate::core::auth::service::Proof::Code(code)).await;
        if !matches!(current, Ok(ref worker) if worker.ref_ == principal.ref_) {
            state.sessions.delete(&token).await.map_err(session_error)?;
            return Err(login_error(current.err().unwrap_or(AuthError::InvalidCredentials)));
        }
    }

    Ok(Json(LoginResponse {
        profile: with_avatar_proxy(headers, principal, &token),
        token,
        capabilities,
        assigned_apparatus,
        assigned_apparatus_labels,
        assigned_item_groups,
        assigned_warehouses,
        werka_home,
    }))
}

pub(crate) async fn assigned_apparatus_labels(
    state: &AppState,
    assigned_apparatus: &[String],
) -> Vec<String> {
    if assigned_apparatus.is_empty() {
        return Vec::new();
    }
    let projections = match state.apparatus.list_runtime_projections().await {
        Ok(projections) => projections,
        Err(error) => {
            tracing::warn!(%error, "apparatus labels lookup failed at auth boundary");
            return Vec::new();
        }
    };
    let labels_by_id = projections
        .into_iter()
        .map(|projection| {
            (
                projection.apparatus_id.to_string(),
                projection.display.display_name,
            )
        })
        .collect::<BTreeMap<_, _>>();

    assigned_apparatus
        .iter()
        .filter_map(|id| labels_by_id.get(id))
        .map(|label| label.trim())
        .filter(|label| !label.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

pub async fn logout(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
) -> Result<Json<OkResponse>, (StatusCode, Json<ErrorResponse>)> {
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let token = bearer_token(&headers).ok_or_else(unauthorized)?;
    state.sessions.delete(&token).await.map_err(session_error)?;

    Ok(Json(OkResponse { ok: true }))
}

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Principal>, (StatusCode, Json<ErrorResponse>)> {
    let token = bearer_token(&headers).ok_or_else(unauthorized)?;
    let mut principal = state.sessions.get(&token).await.map_err(session_error)?;
    principal = state.profiles.refresh(principal).await;
    state
        .sessions
        .update_with_device(&token, principal.clone(), devices::device(&headers))
        .await
        .map_err(session_error)?;

    Ok(Json(with_avatar_proxy(&headers, principal, &token)))
}

pub fn bearer_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?;
    let token = raw.strip_prefix("Bearer ")?.trim();

    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

pub(crate) fn with_avatar_proxy(
    headers: &HeaderMap,
    mut principal: Principal,
    token: &str,
) -> Principal {
    if principal.ref_.trim().is_empty() || principal.avatar_url.trim().is_empty() {
        return principal;
    }

    let Some(host) = headers
        .get(axum::http::header::HOST)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return principal;
    };

    let version = avatar_version(&principal.avatar_url);
    let ticket = issue_ticket(token, TicketScope::Avatar { profile: None, version });
    principal.avatar_url = format!(
        "{}://{}/v1/mobile/profile/avatar/view?ticket={ticket}&v={}",
        request_scheme(headers), host, urlencoding::encode(version)
    );
    principal
}

pub(crate) fn profile_avatar_proxy_url(
    headers: &HeaderMap,
    avatar_url: &str,
    role_key: &str,
    principal_ref: &str,
    token: &str,
) -> Option<String> {
    if avatar_url.trim().is_empty()
        || role_key.trim().is_empty()
        || principal_ref.trim().is_empty()
        || token.trim().is_empty()
    {
        return None;
    }
    let host = headers
        .get(axum::http::header::HOST)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    let version = avatar_version(avatar_url);
    let scope = TicketScope::Avatar { profile: Some((role_key, principal_ref)), version };
    let ticket = issue_ticket(token, scope);
    Some(format!(
        "{}://{}/v1/mobile/profile/avatar/view?role={}&ref={}&ticket={ticket}&v={}",
        request_scheme(headers),
        host,
        urlencoding::encode(role_key.trim()),
        urlencoding::encode(principal_ref.trim()),
        urlencoding::encode(version)
    ))
}

fn avatar_version(avatar_url: &str) -> &str {
    avatar_url
        .trim()
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("avatar")
}

fn request_scheme(headers: &HeaderMap) -> &str {
    if headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| value.eq_ignore_ascii_case("https"))
        .is_some()
    {
        return "https";
    }

    if headers
        .get("cf-visitor")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_ascii_lowercase().contains("\"scheme\":\"https\""))
        .unwrap_or(false)
    {
        return "https";
    }

    let host = headers
        .get(axum::http::header::HOST)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .unwrap_or_default();
    if is_public_host(host) {
        return "https";
    }

    "http"
}

fn is_public_host(host: &str) -> bool {
    let host = host.trim().trim_matches(['[', ']']).to_ascii_lowercase();
    if host.is_empty()
        || host == "localhost"
        || host.starts_with("localhost:")
        || host.starts_with("127.")
        || host.starts_with("10.")
        || host.starts_with("192.168.")
        || (16..=31).any(|octet| host.starts_with(&format!("172.{octet}.")))
    {
        return false;
    }

    host.parse::<std::net::IpAddr>().is_err()
}

fn unauthorized() -> (StatusCode, Json<ErrorResponse>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(ErrorResponse {
            error: "unauthorized",
        }),
    )
}

pub(crate) fn internal_error(error: &'static str) -> (StatusCode, Json<ErrorResponse>) {
    tracing::error!(error = %error, "request failed at HTTP boundary");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ErrorResponse { error }),
    )
}

pub(crate) fn session_error(error: AppError) -> (StatusCode, Json<ErrorResponse>) {
    match error {
        AppError::Unauthorized => unauthorized(),
        error => {
            tracing::error!(%error, "session dependency failed at HTTP boundary");
            internal_error("session store failed")
        }
    }
}

fn method_not_allowed() -> (StatusCode, Json<ErrorResponse>) {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        Json(ErrorResponse {
            error: "method not allowed",
        }),
    )
}

fn bad_request(error: &'static str) -> (StatusCode, Json<ErrorResponse>) {
    (StatusCode::BAD_REQUEST, Json(ErrorResponse { error }))
}

fn parse_json<T: DeserializeOwned>(body: &[u8]) -> Result<T, (StatusCode, Json<ErrorResponse>)> {
    serde_json::from_slice(body).map_err(|_| bad_request("invalid json"))
}

fn login_error(error: AuthError) -> (StatusCode, Json<ErrorResponse>) {
    match error {
        AuthError::InvalidCredentials | AuthError::InvalidRole => (
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                error: "invalid credentials",
            }),
        ),
        AuthError::TooManyAttempts => (
            StatusCode::TOO_MANY_REQUESTS,
            Json(ErrorResponse {
                error: "too many login attempts; try again later",
            }),
        ),
        AuthError::Internal => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "internal error",
            }),
        ),
    }
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: &'static str,
}

#[derive(Serialize)]
pub struct OkResponse {
    pub ok: bool,
}

#[allow(dead_code)]
fn _login_response_contract(_response: LoginResponse) {}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue};

    use super::{is_public_host, profile_avatar_proxy_url, with_avatar_proxy};
    use crate::core::auth::models::{Principal, PrincipalRole};

    #[test]
    fn supplier_avatar_uses_scoped_ticket_url() {
        let mut headers = HeaderMap::new();
        headers.insert("host", HeaderValue::from_static("mobile.test"));

        let principal = with_avatar_proxy(
            &headers,
            Principal {
                role: PrincipalRole::Supplier,
                display_name: "Supplier".to_string(),
                legal_name: "Supplier".to_string(),
                ref_: "SUP-001".to_string(),
                phone: "+998901234567".to_string(),
                avatar_url: "http://files.test/files/avatar.png".to_string(),
            },
            "abc token",
        );

        assert!(principal.avatar_url.starts_with("https://mobile.test/v1/mobile/profile/avatar/view?ticket="));
        assert!(principal.avatar_url.ends_with("&v=avatar.png"));
        assert!(!principal.avatar_url.contains("token="));
    }

    #[test]
    fn local_avatar_uses_http_proxy_url() {
        let mut headers = HeaderMap::new();
        headers.insert("host", HeaderValue::from_static("127.0.0.1:18081"));

        let principal = with_avatar_proxy(
            &headers,
            Principal {
                role: PrincipalRole::Admin,
                display_name: "Admin".to_string(),
                legal_name: "Admin".to_string(),
                ref_: "admin".to_string(),
                phone: "+998901234567".to_string(),
                avatar_url: "local://profile_avatars/admin/admin/avatar.jpg".to_string(),
            },
            "token",
        );

        assert!(principal.avatar_url.starts_with("http://127.0.0.1:18081/v1/mobile/profile/avatar/view?ticket="));
        assert!(principal.avatar_url.ends_with("&v=avatar.jpg"));
        assert!(!principal.avatar_url.contains("token="));
    }

    #[test]
    fn another_profile_avatar_url_contains_vault_identity_and_version() {
        let mut headers = HeaderMap::new();
        headers.insert("host", HeaderValue::from_static("mobile.test"));

        let url = profile_avatar_proxy_url(
            &headers,
            "local://profile_avatars/aparatchi/worker_1/abc123.jpg",
            "aparatchi",
            "worker_1",
            "viewer token",
        )
        .expect("proxy url");

        assert!(url.starts_with("https://mobile.test/v1/mobile/profile/avatar/view?role=aparatchi&ref=worker_1&ticket="));
        assert!(url.ends_with("&v=abc123.jpg"));
        assert!(!url.contains("token="));
    }

    #[test]
    fn private_172_hosts_are_not_public() {
        assert!(!is_public_host("172.16.0.1:3000"));
        assert!(!is_public_host("172.31.255.255:8080"));
    }
}
