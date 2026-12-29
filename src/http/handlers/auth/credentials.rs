use super::*;
use crate::core::auth::{
    credentials::{Change, ChangeError, clean_phone, valid_new_code},
    password::hash_password,
    service::{normalize_phone, requires_numeric_access_code},
};
use sha2::{Digest, Sha256};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    code: String,
    phone: Option<String>,
    new_code: Option<String>,
}

pub(crate) async fn change(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<LoginResponse>, (StatusCode, Json<ErrorResponse>)> {
    let token = bearer_token(&headers).ok_or_else(unauthorized)?;
    let actor = state.sessions.get(&token).await.map_err(session_error)?;
    let denied = || {
        (
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                error: "current_code_invalid",
            }),
        )
    };
    if actor.ref_.trim().is_empty() || !requires_numeric_access_code(&actor.role) {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                error: "credentials_forbidden",
            }),
        ));
    }
    let input: Input = parse_json(&body)?;
    let code = input.code.trim();
    let old_phone = normalize_phone(&actor.phone).map_err(|_| denied())?;
    let phone = match input.phone {
        Some(raw) => clean_phone(&raw).ok_or_else(|| bad_request("invalid_phone"))?,
        None => old_phone.clone(),
    };
    if input.new_code.is_none() && phone == old_phone {
        return Err(bad_request("no_change"));
    }
    if input
        .new_code
        .as_ref()
        .is_some_and(|new| !valid_new_code(code, new))
    {
        return Err(bad_request("invalid_new_code"));
    }
    let store = state
        .credentials
        .as_ref()
        .ok_or_else(|| internal_error("credentials_unavailable"))?;
    let auth_error = |err| match err {
        AuthError::InvalidCredentials | AuthError::InvalidRole => denied(),
        _ => login_error(err),
    };
    // Capture the pre-verification hash for a compare-and-set against concurrent resets.
    let old_hash = state
        .auth
        .credential_hash(&actor)
        .await
        .map_err(auth_error)?;
    let (confirmed, _guard) = state
        .auth
        .login_guarded(&old_phone, code)
        .await
        .map_err(auth_error)?;
    if confirmed.ref_ != actor.ref_ || confirmed.role != actor.role {
        return Err(denied());
    }
    let new_hash = match input.new_code {
        Some(value) => Some(
            hash_password(value)
                .await
                .map_err(|_| internal_error("credentials_unavailable"))?,
        ),
        None => None,
    };
    let change = Change {
        id: actor.ref_.clone(),
        role: actor.role,
        phone,
        old_phone,
        old_hash,
        new_hash,
    };
    let store_error = |e| match e {
        ChangeError::Duplicate => (
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                error: "phone_in_use",
            }),
        ),
        ChangeError::Stale => (
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                error: "credentials_changed",
            }),
        ),
        ChangeError::Unavailable => internal_error("credentials_unavailable"),
    };
    let commit = store.prepare(&change).await.map_err(store_error)?;
    {
        // Invalid input or a phone collision leaves every session intact.
        // If revocation fails, drop the uncommitted change.
        let _rotation = state
            .sessions
            .revoke_for_credential_change(&token, &actor)
            .await
            .map_err(session_error)?;
        commit.await.map_err(store_error)?;
    }

    // Never replay this write on an expired session if the mutation already committed.
    let sign_in = || {
        (
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                error: "credentials_saved_sign_in",
            }),
        )
    };
    let version = Sha256::digest(
        change
            .new_hash
            .as_ref()
            .unwrap_or(&change.old_hash)
            .as_bytes(),
    );
    let resolve = || {
        state
            .auth
            .linked_principal(change.role, &change.id, &change.phone, &version)
    };
    let principal = resolve().await.map_err(|_| sign_in())?;
    let result = finish_login(&state, &headers, principal, None, None)
        .await
        .map_err(|_| sign_in())?;
    if resolve().await.is_err() {
        state
            .sessions
            .delete(&result.0.token)
            .await
            .map_err(session_error)?;
        return Err(sign_in());
    }
    Ok(result)
}
