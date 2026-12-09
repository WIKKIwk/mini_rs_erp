use super::*;
use crate::core::admin::models::{ITEM_COVER_CHANGED, ITEM_COVER_UNSUPPORTED};

pub const MAX_ITEM_COVER_BYTES: usize = 6 * 1024 * 1024;

#[derive(Debug, Deserialize)]
pub struct ReplaceItemCoverQuery {
    code: String,
    expected_image_id: String,
}

pub async fn replace_item_cover(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ReplaceItemCoverQuery>,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_capability(&state, &headers, Capability::AdminAccess).await?;
    if query.code.trim().is_empty() {
        return Err(bad_request("item code is required"));
    }
    if body.is_empty() || body.len() > MAX_ITEM_COVER_BYTES {
        return Err(bad_request("item_cover_invalid_size"));
    }
    let optimized = tokio::task::spawn_blocking(move || {
        super::super::calculate_image::optimize_order_image_for_store(&body, "item-cover.webp")
    })
    .await
    .map_err(|_| server_error("item image processing failed"))?
    .map_err(|_| bad_request("item_cover_invalid_image"))?;
    let actor = format!("{}:{}", profile_role_key(&principal.role), principal.ref_);
    let updated = state
        .admin
        .replace_item_cover(&query.code, &query.expected_image_id, &actor, &optimized.body)
        .await
        .map_err(|error| match error {
            AdminPortError::NotFound => not_found("item not found"),
            AdminPortError::InvalidInput(message) if message == ITEM_COVER_CHANGED => conflict(message),
            AdminPortError::InvalidInput(message) if message == ITEM_COVER_UNSUPPORTED => bad_request(message),
            _ => server_error("item image save failed"),
        })?;
    state.qolip.notify_storage_changed();
    Ok(json_response(updated))
}

#[derive(Debug, Deserialize)]
pub struct AdminItemDetailQuery {
    pub code: Option<String>,
    #[serde(default)]
    pub include_image: bool,
}

#[derive(Debug, Deserialize)]
pub struct ItemCoverImageQuery {
    code: String,
    image_id: String,
}

pub async fn item_cover_image(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    uri: axum::http::Uri,
    Query(query): Query<ItemCoverImageQuery>,
) -> Result<Response, AdminError> {
    if method != Method::GET {
        return Err(method_not_allowed());
    }
    authorize_any_capability(
        &state,
        &headers,
        &[Capability::AdminAccess, Capability::CatalogItemRead],
    )
    .await?;
    let image_id = query.image_id.trim();
    if image_id.is_empty() {
        return Err(not_found("rasm topilmadi"));
    }
    let detail = state.admin.item_detail(query.code.trim()).await
        .map_err(|error| match error {
            AdminPortError::NotFound | AdminPortError::InvalidInput(_) => not_found("rasm topilmadi"),
            _ => server_error("admin item detail failed"),
        })?;
    if !detail.is_finished_goods
        || detail.item_group.trim().eq_ignore_ascii_case("kombo")
        || detail.cover_image_id != image_id
    {
        return Err(not_found("rasm topilmadi"));
    }
    let image = super::super::calculate_image::load_item_cover(
        &state,
        image_id,
        crate::http::handlers::calculate_image::wants_thumbnail(&uri),
    ).await
        .map_err(|_| server_error("item image store failed"))?
        .ok_or_else(|| not_found("rasm topilmadi"))?;
    crate::http::handlers::calculate_image::image_response(image, &headers)
        .map_err(|_| server_error("item image response failed"))
}

pub async fn item_uoms(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
) -> Result<Response, AdminError> {
    authorize_any_capability(
        &state,
        &headers,
        &[Capability::AdminAccess, Capability::CatalogItemRead],
    )
    .await?;
    if method != Method::GET {
        return Err(method_not_allowed());
    }
    state
        .admin
        .item_uoms()
        .await
        .map(json_response)
        .map_err(|_| server_error("admin item UOMs failed"))
}

pub async fn item_detail(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<AdminItemDetailQuery>,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_any_capability(
        &state,
        &headers,
        &[Capability::AdminAccess, Capability::CatalogItemRead],
    )
    .await?;
    if method != Method::GET {
        require_capability(&state, &principal, Capability::AdminAccess).await?;
    }
    match method {
        Method::GET => {
            let code = query.code.as_deref().unwrap_or_default().trim();
            if code.is_empty() {
                return Err(bad_request("item code is required"));
            }
            let mut detail = state
                .admin
                .item_detail(code)
                .await
                .map_err(|error| match error {
                    AdminPortError::NotFound => not_found("item not found"),
                    AdminPortError::InvalidInput(message) => bad_request(message),
                    _ => server_error("admin item detail failed"),
                })?;
            if principal.role == PrincipalRole::SalesManager && !detail.is_finished_goods {
                return Err(forbidden());
            }
            if !query.include_image || !detail.is_finished_goods
                || detail.item_group.trim().eq_ignore_ascii_case("kombo")
            {
                detail.cover_image_id.clear();
                detail.order_image_order_id.clear();
            }
            Ok(json_response(detail))
        }
        Method::PUT => {
            let input: AdminUpdateItemRequest = parse_json(&body)?;
            state
                .admin
                .update_item(&input.original_code, &input.code, &input.name)
                .await
                .map(json_response)
                .map_err(|error| match error {
                    AdminPortError::NotFound => not_found("item not found"),
                    AdminPortError::InvalidInput(message)
                        if message == "item code already exists" =>
                    {
                        conflict(message)
                    }
                    AdminPortError::InvalidInput(message) => bad_request(message),
                    _ => server_error("admin item update failed"),
                })
        }
        Method::DELETE => {
            let code = query.code.as_deref().unwrap_or_default().trim();
            if code.is_empty() {
                return Err(bad_request("item code is required"));
            }
            state
                .admin
                .delete_item(code)
                .await
                .map(|()| json_response(serde_json::json!({"ok": true})))
                .map_err(|error| match error {
                    AdminPortError::NotFound => not_found("item not found"),
                    AdminPortError::InvalidInput(message) => conflict(message),
                    _ => server_error("admin item delete failed"),
                })
        }
        _ => Err(method_not_allowed()),
    }
}
