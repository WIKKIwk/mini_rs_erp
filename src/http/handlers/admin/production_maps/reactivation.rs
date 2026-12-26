use super::queue_actions::qolip_queue_error;
use super::*;
use crate::core::production_map::{ReactivationSelector, ReactivationTarget};

pub async fn production_map_reactivation_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal =
        authorize_capability(&state, &headers, Capability::ApparatusQueueManage).await?;
    if !principal.role.is_apparatus_operator() {
        return Err(forbidden());
    }
    let selector: ReactivationSelector = parse_json(&body)?;
    let assigned = state.principal_assigned_apparatus(&principal).await;
    let result = state
        .production_maps
        .preview_reactivation(&selector, &assigned, &queue_action_actor(&principal))
        .await
        .map_err(production_map_error)?;
    Ok(json_response(
        serde_json::to_value(result).map_err(|_| bad_request("invalid_reactivation"))?,
    ))
}

pub async fn production_map_reactivation(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal =
        authorize_capability(&state, &headers, Capability::ApparatusQueueManage).await?;
    if !principal.role.is_apparatus_operator() {
        return Err(forbidden());
    }
    let target: ReactivationTarget = parse_json(&body)?;
    let assigned = state.principal_assigned_apparatus(&principal).await;
    let actor = queue_action_actor(&principal);
    if state.production_maps.reactivation_was_applied(&target, &assigned, &actor)
        .await.map_err(production_map_error)?
    {
        return Ok(reactivation_ack(&state));
    }
    // Validate scope before reading resources or preparing any checkout. A replay
    // can acknowledge its existing receipt without attempting tooling again.
    let selector = ReactivationSelector {
        apparatus: target.apparatus.clone(),
        order_id: target.order_id.clone(),
        batch_id: target.batch_id.clone(),
    };
    let preview = state
        .production_maps
        .preview_reactivation(&selector, &assigned, &actor)
        .await
        .map_err(production_map_error)?;
    let mut checkouts = Vec::new();
    if preview.available {
        let current = preview
            .target
            .ok_or_else(|| bad_request("invalid_reactivation"))?;
        if current.token != target.token
            || current.session_id != target.session_id
            || current.stage_node_id != target.stage_node_id
        {
            // Another request may have committed while preview was loading.
            if state.production_maps.reactivation_was_applied(&target, &assigned, &actor)
                .await.map_err(production_map_error)?
            {
                return Ok(reactivation_ack(&state));
            }
            return Err(production_map_error(
                ProductionMapError::ReactivationDenied("stale_target".into()),
            ));
        }
        let session = state
            .production_maps
            .order_run_sessions_for_order(&target.order_id)
            .await
            .map_err(production_map_error)?
            .into_iter()
            .find(|s| s.session_id == target.session_id)
            .ok_or_else(|| production_map_error(ProductionMapError::QueueActionNotAllowed))?;
        let map = state
            .production_maps
            .raw_map(&target.order_id)
            .await
            .map_err(production_map_error)?
            .ok_or_else(|| production_map_error(ProductionMapError::MapNotFound))?;
        state.qolip.require_qolips_available_for_production_map(&map).await.map_err(qolip_queue_error)?;
        if target.batch_id.is_empty() {
            let mut codes = session
                .payload_json
                .get("qolip_codes")
                .and_then(serde_json::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>();
            if codes.is_empty() {
                if let Some(code) = session
                    .payload_json
                    .get("qolip_code")
                    .and_then(serde_json::Value::as_str)
                    .filter(|code| !code.is_empty())
                {
                    codes.push(code.into());
                }
            }
            for code in codes {
                let preparation = state
                    .qolip
                    .prepare_qolip_code_for_order_start(
                        &code,
                        &map.product_code,
                        &map.title,
                        &principal.ref_,
                        &principal.display_name,
                        &principal,
                    )
                    .await
                    .map_err(qolip_queue_error)?;
                if let Some(checkout) = preparation.checkout {
                    checkouts.push(checkout);
                }
            }
        }
    }
    state
        .production_maps
        .reactivate_completed_work(&target, &assigned, &actor, &checkouts)
        .await
        .map_err(production_map_error)?;
    if let Ok(barcodes) =
        raw_material_barcodes_for_order_apparatus(&state, &target.order_id, &target.apparatus).await
    {
        let mut warehouses = std::collections::BTreeSet::new();
        for barcode in barcodes {
            if let Ok(Some(stock)) = state.gscale.raw_material_stock_by_barcode(&barcode).await {
                warehouses.insert(stock.warehouse);
            }
        }
        for warehouse in warehouses {
            state
                .warehouse_events
                .notify_updated(&warehouse, "raw_material_stock");
        }
    }
    Ok(reactivation_ack(&state))
}

pub async fn production_map_reactivation_reclose(
    State(state): State<AppState>, headers: HeaderMap, body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_capability(&state, &headers, Capability::ApparatusQueueManage).await?;
    if !principal.role.is_apparatus_operator() { return Err(forbidden()); }
    let target: crate::core::production_map::ReactivationRecloseTarget = parse_json(&body)?;
    let assigned = state.principal_assigned_apparatus(&principal).await;
    state.production_maps.reclose_reactivated_work(&target, &assigned, &queue_action_actor(&principal))
        .await.map_err(production_map_error)?;
    if let Ok(mut barcodes) = raw_material_barcodes_for_order_apparatus(&state, &target.order_id, &target.apparatus).await {
        if let Some(confirmation) = &target.return_confirmation {
            barcodes.extend(confirmation.materials.iter().map(|m| m.barcode.clone()));
        }
        let mut warehouses = std::collections::BTreeSet::new();
        for barcode in barcodes {
            if let Ok(Some(stock)) = state.gscale.raw_material_stock_by_barcode(&barcode).await {
                warehouses.insert(stock.warehouse);
            }
        }
        for warehouse in warehouses { state.warehouse_events.notify_updated(&warehouse, "raw_material_stock"); }
    }
    Ok(reactivation_ack(&state))
}

async fn return_scope(state: &AppState, headers: &HeaderMap) -> Result<(crate::core::production_map::QueueActionActor, Vec<String>), AdminError> {
    let principal = authorize_capability(state, headers, Capability::RawMaterialAssign).await?;
    if principal.role != PrincipalRole::MaterialTaminotchi { return Err(forbidden()); }
    let groups = state.admin.principal_assigned_item_group_scope(&principal).await
        .map_err(|_| server_error("material return scope failed"))?
        .into_iter().map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).collect();
    Ok((queue_action_actor(&principal), groups))
}

pub async fn pending_material_returns(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AdminError> {
    let (actor, groups) = return_scope(&state, &headers).await?;
    let rows = state.production_maps.pending_material_returns(&groups, &actor).await.map_err(production_map_error)?;
    Ok(json_response(serde_json::json!({"returns": rows})))
}

pub async fn accept_material_return(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Result<Response, AdminError> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Acceptance { return_id: String }
    let (actor, groups) = return_scope(&state, &headers).await?;
    let input: Acceptance = parse_json(&body)?;
    let warehouse = state.production_maps.accept_material_return(&input.return_id, &groups, &actor)
        .await.map_err(production_map_error)?;
    state.warehouse_events.notify_updated(&warehouse, "raw_material_stock");
    Ok(reactivation_ack(&state))
}

fn reactivation_ack(state: &AppState) -> Response {
    json_response(serde_json::json!({"ok":true,"rev":state.production_maps.snapshot_revision(),"epoch":state.production_maps.snapshot_epoch()}))
}
