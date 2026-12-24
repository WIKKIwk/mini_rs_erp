//! A Director may use the existing preparation operations on behalf of one
//! assigned master. Never issue a master token or update the Director profile.
use super::*;

#[derive(Clone, Deserialize, Debug)]
pub(crate) struct Workspace {
    pub section_id: String,
    pub master_ref: String,
}

impl Workspace {
    pub(crate) fn requested(headers: &HeaderMap) -> bool {
        headers.contains_key("x-preparation-section")
            || headers.contains_key("x-preparation-master")
    }

    pub(crate) fn from_headers(headers: &HeaderMap) -> Option<Self> {
        Some(Self {
            section_id: headers.get("x-preparation-section")?.to_str().ok()?.into(),
            master_ref: headers.get("x-preparation-master")?.to_str().ok()?.into(),
        })
    }

    pub(crate) async fn resolve(
        &self,
        state: &AppState,
        actor: &Principal,
    ) -> Result<Principal, ApiError> {
        if actor.role != PrincipalRole::Director
            || self.section_id.trim().is_empty()
            || self.master_ref.trim().is_empty()
            || !state
                .admin
                .principal_has_capability(actor, Capability::DirectorAccess)
                .await
        {
            return Err(error(PreparationError::Forbidden));
        }
        let Some(store) = &state.preparation else {
            return Err(error(PreparationError::Forbidden));
        };
        store
            .section_access(&self.master_ref, Some(&self.section_id))
            .await
            .map_err(error)?;
        let master = director::lookup_master(state, &self.master_ref).await?;
        let master = cutting_work::require_active_master(state, master).await?;
        require_preparation_access(state, master).await
    }
}

pub(crate) async fn operational_actor(
    state: &AppState,
    headers: &HeaderMap,
    actor: Principal,
) -> Result<Principal, ApiError> {
    if !Workspace::requested(headers) {
        return Ok(actor);
    }
    let target =
        Workspace::from_headers(headers).ok_or_else(|| error(PreparationError::Forbidden))?;
    target.resolve(state, &actor).await
}

pub(crate) async fn profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(target): Query<Workspace>,
) -> Result<Json<Value>, ApiError> {
    let token = super::super::auth::bearer_token(&headers).unwrap_or_default();
    let actor = state.sessions.get(&token).await.map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"unauthorized"})),
        )
    })?;
    let master = target.resolve(&state, &actor).await?;
    let data = super::super::profile::profile_payload(&state, &headers, master, &token)
        .await
        .map_err(|_| error(PreparationError::StoreFailed))?;
    Ok(Json(data))
}
