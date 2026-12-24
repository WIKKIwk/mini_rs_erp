use super::*;

pub(in crate::http::handlers::admin) async fn authorize_capability(
    state: &AppState,
    headers: &HeaderMap,
    capability: Capability,
) -> Result<Principal, AdminError> {
    let principal = authenticated_principal(state, headers).await?;
    require_capability(state, &principal, capability).await?;
    Ok(principal)
}

pub(in crate::http::handlers::admin) async fn authorize_any_capability(
    state: &AppState,
    headers: &HeaderMap,
    capabilities: &[Capability],
) -> Result<Principal, AdminError> {
    let principal = authenticated_principal(state, headers).await?;
    for capability in capabilities {
        if state
            .admin
            .principal_has_capability_for_admin_workspace(&principal, *capability)
            .await
        {
            return Ok(principal);
        }
    }
    Err(forbidden())
}

pub(in crate::http::handlers::admin) async fn authorize_any_capability_or_werka(
    state: &AppState,
    headers: &HeaderMap,
    capabilities: &[Capability],
) -> Result<Principal, AdminError> {
    let principal = authenticated_principal(state, headers).await?;
    if principal.role == crate::core::auth::models::PrincipalRole::Werka {
        return Ok(principal);
    }
    for capability in capabilities {
        if state
            .admin
            .principal_has_capability_for_admin_workspace(&principal, *capability)
            .await
        {
            return Ok(principal);
        }
    }
    Err(forbidden())
}

pub(in crate::http::handlers::admin) async fn require_capability(
    state: &AppState,
    principal: &Principal,
    capability: Capability,
) -> Result<(), AdminError> {
    if state
        .admin
        .principal_has_capability_for_admin_workspace(principal, capability)
        .await
    {
        Ok(())
    } else {
        Err(forbidden())
    }
}

async fn authenticated_principal(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Principal, AdminError> {
    let token = bearer_token(headers).ok_or_else(unauthorized)?;
    let principal = state.sessions.get(&token).await.map_err(|_| unauthorized())?;
    crate::http::handlers::preparation::workspace::operational_actor(state, headers, principal)
        .await.map_err(|_| forbidden())
}
