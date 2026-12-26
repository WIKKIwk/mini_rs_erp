use axum::http::header;
use axum::response::IntoResponse;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

use super::*;
use crate::core::qolip::QolipCatalogPosition;

#[derive(Default, Deserialize)]
pub struct CatalogQuery {
    #[serde(default)]
    q: String,
    limit: Option<usize>,
    cursor: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Cursor {
    q: String,
    name: String,
    code: String,
}

#[derive(Deserialize)]
pub struct DetailQuery {
    id: String,
}

pub(super) fn catalog_product_code(id: &str) -> Option<String> {
    id.strip_prefix("qp1.")
        .filter(|raw| raw.len() <= 8192)
        .and_then(|raw| URL_SAFE_NO_PAD.decode(raw).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .filter(|code| !code.trim().is_empty() && !code.contains('\0'))
}

pub(super) fn cover_image_url(code: &str, image_id: &str) -> String {
    if image_id.is_empty() {
        return String::new();
    }
    let id = URL_SAFE_NO_PAD.encode(code.trim().to_lowercase().as_bytes());
    format!(
        "/v1/mobile/qolip/products/cover?id=qp1.{id}&image_id={}",
        urlencoding::encode(image_id),
    )
}

#[derive(Deserialize)]
pub struct CoverImageQuery {
    id: String,
    image_id: String,
}

pub async fn catalog_cover_image(
    State(state): State<AppState>,
    headers: HeaderMap,
    uri: axum::http::Uri,
    Query(query): Query<CoverImageQuery>,
) -> Result<axum::response::Response, (StatusCode, Json<QolipErrorResponse>)> {
    let principal = authenticated_principal(&state, &headers).await?;
    ensure_qolip_access(&state, &principal).await?;
    let code = catalog_product_code(&query.id).ok_or_else(|| bad_request("invalid_product_id"))?;
    let is_admin = crate::http::handlers::qolip::support::can_view_all_molds(&state, &principal).await;
    let not_found = || qolip_error(QolipError::ProductNotFound);
    if state.qolip.catalog_detail(&principal, is_admin, &code).await
        .map_err(qolip_error)?.is_empty()
        || query.image_id.is_empty()
        || !state.qolip.catalog_image_refs(&[code]).await.map_err(qolip_error)?
            .iter().any(|(_, _, cover)| cover == &query.image_id)
    {
        return Err(not_found());
    }
    let image = super::super::calculate_image::load_item_cover(
        &state, &query.image_id,
        super::super::calculate_image::wants_thumbnail(&uri),
    ).await.map_err(|_| qolip_error(QolipError::StoreFailed))?.ok_or_else(not_found)?;
    super::super::calculate_image::image_response(image, &headers)
        .map_err(|_| qolip_error(QolipError::StoreFailed))
}

pub async fn catalog_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CatalogQuery>,
) -> Result<axum::response::Response, (StatusCode, Json<QolipErrorResponse>)> {
    let principal = authenticated_principal(&state, &headers).await?;
    ensure_qolip_access(&state, &principal).await?;
    let storage_revision = state.qolip.storage_revision();
    let is_admin = crate::http::handlers::qolip::support::can_view_all_molds(&state, &principal).await;
    let q = query.q.trim().to_lowercase();
    let limit = query.limit.unwrap_or(200).clamp(1, 200);
    let after = query
        .cursor
        .as_deref()
        .map(|raw| {
            let cursor: Cursor = decode(raw).ok_or_else(|| bad_request("invalid_cursor"))?;
            if cursor.q != q || cursor.code.is_empty() {
                return Err(bad_request("invalid_cursor"));
            }
            Ok(QolipCatalogPosition {
                name: cursor.name,
                code: cursor.code,
            })
        })
        .transpose()?;
    let mut entries = state
        .qolip
        .catalog_page(&principal, is_admin, &q, limit, after.as_ref())
        .await
        .map_err(qolip_error)?;
    let has_more = entries.len() > limit;
    entries.truncate(limit);
    let next_cursor = if has_more {
        entries
            .last()
            .map(|last| {
                encode(&Cursor {
                    q,
                    name: last.name.to_lowercase(),
                    code: last.code.trim().to_lowercase(),
                })
            })
            .transpose()
            .map_err(|_| qolip_error(QolipError::StoreFailed))?
    } else {
        None
    };
    let item_codes = entries
        .iter()
        .map(|entry| entry.code.clone())
        .collect::<Vec<_>>();
    let images = state
        .qolip
        .catalog_image_refs(&item_codes)
        .await
        .map_err(qolip_error)?
        .into_iter()
        .map(|(code, order_id, cover)| (code, (order_id, cover)))
        .collect::<std::collections::HashMap<_, _>>();
    let items = entries
        .into_iter()
        .map(|entry| {
            let code = entry.code.trim().to_lowercase();
            let (order_id, cover) = images.get(&code).cloned().unwrap_or_default();
            serde_json::json!({
                "id": format!("qp1.{}", URL_SAFE_NO_PAD.encode(code.as_bytes())),
                "name": entry.name,
                "order_image_order_id": order_id,
                "cover_image_url": cover_image_url(&code, &cover),
            })
        })
        .collect::<Vec<_>>();
    Ok((
        [(header::CACHE_CONTROL, "private, no-store")],
        Json(serde_json::json!({"ok": true, "items": items, "storage_revision": storage_revision,
        "next_cursor": next_cursor, "has_more": has_more})),
    )
        .into_response())
}

pub async fn catalog_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DetailQuery>,
) -> Result<axum::response::Response, (StatusCode, Json<QolipErrorResponse>)> {
    let principal = authenticated_principal(&state, &headers).await?;
    ensure_qolip_access(&state, &principal).await?;
    let code = catalog_product_code(&query.id)
        .ok_or_else(|| bad_request("invalid_product_id"))?;
    let is_admin = crate::http::handlers::qolip::support::can_view_all_molds(&state, &principal).await;
    let products = state
        .qolip
        .catalog_detail(&principal, is_admin, &code)
        .await
        .map_err(qolip_error)?;
    if products.is_empty() {
        return Err(qolip_error(QolipError::ProductNotFound));
    }
    let item_codes = [code.clone()];
    let (images, information) = tokio::join!(
        state.qolip.catalog_image_refs(&item_codes),
        state.qolip.product_information_statuses(&item_codes),
    );
    let information_status = information
        .map_err(qolip_error)?
        .get(&code.trim().to_lowercase())
        .copied()
        .unwrap_or_default();
    let (order_id, cover) = images.map_err(qolip_error)?
        .into_iter()
        .find(|(item, _, _)| item.trim().eq_ignore_ascii_case(code.trim()))
        .map(|(_, order_id, cover)| (order_id, cover))
        .unwrap_or_default();
    let cover = cover_image_url(&code, &cover);
    let products = products
        .into_iter()
        .map(|product| QolipProductResponse {
            product,
            order_image_order_id: order_id.clone(),
            cover_image_url: cover.clone(),
        })
        .collect::<Vec<_>>();
    let products = super::with_molds(&state, products).await.map_err(qolip_error)?;
    Ok((
        [(header::CACHE_CONTROL, "private, no-store")],
        Json(serde_json::json!({
            "ok": true, "products": products, "information_status": information_status,
        })),
    )
        .into_response())
}

fn encode(value: &impl Serialize) -> Result<String, serde_json::Error> {
    serde_json::to_vec(value).map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
}

fn decode<T: serde::de::DeserializeOwned>(raw: &str) -> Option<T> {
    if raw.len() > 16384 {
        return None;
    }
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(raw).ok()?).ok()
}
