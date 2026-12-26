use super::*;

#[derive(Default, serde::Deserialize)]
pub struct SharedSetQuery {
    #[serde(default)]
    pub identifier: String,
    #[serde(default)]
    pub item_code: String,
}

fn product(spec: crate::core::qolip::QolipProductSpec) -> QolipProduct {
    QolipProduct {
        is_extension: spec.is_extension,
        qolip_set_id: spec.set_id(),
        warehouse: spec.warehouse,
        code: spec.item_code,
        name: spec.item_name,
        item_group: spec.item_group,
        qolip_code: spec.qolip_code,
        size: spec.size,
        color: spec.color,
        has_qolip_spec: true,
        ..Default::default()
    }
}

#[derive(serde::Serialize)]
struct ProductReworkStatus {
    #[serde(flatten)]
    product: QolipProduct,
    is_in_rework: bool,
}

pub async fn shared_sets(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<SharedSetQuery>,
    body: Bytes,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<QolipErrorResponse>)> {
    let principal = authenticated_principal(&state, &headers).await?;
    ensure_qolip_access(&state, &principal).await?;
    match method {
        Method::GET if !query.identifier.trim().is_empty() => {
            let mut snapshot = state
                .qolip
                .resolve_shared_set(&query.identifier)
                .await
                .map_err(qolip_error)?;
            if let Some(set) = &mut snapshot {
                for spec in &set.members {
                    ensure_qolip_owner_access(&state, &principal, spec).await?;
                }
                state.qolip.mark_unavailable_sets([set]).await.map_err(qolip_error)?;
            }
            let mut response = serde_json::json!({"ok": true, "set": snapshot});
            if let Some(set) = snapshot {
                let codes = set.members.into_iter().map(|m| m.qolip_code).collect::<Vec<_>>();
                let contexts = state.qolip.mold_context(&codes).await.map_err(qolip_error)?;
                super::management::add_member_context(&mut response["set"], &contexts);
            }
            Ok(Json(response))
        }
        Method::GET if !query.item_code.trim().is_empty() => {
            let specs = state
                .qolip
                .required_qolips_for_order(&query.item_code, "")
                .await
                .map_err(qolip_error)?;
            let mut products = Vec::new();
            for spec in specs {
                match ensure_qolip_owner_access(&state, &principal, &spec).await {
                    Ok(()) => products.push(product(spec)),
                    Err((StatusCode::FORBIDDEN, _)) => {}
                    Err(error) => return Err(error),
                }
            }
            let unavailable = state
                .qolip
                .unavailable_molds(
                    &products
                        .iter()
                        .map(|row| row.qolip_code.clone())
                        .collect::<Vec<_>>(),
                )
                .await
                .map_err(qolip_error)?;
            let products = products
                .into_iter()
                .map(|mut product| {
                    let key = product.qolip_code.trim().to_lowercase();
                    product.unavailable_reason = unavailable.get(&key).cloned().unwrap_or_default();
                    product.is_in_use = product.unavailable_reason == "qolip_in_use";
                    ProductReworkStatus {
                        is_in_rework: product.unavailable_reason == "qolip_in_rework",
                        product,
                    }
                })
                .collect::<Vec<_>>();
            Ok(Json(serde_json::json!({"ok": true, "products": products})))
        }
        Method::PUT => {
            let recipe: crate::core::qolip::QolipRecipe = serde_json::from_slice(&body)
                .map_err(|_| bad_request("invalid_json"))?;
            let is_admin = state.admin.principal_has_admin_workspace_access(&principal).await;
            let products = state.qolip.save_recipe(&recipe, &principal, is_admin).await
                .map_err(qolip_error)?.into_iter().map(product).collect::<Vec<_>>();
            let delta = catalog_delta::after_write(&state, &principal, vec![recipe.item_code]).await;
            Ok(Json(serde_json::json!({"ok":true,"products":products,"catalog_delta":delta})))
        }
        Method::POST => {
            let input: crate::core::qolip::QolipSetReuse =
                serde_json::from_slice(&body).map_err(|_| bad_request("invalid_json"))?;
            let is_admin = state
                .admin
                .principal_has_admin_workspace_access(&principal)
                .await;
            let snapshot = state
                .qolip
                .reuse_shared_set(&input, &principal, is_admin)
                .await
                .map_err(qolip_error)?;
            let products = snapshot
                .members
                .iter()
                .cloned()
                .map(product)
                .collect::<Vec<_>>();
            let delta = catalog_delta::after_write(&state, &principal, vec![input.item_code.clone()]).await;
            Ok(Json(
                serde_json::json!({"ok": true, "set": snapshot, "products": products, "catalog_delta": delta}),
            ))
        }
        Method::GET => Err(bad_request("qolip_code_required")),
        _ => Err(method_not_allowed()),
    }
}
