use super::*;
use crate::core::auth::models::{Principal, PrincipalRole};
use crate::db::postgres_qolip::samples::{Create, Error, Store};
use axum::http::header;
use serde::Deserialize;
use serde_json::{Value, json};

type Failure = (StatusCode, Json<QolipErrorResponse>);
type Response = Result<([(header::HeaderName, &'static str); 1], Json<Value>), Failure>;

fn response(value: Value) -> Response {
    Ok(([(header::CACHE_CONTROL, "private, no-store")], Json(value)))
}
fn failure(err: Error) -> Failure {
    match err {
        Error::Conflict => conflict("sample_request_conflict"),
        Error::Missing => (
            StatusCode::NOT_FOUND,
            Json(QolipErrorResponse::new("sample_not_found")),
        ),
        Error::Db(e) => {
            tracing::error!(%e, "qolip sample storage");
            qolip_error(QolipError::StoreFailed)
        }
    }
}

async fn access<'a>(
    state: &'a AppState,
    headers: &HeaderMap,
) -> Result<(&'a Store, Principal, Vec<String>), Failure> {
    let actor = authenticated_principal(state, headers).await?;
    if actor.role != PrincipalRole::Qolipchi
        || actor.ref_.trim().is_empty()
        || !state
            .admin
            .principal_has_capability(&actor, Capability::QolipManage)
            .await
    {
        return Err(forbidden());
    }
    let allowed = state
        .qolip
        .warehouses_for_principal(&actor, false)
        .await
        .map_err(qolip_error)?;
    if allowed.is_empty() {
        return Err(forbidden());
    }
    let db = state
        .qolip_samples
        .as_ref()
        .ok_or_else(|| qolip_error(QolipError::StoreFailed))?;
    Ok((db, actor, allowed))
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Products {
    q: String,
    with_samples: bool,
    offset: i64,
}

pub async fn products(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<Products>,
) -> Response {
    let (db, _, allowed) = access(&state, &headers).await?;
    if q.q.len() > 256 || q.offset < 0 {
        return Err(bad_request("invalid_query"));
    }
    let mut products = db
        .products(&allowed, q.with_samples, q.q.trim(), q.offset)
        .await
        .map_err(failure)?;
    let more = products.len() > 50;
    products.truncate(50);
    let codes = products
        .iter()
        .map(|p| p.item_code.clone())
        .collect::<Vec<_>>();
    let images = state
        .qolip
        .catalog_image_refs(&codes)
        .await
        .map_err(qolip_error)?;
    let items = products
        .into_iter()
        .map(|product| {
            let code = product.item_code.trim().to_lowercase();
            let mut row = json!(product);
            if let Some((_, order, cover)) = images.iter().find(|(key, _, _)| key == &code) {
                row["order_image_order_id"] = json!(order);
                row["cover_image_url"] = json!(catalog::cover_image_url(&code, cover));
            }
            row
        })
        .collect::<Vec<_>>();
    response(json!({"items":items,"warehouses":allowed,"more":more}))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct History {
    item_code: String,
    #[serde(default)]
    before: i64,
}
pub async fn history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<History>,
) -> Response {
    let (db, _, allowed) = access(&state, &headers).await?;
    if q.item_code.trim().is_empty() || q.before < 0 {
        return Err(bad_request("invalid_history"));
    }
    let mut samples = db
        .history(&allowed, &q.item_code, 0, q.before)
        .await
        .map_err(failure)?;
    let more = samples.len() > 50;
    samples.truncate(50);
    response(json!({"samples":samples,"more":more}))
}

#[derive(Deserialize)]
pub struct Lookup {
    qr: String,
}
pub async fn lookup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<Lookup>,
) -> Response {
    let (db, _, allowed) = access(&state, &headers).await?;
    let id =
        q.qr.strip_prefix("QA-")
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|id| *id > 0 && format!("QA-{id}") == q.qr)
            .ok_or_else(|| bad_request("invalid_sample_qr"))?;
    let sample = db
        .history(&allowed, "", id, 0)
        .await
        .map_err(failure)?
        .pop()
        .ok_or_else(|| failure(Error::Missing))?;
    response(sample)
}

pub async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<Create>,
) -> Response {
    let (db, actor, allowed) = access(&state, &headers).await?;
    if !allowed.contains(&req.warehouse) {
        return Err(forbidden());
    }
    if req.item_code.trim().is_empty() || !(16..=128).contains(&req.request_id.len()) {
        return Err(bad_request("invalid_sample"));
    }
    response(db.create(&actor, &req).await.map_err(failure)?)
}
