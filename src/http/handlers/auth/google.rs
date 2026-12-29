use super::{
    ErrorResponse, bearer_token, finish_login, login_error, parse_json, session_error, unauthorized,
};
use crate::{
    app::AppState,
    core::auth::{
        google::{GoogleAuth, GoogleError, Identity, Link},
        models::Principal,
        service::{AuthError, normalize_phone},
    },
};
use axum::{
    Json,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};

type Error = (StatusCode, Json<ErrorResponse>);
type Result<T> = std::result::Result<T, Error>;

fn error(status: StatusCode, error: &'static str) -> Error {
    (status, Json(ErrorResponse { error }))
}
fn google_error(reason: GoogleError) -> Error {
    match reason {
        GoogleError::Invalid => error(StatusCode::UNAUTHORIZED, "google_invalid_token"),
        GoogleError::Unavailable => error(StatusCode::SERVICE_UNAVAILABLE, "google_unavailable"),
    }
}
fn configured(state: &AppState) -> Result<&GoogleAuth> {
    state
        .google_auth
        .as_ref()
        .ok_or_else(|| error(StatusCode::SERVICE_UNAVAILABLE, "google_not_configured"))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Login {
    id_token: String,
    link_id: Option<String>,
}

pub(crate) async fn login(
    State(state): State<AppState>,
    peer: super::devices::Peer,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>> {
    let google = configured(&state)?;
    let request: Login = parse_json(&body)?;
    let identity = google
        .verifier
        .verify(&request.id_token)
        .await
        .map_err(google_error)?;
    login_linked(
        &state,
        &headers,
        google,
        &identity,
        request.link_id.as_deref(),
        peer,
    )
    .await
}

async fn resolve(state: &AppState, link: &Link) -> std::result::Result<Principal, AuthError> {
    state
        .auth
        .linked_principal(link.role, &link.id, &link.phone, &link.version)
        .await
}

async fn login_linked(
    state: &AppState,
    headers: &HeaderMap,
    google: &GoogleAuth,
    identity: &Identity,
    selected: Option<&str>,
    peer: super::devices::Peer,
) -> Result<Json<Value>> {
    let mut matches = Vec::new();
    for link in google
        .links
        .for_subject(&identity.sub)
        .await
        .map_err(google_error)?
    {
        if link.subject != identity.sub || selected.is_some_and(|id| id != link.revision) {
            continue;
        }
        match resolve(state, &link).await {
            Ok(principal) => matches.push((link, principal)),
            Err(AuthError::InvalidCredentials | AuthError::InvalidRole) => continue,
            Err(e) => return Err(login_error(e)),
        }
    }
    if matches.len() > 1 {
        let profiles: Vec<_> = matches
            .iter()
            .map(|(link, p)| {
                json!({
                    "link_id": link.revision, "name": p.display_name, "role": p.role,
                })
            })
            .collect();
        return Ok(Json(json!({"profiles": profiles})));
    }
    let denied = || error(StatusCode::FORBIDDEN, "google_not_linked");
    let (link, principal) = matches.pop().ok_or_else(denied)?;
    let Json(response) = finish_login(state, headers, principal, None, peer).await?;
    // A concurrent unlink, credential reset or reassignment must not leave a
    // usable new session. Recheck both the binding and current directory.
    let check = async {
        let current = google
            .links
            .for_profile(link.role, &link.id)
            .await
            .map_err(google_error)?;
        if current.as_ref() != Some(&link) {
            return Err(denied());
        }
        resolve(state, &link).await.map_err(login_error)?;
        state
            .sessions
            .get(&response.token)
            .await
            .map_err(session_error)?;
        Ok(())
    }
    .await;
    if let Err(reason) = check {
        state
            .sessions
            .delete(&response.token)
            .await
            .map_err(session_error)?;
        return Err(reason);
    }
    let mut payload = json!(response);
    payload["google_link_id"] = json!(link.revision);
    Ok(Json(payload))
}

async fn actor(state: &AppState, headers: &HeaderMap) -> Result<Principal> {
    let token = bearer_token(headers).ok_or_else(unauthorized)?;
    state.sessions.get(&token).await.map_err(session_error)
}

pub(crate) async fn status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>> {
    let principal = actor(&state, &headers).await?;
    let google = configured(&state)?;
    let current = google
        .links
        .for_profile(principal.role, &principal.ref_)
        .await
        .map_err(google_error)?;
    let Some(link) = current else {
        return Ok(Json(json!({"email":null,"revision":null})));
    };
    let version = state
        .auth
        .credential_version(&principal)
        .await
        .map_err(login_error)?;
    let active = link.version == version
        && normalize_phone(&principal.phone).ok().as_ref() == Some(&link.phone);
    Ok(Json(
        json!({"email":active.then_some(link.email), "revision":link.revision}),
    ))
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Change {
    Link {
        code: String,
        id_token: String,
        revision: Option<String>,
    },
    Unlink {
        code: String,
        revision: String,
    },
}

pub(crate) async fn change(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>> {
    let principal = actor(&state, &headers).await?;
    let google = configured(&state)?;
    let change: Change = parse_json(&body)?;
    let code = match &change {
        Change::Link { code, .. } | Change::Unlink { code, .. } => code,
    };
    let phone = normalize_phone(&principal.phone).map_err(login_error)?;
    let version = state
        .auth
        .credential_version(&principal)
        .await
        .map_err(login_error)?;
    // Reuse the phone login throttle. A different profile on the same phone is
    // never authority to modify the current profile.
    let bad_code = || error(StatusCode::FORBIDDEN, "google_code_required");
    let (confirmed, _guard) =
        state
            .auth
            .login_guarded(&phone, code)
            .await
            .map_err(|e| match e {
                AuthError::InvalidCredentials | AuthError::InvalidRole => bad_code(),
                _ => login_error(e),
            })?;
    if confirmed.role != principal.role
        || confirmed.ref_ != principal.ref_
        || principal.ref_.is_empty()
    {
        return Err(bad_code());
    }
    let conflict = || error(StatusCode::CONFLICT, "google_link_changed");
    match change {
        Change::Link {
            id_token, revision, ..
        } => {
            let identity = google
                .verifier
                .verify(&id_token)
                .await
                .map_err(|e| match e {
                    // Only ERP session failures trigger the mobile 401 retry.
                    GoogleError::Invalid => error(StatusCode::BAD_REQUEST, "google_invalid_token"),
                    GoogleError::Unavailable => google_error(e),
                })?;
            let link = Link {
                role: confirmed.role,
                id: confirmed.ref_,
                phone,
                version,
                subject: identity.sub,
                email: identity.email,
                revision: format!("{:032x}", rand::random::<u128>()),
            };
            let current = actor(&state, &headers).await?;
            if current.role != link.role
                || current.ref_ != link.id
                || state
                    .auth
                    .credential_version(&current)
                    .await
                    .map_err(login_error)?
                    != link.version
            {
                return Err(conflict());
            }
            if !google
                .links
                .save(&link, revision.as_deref())
                .await
                .map_err(google_error)?
            {
                return Err(conflict());
            }
            Ok(Json(json!({"email":link.email, "revision":link.revision})))
        }
        Change::Unlink { revision, .. } => {
            actor(&state, &headers).await?;
            if !google
                .links
                .remove(confirmed.role, &confirmed.ref_, &revision)
                .await
                .map_err(google_error)?
            {
                return Err(conflict());
            }
            Ok(Json(json!({"email":null, "revision":null})))
        }
    }
}
