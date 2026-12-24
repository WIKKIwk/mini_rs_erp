use super::*;
use crate::core::production_map::PaddonTransferInput;

pub async fn production_map_paddon_items_transfer(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AdminError> {
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let principal = authorize_any_capability(
        &state,
        &headers,
        &[Capability::AdminAccess, Capability::ApparatusQueueManage],
    )
    .await?;
    if !principal.workspace_role().is_admin_workspace_manager()
        && (!principal.role.is_apparatus_operator()
            || super::paddon_print_lock::assigned_cut_apparatuses(&state, &principal)
                .await?
                .is_empty())
    {
        return Err(forbidden());
    }
    let input: PaddonTransferInput = parse_json(&body)?;
    super::paddons::require_paddon_visible(&state, &principal, &input.source_code).await?;
    super::paddons::require_paddon_visible(&state, &principal, &input.target_code).await?;
    let actor = queue_action_actor(&principal);
    let result = if principal.role.is_apparatus_operator() {
        let allowed = super::paddons::assigned_paddon_apparatuses(&state, &principal).await?;
        state.production_maps.transfer_paddon_items_for_apparatuses(input, &actor, &allowed).await
    } else {
        state.production_maps.transfer_paddon_items(input, &actor).await
    }.map_err(production_map_error)?;
    Ok(json_response(serde_json::json!({
        "ok": true,
        "source_code": result.source_code,
        "target_code": result.target_code,
        "progress_batch_ids": result.progress_batch_ids,
    })))
}
