use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Query, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::app::AppState;
use crate::core::auth::models::Principal;
use crate::error::AppError;
use crate::http::handlers::auth::{
    ErrorResponse, assigned_apparatus_labels, bearer_token, internal_error, session_error,
    with_avatar_proxy,
};

const AVATAR_BODY_LIMIT: usize = 5 * 1024 * 1024;

#[derive(Debug, Deserialize)]
pub struct AvatarViewQuery {
    token: Option<String>,
    ticket: Option<String>,
    v: Option<String>,
    role: Option<String>,
    #[serde(rename = "ref")]
    ref_: Option<String>,
}

pub async fn profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    method: Method,
    body: Bytes,
) -> Result<Json<Value>, (StatusCode, Json<ErrorResponse>)> {
    let token = bearer_token(&headers).ok_or_else(unauthorized)?;
    let principal = state.sessions.get(&token).await.map_err(session_error)?;

    match method {
        Method::GET => {
            let current = state.profiles.refresh(principal).await;
            state
                .sessions
                .update(&token, current.clone())
                .await
                .map_err(session_error)?;
            Ok(Json(
                profile_payload(&state, &headers, current, &token).await?,
            ))
        }
        Method::PUT => {
            let request: ProfileUpdateRequest = serde_json::from_slice(&body).map_err(|_| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse {
                        error: "invalid json",
                    }),
                )
            })?;
            let current = state
                .profiles
                .update_nickname(principal, &request.nickname)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "nickname update failed at profile boundary");
                    internal_error("nickname update failed")
                })?;
            state
                .sessions
                .update(&token, current.clone())
                .await
                .map_err(session_error)?;
            Ok(Json(
                profile_payload(&state, &headers, current, &token).await?,
            ))
        }
        _ => Err((
            StatusCode::METHOD_NOT_ALLOWED,
            Json(ErrorResponse {
                error: "method not allowed",
            }),
        )),
    }
}

pub async fn avatar_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    method: Method,
    body: Bytes,
) -> Result<Json<Value>, (StatusCode, Json<ErrorResponse>)> {
    if method != Method::POST {
        return Err((
            StatusCode::METHOD_NOT_ALLOWED,
            Json(ErrorResponse {
                error: "method not allowed",
            }),
        ));
    }
    let token = bearer_token(&headers).ok_or_else(unauthorized)?;
    let principal = state.sessions.get(&token).await.map_err(session_error)?;
    if body.len() > AVATAR_BODY_LIMIT {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "invalid multipart",
            }),
        ));
    }

    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    let Some(boundary) = multipart_boundary(content_type) else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "invalid multipart",
            }),
        ));
    };
    let Some(upload) = parse_avatar_multipart(&body, &boundary) else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "avatar is required",
            }),
        ));
    };

    let current = state
        .profiles
        .upload_avatar(
            principal,
            &upload.filename,
            &upload.content_type,
            upload.content,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "avatar upload failed at profile boundary");
            internal_error("avatar upload failed")
        })?;
    state
        .sessions
        .update(&token, current.clone())
        .await
        .map_err(session_error)?;
    Ok(Json(
        profile_payload(&state, &headers, current, &token).await?,
    ))
}

pub(crate) async fn profile_payload(
    state: &AppState,
    headers: &HeaderMap,
    principal: Principal,
    token: &str,
) -> Result<Value, (StatusCode, Json<ErrorResponse>)> {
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
                "warehouse scope lookup failed at profile boundary"
            );
            internal_error("warehouse scope lookup failed")
        })?;
    let mut value =
        serde_json::to_value(with_avatar_proxy(headers, principal, token)).map_err(|error| {
            tracing::error!(%error, "profile serialization failed at HTTP boundary");
            internal_error("profile serialization failed")
        })?;
    let Value::Object(object) = &mut value else {
        tracing::error!("profile serialization returned a non-object value");
        return Err(internal_error("profile serialization failed"));
    };
    object.insert("capabilities".to_string(), json!(capabilities));
    object.insert("assigned_apparatus".to_string(), json!(assigned_apparatus));
    object.insert(
        "assigned_apparatus_labels".to_string(),
        json!(assigned_apparatus_labels),
    );
    object.insert(
        "assigned_item_groups".to_string(),
        json!(assigned_item_groups),
    );
    object.insert(
        "assigned_warehouses".to_string(),
        json!(assigned_warehouses),
    );
    Ok(value)
}

pub async fn avatar_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AvatarViewQuery>,
) -> Response {
    if query.token.is_some() {
        return unauthorized().into_response();
    }
    let requested_role = query
        .role
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    let requested_ref = query
        .ref_
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if requested_role.is_some() != requested_ref.is_some() {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse {
                error: "role and ref are required together",
            }),
        )
            .into_response();
    }
    let header_token = bearer_token(&headers);
    let principal = if let Some(ticket) = query.ticket.as_deref() {
        let scope = crate::core::session::scoped_ticket::TicketScope::Avatar {
            profile: requested_role.zip(requested_ref),
            version: query.v.as_deref().unwrap_or_default(),
        };
        state.sessions.resolve_ticket(ticket, scope).await.and_then(|(digest, principal)| {
            if header_token.as_deref().is_some_and(|token| {
                crate::core::session::session_digest(token) != digest
            }) {
                return Err(AppError::Unauthorized);
            }
            Ok(principal)
        })
    } else if let Some(token) = header_token {
        state.sessions.get(&token).await
    } else {
        Err(AppError::Unauthorized)
    };
    let principal = match principal {
        Ok(principal) => principal,
        Err(AppError::Unauthorized) => return unauthorized().into_response(),
        Err(error) => {
            tracing::error!(%error, "session lookup failed while viewing avatar");
            return internal_error("session store failed").into_response();
        }
    };
    let file = match (requested_role, requested_ref) {
        (Some(role), Some(ref_)) => state.profiles.download_avatar_for_profile(role, ref_).await,
        _ => state.profiles.download_avatar(principal).await,
    };
    match file {
        Ok(Some(file)) => {
            let mut response = Body::from(file.body).into_response();
            response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
            if !file.content_type.trim().is_empty() {
                response.headers_mut().insert(
                    header::CONTENT_TYPE,
                    file.content_type
                        .parse()
                        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
                );
            }
            response
        }
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(ErrorResponse {
                error: "avatar fetch failed",
            }),
        )
            .into_response(),
    }
}

fn unauthorized() -> (StatusCode, axum::Json<ErrorResponse>) {
    (
        StatusCode::UNAUTHORIZED,
        axum::Json(ErrorResponse {
            error: "unauthorized",
        }),
    )
}

#[derive(Debug, Deserialize)]
pub struct ProfileUpdateRequest {
    pub nickname: String,
}

struct AvatarUpload {
    filename: String,
    content_type: String,
    content: Vec<u8>,
}

fn multipart_boundary(content_type: &str) -> Option<String> {
    content_type
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix("boundary="))
        .map(|value| value.trim_matches('"').to_string())
        .filter(|value| !value.is_empty())
}

fn parse_avatar_multipart(body: &[u8], boundary: &str) -> Option<AvatarUpload> {
    let marker = format!("--{boundary}").into_bytes();
    let mut offset = 0;
    while let Some(start) = find_bytes(&body[offset..], &marker) {
        let section_start = offset + start + marker.len();
        let Some(next) = find_bytes(&body[section_start..], &marker) else {
            break;
        };
        let mut section = &body[section_start..section_start + next];
        offset = section_start + next;
        section = trim_prefix(section, b"\r\n");
        section = trim_suffix(section, b"\r\n");
        section = trim_suffix(section, b"--");

        let Some(headers_end) = find_bytes(section, b"\r\n\r\n") else {
            continue;
        };
        let raw_headers = String::from_utf8_lossy(&section[..headers_end]);
        if !raw_headers.contains("name=\"avatar\"") {
            continue;
        }
        let raw_content = trim_suffix(&section[headers_end + 4..], b"\r\n");
        let mut filename = "avatar.png".to_string();
        let mut content_type = "image/png".to_string();
        for line in raw_headers.lines() {
            let lower = line.to_ascii_lowercase();
            if lower.starts_with("content-disposition:") {
                if let Some(value) = disposition_param(line, "filename") {
                    filename = value;
                }
            } else if lower.starts_with("content-type:") {
                content_type = line
                    .split_once(':')
                    .map(|(_, value)| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                    .unwrap_or(content_type);
            }
        }
        return Some(AvatarUpload {
            filename,
            content_type,
            content: raw_content.to_vec(),
        });
    }
    None
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn trim_prefix<'a>(value: &'a [u8], prefix: &[u8]) -> &'a [u8] {
    value.strip_prefix(prefix).unwrap_or(value)
}

fn trim_suffix<'a>(value: &'a [u8], suffix: &[u8]) -> &'a [u8] {
    value.strip_suffix(suffix).unwrap_or(value)
}

fn disposition_param(line: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}=\"");
    line.split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix(&prefix))
        .and_then(|rest| rest.split('"').next())
        .map(str::to_string)
        .filter(|value| !value.is_empty())
}

#[allow(dead_code)]
fn _profile_update_request_contract(_request: ProfileUpdateRequest) {}
