use super::{brigader, rezka_master, sales};
use crate::app::AppState;
use crate::core::auth::models::{Principal, PrincipalRole};
use crate::core::authz::Capability;
use crate::core::session::scoped_ticket::{issue_ticket, TicketScope};
use crate::http::handlers::auth::bearer_token;
use crate::http::handlers::preparation::workspace::Workspace;
use crate::http::ws::AccessDenial;
use axum::{
    extract::{Query, Request, State},
    http::{header, HeaderMap, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;

#[derive(Clone)]
pub struct LiveSession {
    pub(crate) principal: Principal,
    pub(crate) digest: [u8; 32],
    pub(crate) workspace: Option<Workspace>,
}

impl LiveSession {
    pub(crate) async fn current_actor(&self, state: &AppState) -> Result<Principal, AccessDenial> {
        let actor = state.sessions.get_by_digest(&self.digest).await
            .map_err(|_| AccessDenial::Unauthorized)?;
        if actor.workspace_role() != actor.role
            && !state.admin.principal_has_capability(&actor, Capability::DirectorAccess).await
        {
            return Err(AccessDenial::Forbidden);
        }
        match &self.workspace {
            Some(target) => target.resolve(state, &actor).await.map_err(|_| AccessDenial::Forbidden),
            None => Ok(actor),
        }
    }

    /// Revalidate the exact issuing session and route privilege before data
    /// leaves this connection and while the connection is idle.
    pub(crate) fn protect<F, Fut>(
        &self,
        ws: crate::http::ws::WebSocketUpgrade,
        state: &AppState,
        check: F,
    ) -> crate::http::ws::WebSocketUpgrade
    where
        F: Fn(std::sync::Arc<AppState>, Principal) -> Fut + Clone + Send + Sync + 'static,
        Fut: std::future::Future<Output = bool> + Send + 'static,
    {
        let state = std::sync::Arc::new(state.clone());
        let role = self.principal.role;
        let principal_ref: std::sync::Arc<str> = self.principal.ref_.as_str().into();
        let session = self.clone();
        ws.with_authorization(move || {
            let state = state.clone();
            let principal_ref = principal_ref.clone();
            let check = check.clone();
            let session = session.clone();
            async move {
                let actor = session.current_actor(&state).await?;
                if actor.role != role || actor.ref_ != principal_ref.as_ref() {
                    return Err(AccessDenial::Unauthorized);
                }
                if actor.role == PrincipalRole::RezkaMaster
                    && !state.admin.principal_has_capability(&actor, Capability::RezkaMasterAccess).await
                {
                    return Err(AccessDenial::Forbidden);
                }
                if check(state, actor).await { Ok(()) } else { Err(AccessDenial::Forbidden) }
            }
        })
    }
}

#[derive(Deserialize)]
pub(super) struct LiveTicketRequest {
    path: String,
}

#[derive(Deserialize)]
struct Credentials {
    ticket: Option<String>,
    token: Option<String>,
    workspace_section: Option<String>,
    workspace_master: Option<String>,
    workspace_qadoq: Option<bool>,
}

fn qadoq_scope(path: &str) -> String {
    serde_json::json!(["qadoq", path]).to_string()
}

fn live_scope(path: &str, target: &Workspace) -> String {
    serde_json::json!([path, target.section_id, target.master_ref]).to_string()
}

const SPLIT_LIVE: &str = "/v1/mobile/raw-material-split/live";

fn is_private_live_path(path: &str) -> bool {
    matches!(path,
        "/v1/mobile/admin/warehouses/live" | "/v1/mobile/admin/system/monitor/live"
        | "/v1/mobile/admin/inventory/live" | "/v1/mobile/admin/production-maps/live"
        | "/v1/mobile/production-tasks/live" | "/v1/mobile/preparation/orders/live"
        | "/v1/mobile/preparation/opening-wip/live"
        | SPLIT_LIVE
        | "/v1/mobile/preparation/formulas/live" | "/v1/mobile/preparation/cutting/live")
}

async fn role_allows(state: &AppState, actor: &Principal, method: &Method, path: &str) -> bool {
    if path == "/v1/mobile/preparation/opening-wip/live" {
        return actor.role == PrincipalRole::TayyorlovMasteri
            && state.admin.principal_has_capability(actor, Capability::PreparationAccess).await;
    }
    if path == SPLIT_LIVE {
        return actor.role == PrincipalRole::TayyorlovIshchisi;
    }
    match actor.role {
        PrincipalRole::Hr => super::hr::allows(method, path) && state.admin
            .principal_has_capability(actor, Capability::HrAccess).await,
        PrincipalRole::Director => super::director::allows(method, path) && state.admin
            .principal_has_capability(actor, Capability::DirectorAccess).await,
        PrincipalRole::SalesManager => sales::allows(method, path),
        PrincipalRole::Brigader => brigader::allows(method, path),
        PrincipalRole::RezkaMaster => rezka_master::allows(method, path) && state.admin
            .principal_has_capability(actor, Capability::RezkaMasterAccess).await,
        _ => true,
    }
}

pub(super) async fn issue(
    State(state): State<AppState>, headers: HeaderMap, Json(input): Json<LiveTicketRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    let token = bearer_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let actor = state.sessions.get(&token).await.map_err(|_| StatusCode::UNAUTHORIZED)?;
    if !is_private_live_path(&input.path) {
        return Err(StatusCode::BAD_REQUEST);
    }
    if actor.role == PrincipalRole::TayyorlovIshchisi && !matches!(input.path.as_str(), SPLIT_LIVE | "/v1/mobile/preparation/cutting/live") {
        return Err(StatusCode::FORBIDDEN);
    }
    let path = if actor.workspace_role() != actor.role {
        if !brigader::allows(&Method::GET, &input.path) {
            return Err(StatusCode::FORBIDDEN);
        }
        qadoq_scope(&input.path)
    } else if Workspace::requested(&headers) {
        let target = Workspace::from_headers(&headers).ok_or(StatusCode::FORBIDDEN)?;
        if !super::director::preparation_operation(&Method::GET, &input.path) {
            return Err(StatusCode::FORBIDDEN);
        }
        target.resolve(&state, &actor).await.map_err(|_| StatusCode::FORBIDDEN)?;
        live_scope(&input.path, &target)
    } else if !role_allows(&state, &actor, &Method::GET, &input.path).await {
        return Err(StatusCode::FORBIDDEN);
    } else { input.path };
    let ticket = issue_ticket(&token, TicketScope::Live { path: &path });
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(serde_json::json!({ "ticket": ticket }))))
}

pub(super) async fn authenticate(
    State(state): State<AppState>, mut req: Request, next: Next,
) -> Response {
    let path = req.uri().path();
    if !is_private_live_path(path) {
        return next.run(req).await;
    }
    let Ok(Query(query)) = Query::<Credentials>::try_from_uri(req.uri()) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    // Never let a second credential select a different principal downstream.
    let has_header = req.headers().contains_key(header::AUTHORIZATION);
    let legacy = query.token.is_some();
    let token = match (has_header, query.token, &query.ticket) {
        (true, None, None) => bearer_token(req.headers()),
        (false, Some(token), None) if state.legacy_ws_query_token_until
            .is_some_and(|until| time::OffsetDateTime::now_utc() < until) => Some(token),
        (false, None, Some(_)) => None,
        _ => return StatusCode::UNAUTHORIZED.into_response(),
    };
    let workspace = match (query.workspace_section, query.workspace_master) {
        (None, None) => None,
        (Some(section_id), Some(master_ref)) if query.ticket.is_some()
            && super::director::preparation_operation(req.method(), path) =>
            Some(Workspace { section_id, master_ref }),
        _ => return StatusCode::FORBIDDEN.into_response(),
    };
    let qadoq = query.workspace_qadoq.unwrap_or(false);
    if qadoq && (workspace.is_some() || query.ticket.is_none() || !brigader::allows(req.method(), path)) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut session = if let Some(token) = &token {
        let Ok(principal) = state.sessions.get(token).await else {
            return StatusCode::UNAUTHORIZED.into_response();
        };
        LiveSession { principal, workspace: None, digest: crate::core::session::session_digest(token) }
    } else if let Some(ticket) = query.ticket {
        let scope = if qadoq { Some(qadoq_scope(path)) }
            else { workspace.as_ref().map(|target| live_scope(path, target)) };
        let Ok((digest, principal)) = state.sessions
            .resolve_ticket(&ticket, TicketScope::Live { path: scope.as_deref().unwrap_or(path) }).await else {
            return StatusCode::UNAUTHORIZED.into_response();
        };
        LiveSession { principal, digest, workspace }
    } else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    if let Some(target) = &session.workspace {
        let Ok(master) = target.resolve(&state, &session.principal).await else {
            return StatusCode::FORBIDDEN.into_response();
        };
        session.principal = master;
    }
    if qadoq {
        if session.principal.role != PrincipalRole::Director
            || !state.admin.principal_has_capability(&session.principal, Capability::DirectorAccess).await
        {
            return StatusCode::FORBIDDEN.into_response();
        }
    } else if !role_allows(&state, &session.principal, req.method(), path).await {
        return StatusCode::FORBIDDEN.into_response();
    }
    let migration = legacy.then(|| {
        let version = req.headers().get("x-app-version").map(|header| {
            header.to_str().ok().filter(|v| !v.is_empty() && v.len() <= 128
                && !v.bytes().any(|b| b.is_ascii_control() || b"?&=".contains(&b))
                && !token.as_deref().is_some_and(|secret| v.contains(secret)))
                .unwrap_or("[redacted]").to_owned()
        });
        (path.to_owned(), session.principal.role, version)
    });
    let section = session.workspace.as_ref().map(|target| target.section_id.clone());
    let owner = qadoq.then(|| session.principal.ref_.clone());
    req.extensions_mut().insert(session);
    let response = match section {
        Some(id) => crate::db::postgres_preparation::sections::DIRECTOR_SECTION
            .scope(id, next.run(req)).await,
        None => match owner {
            Some(id) => crate::core::auth::models::QADOQ_DIRECTOR.scope(id, next.run(req)).await,
            None => next.run(req).await,
        },
    };
    if response.status() == StatusCode::SWITCHING_PROTOCOLS
        && let Some((route, role, app_version)) = migration
    {
        tracing::info!(%route, ?role, app_version = app_version.as_deref(), "legacy_ws_query_connected");
    }
    response
}
