use super::*;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RezkaNetSettings {
    strict: bool,
}

pub async fn production_map_rezka_net_settings(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_capability(&state, &headers, Capability::AdminAccess).await?;
    if principal.role != PrincipalRole::Admin {
        return Err(forbidden());
    }
    let strict = match method {
        Method::GET => state.production_maps.rezka_net_strict().await,
        Method::PUT => {
            let settings: RezkaNetSettings = parse_json(&body)?;
            state.production_maps.set_rezka_net_strict(
                settings.strict, &queue_action_actor(&principal),
            ).await
        }
        _ => return Err(method_not_allowed()),
    }.map_err(production_map_error)?;
    Ok(json_response(serde_json::json!({"ok":true, "strict":strict})))
}
