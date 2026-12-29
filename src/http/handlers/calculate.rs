use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Query, State};
use axum::http::{HeaderMap, Method, Response, StatusCode, Uri, header};
use serde::Serialize;

use crate::app::AppState;
use crate::core::auth::models::{Principal, PrincipalRole};
use crate::core::authz::Capability;
use crate::core::calculate_orders::{
    CalculateOrderError, CalculateOrderImage, CalculateOrderTemplate, owner_key,
};
use crate::core::formula::{CalculateRequest, calculate_with_material_catalog};
use crate::http::handlers::auth::bearer_token;

pub async fn calculate_route(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<CalculateErrorResponse>)> {
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let principal = authenticated_principal(&state, &headers).await?;
    let can_admin = state
        .admin
        .principal_has_admin_workspace_access(&principal)
        .await;
    let can_production_map = state
        .admin
        .principal_has_capability(&principal, Capability::ProductionMapManage)
        .await;
    let can_edit_orders = state
        .admin
        .principal_has_capability(&principal, Capability::ProductionOrderCreate)
        .await
        || state
            .admin
            .principal_has_capability(&principal, Capability::ProductionOrderEdit)
            .await;
    if !can_admin && !can_production_map && !can_edit_orders {
        return Err(forbidden());
    }
    let request: CalculateRequest =
        serde_json::from_slice(&body).map_err(|_| bad_request("invalid_json", "invalid json"))?;
    let material_catalog = state
        .calculate_materials
        .list()
        .await
        .map_err(|_| store_error(CalculateOrderError::StoreFailed))?;
    let response = calculate_with_material_catalog(request, &material_catalog)
        .map_err(|error| bad_request("invalid_input", error))?;
    Ok(Json(
        serde_json::to_value(response).unwrap_or_else(|_| serde_json::json!({"ok": false})),
    ))
}

pub async fn print_side_preference(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(template): Json<CalculateOrderTemplate>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<CalculateErrorResponse>)> {
    authorize_calculate_admin(&state, &headers).await?;
    let standard = state.production_orders.print_side_preference(&template).await
        .map_err(|_| store_error(CalculateOrderError::StoreFailed))?;
    Ok(Json(serde_json::json!({"standard_print_side": standard})))
}

pub async fn calculate_orders_route(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<CalculateReuseQuery>,
    body: Bytes,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<CalculateErrorResponse>)> {
    let principal = authorize_calculate_admin(&state, &headers).await?;
    let key = principal_owner_key(&principal);
    match method {
        Method::GET => {
            if let Some(item_code) = query.item_code {
                let item_code = item_code.trim();
                if item_code.is_empty() {
                    return Err(bad_request("invalid_input", "item code kerak"));
                }
                let result = state.calculate_orders.reusable_calculation(
                    &key, item_code, query.customer_ref.trim(), query.exclude_id.trim(),
                ).await.map_err(calculate_order_error)?;
                return Ok(Json(serde_json::json!({"ok":true, "reuse":result})));
            }
            let templates = state
                .calculate_orders
                .list(&key)
                .await
                .map_err(store_error)?;
            Ok(Json(serde_json::json!({
                "ok": true,
                "templates": templates,
            })))
        }
        Method::POST => {
            let template: CalculateOrderTemplate = serde_json::from_slice(&body)
                .map_err(|_| bad_request("invalid_json", "invalid json"))?;
            super::admin::validate_combo_template(&state, &template)
                .await
                .map_err(|(status, Json(error))| {
                    let code = match error.error.as_str() {
                        "combo_reference_mismatch" => "combo_reference_mismatch",
                        "combo_not_found" => "combo_not_found",
                        "combo_store_unavailable" => "combo_store_unavailable",
                        "combo_store_failed" => "combo_store_failed",
                        _ => "combo_invalid",
                    };
                    let detail = error.message.clone().unwrap_or(error.error);
                    (status, Json(CalculateErrorResponse::new(code, detail)))
                })?;
            if !template.source_map_id.trim().is_empty() && !template.item_code.trim().is_empty() {
                let existing = state
                    .calculate_orders
                    .list(&key)
                    .await
                    .map_err(calculate_order_error)?;
                if existing.iter().any(|other| {
                    other
                        .source_map_id
                        .eq_ignore_ascii_case(&template.source_map_id)
                        && !other.item_code.is_empty()
                        && other.item_code != template.item_code
                }) {
                    return Err(calculate_order_error(CalculateOrderError::IdentityConflict));
                }
            }
            let saved = state
                .calculate_orders
                .upsert(&key, template)
                .await
                .map_err(calculate_order_error)?;
            Ok(Json(serde_json::json!({
                "ok": true,
                "template": saved,
            })))
        }
        _ => Err(method_not_allowed()),
    }
}

#[derive(serde::Deserialize)]
pub struct CalculateReuseQuery {
    item_code: Option<String>,
    #[serde(default)]
    customer_ref: String,
    #[serde(default)]
    exclude_id: String,
}

pub async fn calculate_order_delete_route(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<CalculateErrorResponse>)> {
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let principal = authorize_calculate_admin(&state, &headers).await?;
    let key = principal_owner_key(&principal);
    let request: CalculateOrderDeleteRequest =
        serde_json::from_slice(&body).map_err(|_| bad_request("invalid_json", "invalid json"))?;
    if request.id.trim().is_empty() {
        return Err(bad_request("invalid_input", "id kerak"));
    }
    state
        .calculate_orders
        .delete(&key, &request.id)
        .await
        .map_err(store_error)?;
    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn calculate_order_image_upload_route(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<CalculateErrorResponse>)> {
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let principal = authorize_calculate_admin(&state, &headers).await?;
    if body.is_empty() {
        return Err(bad_request("invalid_input", "rasm kerak"));
    }
    const MAX_IMAGE_BYTES: usize = 6 * 1024 * 1024;
    if body.len() > MAX_IMAGE_BYTES {
        return Err(bad_request("invalid_input", "rasm hajmi katta"));
    }
    let mime = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("image/jpeg")
        .split(';')
        .next()
        .unwrap_or("image/jpeg")
        .trim()
        .to_ascii_lowercase();
    let extension = image_extension(&mime)
        .ok_or_else(|| bad_request("invalid_input", "rasm formati noto'g'ri"))?;
    let key = principal_owner_key(&principal);
    let image_id = new_image_id();
    let file_name = headers
        .get("x-file-name")
        .and_then(|value| value.to_str().ok())
        .map(clean_file_name)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| format!("rang.{extension}"));
    // Decode/resize/encode is CPU-heavy: never block the async runtime on a
    // multi-megapixel camera photo.
    let optimized = tokio::task::spawn_blocking(move || {
        super::calculate_image::optimize_order_image_for_store(body.as_ref(), &file_name)
    })
    .await
    .map_err(|_| store_error(CalculateOrderError::StoreFailed))?
    .map_err(|detail| bad_request("invalid_input", detail))?;
    let image = state
        .calculate_orders
        .save_image(
            &key,
            CalculateOrderImage {
                image_id,
                image_name: optimized.file_name,
                image_mime: "image/webp".to_string(),
                image_size_bytes: optimized.body.len() as u64,
                body: optimized.body,
            },
        )
        .await
        .map_err(calculate_order_error)?;
    let image_url = format!(
        "/v1/mobile/calculate/orders/image/view?id={}",
        image.image_id
    );
    Ok(Json(serde_json::json!({
        "ok": true,
        "image": {
            "image_id": &image.image_id,
            "image_name": &image.image_name,
            "image_mime": &image.image_mime,
            "image_size_bytes": image.image_size_bytes,
            "image_url": image_url
        }
    })))
}

pub async fn calculate_order_image_view_route(
    State(state): State<AppState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Response<Body>, (StatusCode, Json<CalculateErrorResponse>)> {
    if method != Method::GET {
        return Err(method_not_allowed());
    }
    let principal = authorize_calculate_admin(&state, &headers).await?;
    let image_id = query_value(&uri, "id")
        .filter(|value| safe_image_id(value))
        .ok_or_else(|| bad_request("invalid_input", "id kerak"))?;
    let key = principal_owner_key(&principal);
    let image = state
        .order_image_cache
        .get(
            state.calculate_orders.as_ref(),
            Some(&key),
            &image_id,
            super::calculate_image::wants_thumbnail(&uri),
        )
        .await
        .map_err(store_error)?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(CalculateErrorResponse::new("not_found", "rasm topilmadi")),
            )
        })?;
    super::calculate_image::image_response(image, &headers)
        .map_err(|_| store_error(CalculateOrderError::StoreFailed))
}

async fn authenticated_principal(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Principal, (StatusCode, Json<CalculateErrorResponse>)> {
    let token = bearer_token(headers).ok_or_else(unauthorized)?;
    state.sessions.get(&token).await.map_err(|_| unauthorized())
}

async fn authorize_calculate_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Principal, (StatusCode, Json<CalculateErrorResponse>)> {
    let principal = authenticated_principal(state, headers).await?;
    let can_admin = state
        .admin
        .principal_has_admin_workspace_access(&principal)
        .await;
    let can_production_map = state
        .admin
        .principal_has_capability(&principal, Capability::ProductionMapManage)
        .await;
    let can_edit_orders = state
        .admin
        .principal_has_capability(&principal, Capability::ProductionOrderCreate)
        .await
        || state
            .admin
            .principal_has_capability(&principal, Capability::ProductionOrderEdit)
            .await;
    if !can_admin && !can_production_map && !can_edit_orders {
        return Err(forbidden());
    }
    Ok(principal)
}

fn principal_owner_key(principal: &Principal) -> String {
    let role = match principal.workspace_role() {
        PrincipalRole::Supplier => "supplier",
        PrincipalRole::Werka => "werka",
        PrincipalRole::Customer => "customer",
        PrincipalRole::Aparatchi => "aparatchi",
        PrincipalRole::Qolipchi => "qolipchi",
        PrincipalRole::Boyoqchi => "boyoqchi",
        PrincipalRole::TayyorlovMasteri => "tayyorlov_masteri",
        PrincipalRole::TayyorlovIshchisi => "tayyorlov_ishchisi",
        PrincipalRole::HomashyoRezkachi => "homashyo_rezkachi",
        PrincipalRole::SalesManager => "sales_manager",
        PrincipalRole::Brigader => "brigader",
        PrincipalRole::RezkaMaster => "rezka_master",
        PrincipalRole::Metalayzer => "metalayzer",
        PrincipalRole::Hr => "hr",
        PrincipalRole::Director => "director",
        PrincipalRole::Otk => "otk",
        PrincipalRole::ChiqindiQabulchi => "chiqindi_qabulchi",
        PrincipalRole::MaterialTaminotchi => "material_taminotchi",
        PrincipalRole::Admin => "admin",
    };
    owner_key(role, &principal.ref_)
}

fn image_extension(mime: &str) -> Option<&'static str> {
    match mime {
        "image/jpeg" | "image/jpg" => Some("jpg"),
        "image/png" => Some("png"),
        "image/webp" => Some("webp"),
        _ => None,
    }
}

fn clean_file_name(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !matches!(ch, '/' | '\\' | '\0' | '\r' | '\n'))
        .collect::<String>()
        .trim()
        .to_string()
}

fn safe_image_id(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
}

fn query_value(uri: &Uri, key: &str) -> Option<String> {
    uri.query()?.split('&').find_map(|pair| {
        let (raw_key, raw_value) = pair.split_once('=')?;
        (raw_key == key).then(|| raw_value.trim().to_string())
    })
}

fn new_image_id() -> String {
    format!("img{}", unix_micros())
}

fn unix_micros() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_micros())
        .unwrap_or_default()
}

fn calculate_order_error(error: CalculateOrderError) -> (StatusCode, Json<CalculateErrorResponse>) {
    match error {
        CalculateOrderError::InvalidInput(detail) => bad_request("invalid_input", detail),
        CalculateOrderError::IdentityConflict => (
            StatusCode::CONFLICT,
            Json(CalculateErrorResponse::new(
                "template_identity_conflict",
                error.to_string(),
            )),
        ),
        CalculateOrderError::StoreFailed => store_error(CalculateOrderError::StoreFailed),
    }
}

fn store_error(_: CalculateOrderError) -> (StatusCode, Json<CalculateErrorResponse>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(CalculateErrorResponse::new("store_failed", "store failed")),
    )
}

fn unauthorized() -> (StatusCode, Json<CalculateErrorResponse>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(CalculateErrorResponse::new("unauthorized", "unauthorized")),
    )
}

fn forbidden() -> (StatusCode, Json<CalculateErrorResponse>) {
    (
        StatusCode::FORBIDDEN,
        Json(CalculateErrorResponse::new("forbidden", "forbidden")),
    )
}

fn bad_request(
    error: &'static str,
    detail: impl Into<String>,
) -> (StatusCode, Json<CalculateErrorResponse>) {
    (
        StatusCode::BAD_REQUEST,
        Json(CalculateErrorResponse::new(error, detail)),
    )
}

fn method_not_allowed() -> (StatusCode, Json<CalculateErrorResponse>) {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        Json(CalculateErrorResponse::new(
            "method_not_allowed",
            "method not allowed",
        )),
    )
}

#[derive(Debug, Serialize)]
pub struct CalculateErrorResponse {
    pub ok: bool,
    pub error: &'static str,
    pub detail: String,
}

#[derive(Debug, serde::Deserialize)]
struct CalculateOrderDeleteRequest {
    #[serde(default)]
    id: String,
}

impl CalculateErrorResponse {
    fn new(error: &'static str, detail: impl Into<String>) -> Self {
        Self {
            ok: false,
            error,
            detail: detail.into(),
        }
    }
}
