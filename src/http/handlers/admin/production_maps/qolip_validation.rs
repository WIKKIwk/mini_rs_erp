use super::queue_actions::{
    QueueApparatusMetadata, qolip_queue_error, reject_qolip_in_use, resolve_queue_apparatus,
};
use super::*;

#[derive(serde::Deserialize)]
struct QolipStartValidationRequest {
    #[serde(default)]
    apparatus: String,
    #[serde(default)]
    order_id: String,
    #[serde(default)]
    qolip_code: String,
    #[serde(default)]
    automatic_confirmation: bool,
}

pub async fn production_map_qolip_validate(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_any_capability(
        &state,
        &headers,
        &[
            Capability::AdminAccess,
            Capability::ProductionMapManage,
            Capability::ApparatusQueueManage,
        ],
    )
    .await?;
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let input: QolipStartValidationRequest = parse_json(&body)?;
    let qolip_code = crate::core::qolip::qolip_scan_code_from_qr(&input.qolip_code);
    let apparatus = input.apparatus.trim();
    let order_id = input.order_id.trim();
    if apparatus.is_empty() || order_id.is_empty() {
        return Err(bad_request("apparatus and order_id are required"));
    }
    let apparatus: QueueApparatusMetadata = resolve_queue_apparatus(&state, apparatus).await?;
    if !apparatus.requires_qolip_scan() {
        return Err(bad_request("qolip_scan_not_required"));
    }
    let apparatus_id = apparatus.id.to_string();
    let is_admin = state
        .admin
        .principal_has_admin_workspace_access(&principal)
        .await;
    let assigned_apparatus = state.admin.principal_assigned_apparatus(&principal).await;
    if !is_admin && !queue_state::apparatus_matches_assigned(&apparatus_id, &assigned_apparatus) {
        return Err(bad_request("apparatus_not_assigned"));
    }
    if order_id.starts_with("training-") {
        let Some(training_map) = super::super::training::training_map_for_principal(
            &state,
            &principal,
            order_id,
            &apparatus_id,
        )
        .await
        .map_err(super::super::training::training_workspace_error)?
        else {
            return Err(production_map_error(ProductionMapError::MapNotFound));
        };
        let required_qolips = state
            .qolip
            .required_qolips_for_production_map(&training_map.map)
            .await
            .map_err(qolip_queue_error)?;
        let required_qolip_codes = required_qolips
            .iter()
            .map(|spec| spec.qolip_code.trim().to_string())
            .collect::<Vec<_>>();
        let required_qolip_count = required_qolips.len();
        let required_qolips_payload = required_qolips
            .iter()
            .map(required_qolip_payload)
            .collect::<Vec<_>>();
        if qolip_code.is_empty() {
            return Ok(json_response(serde_json::json!({
                "ok": true,
                "qolip": {
                    "qolip_code": "",
                    "required_qolip_codes": required_qolip_codes,
                    "required_qolip_count": required_qolip_count,
                    "required_qolips": required_qolips_payload,
                }
            })));
        }
        let spec = state
            .qolip
            .product_spec_by_qolip_code(&qolip_code)
            .await
            .map_err(qolip_queue_error)?
            .ok_or_else(|| qolip_queue_error(crate::core::qolip::QolipError::QolipCodeNotFound))?;
        if !required_qolips.iter().any(|required| {
            required
                .qolip_code
                .trim()
                .eq_ignore_ascii_case(&spec.qolip_code)
        }) {
            return Err(qolip_queue_error(
                crate::core::qolip::QolipError::QolipCodeMismatch,
            ));
        }
        let selected = crate::core::qolip::selected_product_specs(&required_qolips, &spec.qolip_code);
        let required_qolip_codes = selected.iter().map(|spec| spec.qolip_code.trim().to_string()).collect::<Vec<_>>();
        let required_qolip_count = selected.len();
        let required_qolips_payload = selected.into_iter().map(required_qolip_payload).collect::<Vec<_>>();
        return Ok(json_response(serde_json::json!({
            "ok": true,
            "qolip": {
                "qolip_code": spec.qolip_code,
                "color": required_qolips.iter().find(|m| m.qolip_code.eq_ignore_ascii_case(&spec.qolip_code)).map(|m| &m.color),
                "required_qolip_codes": required_qolip_codes,
                "required_qolip_count": required_qolip_count,
                "required_qolips": required_qolips_payload,
            }
        })));
    }
    if input.automatic_confirmation && qolip_code.is_empty()
        && state.production_maps.qolip_start_settings().await.map_err(production_map_error)?.automatic_confirmation_enabled {
        let ready = super::qolip_start::automatic_readiness(&state, &principal, &apparatus, order_id).await?;
        return Ok(json_response(serde_json::json!({"ok":true,"qolip":{
            "qolip_code":"", "automatic_confirmation_enabled":true,
            "policy_revision":ready.policy_revision, "blocking_reason_code":ready.blocking_reason_code,
            "required_qolip_count":ready.molds.len(),
            "required_qolip_codes":ready.molds.iter().map(|mold| &mold.qolip_code).collect::<Vec<_>>(),
            "required_qolips":ready.molds, "sets":ready.sets,
        }})));
    }
    let Some(map) = state
        .production_maps
        .raw_map(order_id)
        .await
        .map_err(production_map_error)?
    else {
        return Err(production_map_error(ProductionMapError::MapNotFound));
    };
    state.qolip.require_qolips_available_for_production_map(&map).await.map_err(qolip_queue_error)?;
    let mut required_qolips = state
        .qolip
        .required_qolips_for_production_map(&map)
        .await
        .map_err(qolip_queue_error)?;
    let reused = state.production_maps.reusable_qolips_for_resume(
        &apparatus_id, order_id, &required_qolips,
    ).await.map_err(production_map_error)?;
    let reused_qolip_codes = reused.as_ref().map(|specs| specs.iter()
        .map(|spec| spec.qolip_code.clone()).collect::<Vec<_>>()).unwrap_or_default();
    if let Some(specs) = reused { required_qolips = specs; }
    let required_qolip_codes = required_qolips
        .iter()
        .map(|spec| spec.qolip_code.trim().to_string())
        .collect::<Vec<_>>();
    let required_qolip_count = required_qolips.len();
    let required_qolips_payload = required_qolips
        .iter()
        .map(required_qolip_payload)
        .collect::<Vec<_>>();
    if qolip_code.is_empty() {
        return Ok(json_response(serde_json::json!({
            "ok": true,
            "qolip": {
                "qolip_code": "",
                "required_qolip_codes": required_qolip_codes,
                "required_qolip_count": required_qolip_count,
                "required_qolips": required_qolips_payload,
                "reused_qolip_codes": reused_qolip_codes,
            }
        })));
    }
    reject_qolip_in_use(&state, &apparatus, order_id, &qolip_code).await?;
    let reacquisition = state
        .production_maps
        .qolip_validation_required_for_action(
            &apparatus_id,
            order_id,
            queue_state::ApparatusQueueAction::Resume,
        )
        .await
        .map_err(production_map_error)?;
    let preparation = if reacquisition {
        state
            .qolip
            .prepare_qolip_code_for_order_reacquisition(
                &qolip_code,
                &map.product_code,
                &map.title,
                &principal.ref_,
                &principal.display_name,
                &principal,
            )
            .await
    } else {
        state
            .qolip
            .prepare_qolip_code_for_order_start(
                &qolip_code,
                &map.product_code,
                &map.title,
                &principal.ref_,
                &principal.display_name,
                &principal,
            )
            .await
    }
    .map_err(qolip_queue_error)?;
    let selected = crate::core::qolip::selected_product_specs(&required_qolips, &preparation.spec.qolip_code);
    let required_qolip_codes = selected.iter().map(|spec| spec.qolip_code.trim().to_string()).collect::<Vec<_>>();
    let required_qolip_count = selected.len();
    let required_qolips_payload = selected.into_iter().map(required_qolip_payload).collect::<Vec<_>>();
    Ok(json_response(serde_json::json!({
        "ok": true,
        "qolip": {
            "qolip_code": preparation.spec.qolip_code,
            "color": preparation.spec.color,
            "required_qolip_codes": required_qolip_codes,
            "required_qolip_count": required_qolip_count,
            "required_qolips": required_qolips_payload,
        }
    })))
}

fn required_qolip_payload(spec: &crate::core::qolip::QolipProductSpec) -> serde_json::Value {
    serde_json::json!({
        "qolip_code": spec.qolip_code.as_str(),
        "color": spec.color.as_str(),
        "qolip_set_id": spec.set_id(),
        "is_extension": spec.is_extension,
    })
}
