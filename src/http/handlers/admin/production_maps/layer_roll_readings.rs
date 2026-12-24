use super::*;
use crate::db::postgres_production_map::layer_roll_readings::{Mark, Scope};

pub async fn layer_roll_readings(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(scope): Query<Scope>,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_any_capability(
        &state,
        &headers,
        &[
            Capability::AdminAccess,
            Capability::ProductionMapRead,
            Capability::ApparatusQueueManage,
        ],
    )
    .await?;
    if (scope.history && method == Method::POST) || !matches!(method, Method::GET | Method::POST) {
        return Err(method_not_allowed());
    }
    if scope.order_id.trim().is_empty()
        || scope.order_id.starts_with("training-")
        || ApparatusId::new(scope.apparatus.clone()).is_err()
    {
        return Err(bad_request("raw_material_invalid_input"));
    }
    let worker = principal.role == PrincipalRole::Aparatchi;
    if worker {
        require_capability(&state, &principal, Capability::ApparatusQueueManage).await?;
        if !state
            .principal_assigned_apparatus(&principal)
            .await
            .contains(&scope.apparatus)
        {
            return Err(forbidden());
        }
    } else if method == Method::POST || !principal.workspace_role().is_admin_workspace_manager() {
        return Err(forbidden());
    }
    let mark: Option<Mark> = if method == Method::POST {
        Some(parse_json(&body)?)
    } else {
        None
    };
    let store = state
        .material_link_requests
        .as_ref()
        .ok_or_else(|| server_error("material_link_unavailable"))?
        .production_store();
    let journal = store
        .layer_roll_journal(&scope, &queue_action_actor(&principal), mark.as_ref())
        .await
        .map_err(production_map_error)?;
    Ok(json_response(serde_json::json!(journal)))
}
