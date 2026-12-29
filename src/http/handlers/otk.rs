use crate::{
    app::AppState,
    core::{
        auth::models::{Principal, PrincipalRole},
        authz::Capability,
    },
    db::postgres_production_map::otk::{Create, Error, Store},
};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, Method, StatusCode, header},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/mobile/otk/orders", get(orders))
        .route("/v1/mobile/otk/samples", get(samples).post(create))
        .route("/v1/mobile/otk/lookup", get(lookup))
}

pub(crate) fn allows(method: &Method, path: &str) -> bool {
    match path.strip_prefix("/v1/mobile/").unwrap_or_default() {
        "otk/orders"
        | "otk/lookup"
        | "me"
        | "profile/avatar/view"
        | "server/handshake"
        | "iroh-ticket"
        | "push-config" => method == Method::GET,
        "otk/samples" => method == Method::GET || method == Method::POST,
        "profile"
        | "profile/google"
        | "profile/credentials"
        | "profile/avatar"
        | "auth/logout"
        | "push/token" => true,
        _ => false,
    }
}

type Failure = (StatusCode, Json<Value>);
type Response = Result<([(header::HeaderName, &'static str); 1], Json<Value>), Failure>;

fn failure(status: StatusCode, code: &str) -> Failure {
    (status, Json(json!({"code":code})))
}
fn response(result: Result<Value, Error>) -> Response {
    result
        .map(|v| ([(header::CACHE_CONTROL, "no-store")], Json(v)))
        .map_err(|err| match err {
            Error::Invalid => failure(StatusCode::BAD_REQUEST, "otk_invalid"),
            Error::Missing => failure(StatusCode::NOT_FOUND, "otk_missing"),
            Error::Conflict => failure(StatusCode::CONFLICT, "otk_changed"),
            other => {
                tracing::error!(%other,"OTK storage");
                failure(StatusCode::SERVICE_UNAVAILABLE, "otk_unavailable")
            }
        })
}

async fn access<'a>(
    state: &'a AppState,
    headers: &HeaderMap,
    order_history: bool,
) -> Result<(&'a Store, Principal), Failure> {
    let unauthorized = || failure(StatusCode::UNAUTHORIZED, "unauthorized");
    let token = super::auth::bearer_token(headers).ok_or_else(unauthorized)?;
    let actor = state
        .sessions
        .get(&token)
        .await
        .map_err(|_| unauthorized())?;
    let allowed = match actor.role {
        PrincipalRole::Otk => {
            state
                .admin
                .principal_has_capability(&actor, Capability::OtkAccess)
                .await
        }
        PrincipalRole::Admin if order_history => {
            state
                .admin
                .principal_has_capability(&actor, Capability::AdminAccess)
                .await
        }
        _ => false,
    };
    if !allowed || actor.ref_.trim().is_empty() {
        return Err(failure(StatusCode::FORBIDDEN, "forbidden"));
    }
    Ok((
        state
            .otk
            .as_ref()
            .ok_or_else(|| failure(StatusCode::SERVICE_UNAVAILABLE, "otk_unavailable"))?,
        actor,
    ))
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Orders {
    q: String,
    apparatus: String,
    offset: i64,
    with_samples: bool,
}
async fn orders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<Orders>,
) -> Response {
    let (db, _) = access(&state, &headers, false).await?;
    response(
        db.orders(&q.q, &q.apparatus, q.offset, q.with_samples)
            .await,
    )
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct History {
    order_id: String,
    before: i64,
}
async fn samples(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<History>,
) -> Response {
    let (db, _) = access(&state, &headers, q.order_id.starts_with("zakaz-")).await?;
    response(db.samples(&q.order_id, 0, q.before).await)
}
#[derive(Deserialize)]
struct Lookup {
    qr: String,
}
async fn lookup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<Lookup>,
) -> Response {
    let (db, _) = access(&state, &headers, false).await?;
    let qr = q.qr.trim();
    if qr.is_empty() || qr.len() > 512 {
        return response(Err(Error::Invalid));
    }
    if let Some(raw) = qr.strip_prefix("OTK-") {
        let Some(id) = raw
            .parse::<i64>()
            .ok()
            .filter(|n| *n > 0 && n.to_string() == raw)
        else {
            return response(Err(Error::Invalid));
        };
        return response(db.samples("", id, 0).await.and_then(|data| {
            data["samples"]
                .get(0)
                .map(|sample| json!({"sample":sample}))
                .ok_or(Error::Missing)
        }));
    }
    response(db.lookup_roll(qr).await)
}
async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<Create>,
) -> Response {
    let (db, actor) = access(&state, &headers, false).await?;
    response(db.create(&actor, req).await)
}
