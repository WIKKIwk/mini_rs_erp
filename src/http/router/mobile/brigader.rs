//! Brigaders reuse administrative components within the requested workspace.
//! Keep its closed endpoint boundary alongside the existing capability checks.
use crate::{
    app::AppState,
    core::{auth::models::PrincipalRole, authz::Capability},
    http::handlers::auth::bearer_token,
};
use axum::{
    Json,
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

pub(super) async fn enforce_scope(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    if request.extensions().get::<super::LiveSession>().is_some() {
        return next.run(request).await;
    }
    let qadoq = request.headers().get("x-director-workspace");
    if let Some(value) = qadoq {
        let Some(token) = bearer_token(request.headers()) else {
            return StatusCode::UNAUTHORIZED.into_response();
        };
        let Ok(actor) = state.sessions.get(&token).await else {
            return StatusCode::UNAUTHORIZED.into_response();
        };
        let path = request.uri().path();
        if value != "qadoq" || request.headers().get_all("x-director-workspace").iter().count() != 1
            || crate::http::handlers::preparation::workspace::Workspace::requested(request.headers())
            || actor.role != PrincipalRole::Director || actor.ref_.is_empty()
            || !allows(request.method(), path)
            || (path.starts_with("/v1/mobile/auth/") && path != "/v1/mobile/auth/live-ticket")
            || matches!(path, "/v1/mobile/me" | "/v1/mobile/profile" | "/v1/mobile/profile/avatar")
            || !state.admin.principal_has_capability(&actor, Capability::DirectorAccess).await
        {
            return StatusCode::FORBIDDEN.into_response();
        }
        if request.method() != Method::GET && path != "/v1/mobile/auth/live-ticket" {
            tracing::info!(director = %actor.ref_, path, "Director Qadoq operation");
        }
        return crate::core::auth::models::QADOQ_DIRECTOR.scope(actor.ref_, next.run(request)).await;
    }
    if let Some(token) = bearer_token(request.headers())
        && let Ok(principal) = state.sessions.get(&token).await
    {
        if crate::http::handlers::preparation::workspace::Workspace::requested(request.headers()) {
            let path = request.uri().path();
            if principal.role != PrincipalRole::Director
                || !(super::director::preparation_operation(request.method(), path)
                    || path == "/v1/mobile/auth/live-ticket")
                || !state.admin.principal_has_capability(&principal, Capability::DirectorAccess).await
            {
                return StatusCode::FORBIDDEN.into_response();
            }
            if request.method() != Method::GET && path != "/v1/mobile/auth/live-ticket" {
                tracing::info!(director = %principal.ref_, path, "director preparation request");
            }
            let Some(target) = crate::http::handlers::preparation::workspace::Workspace::from_headers(request.headers()) else {
                return StatusCode::FORBIDDEN.into_response();
            };
            return crate::db::postgres_preparation::sections::DIRECTOR_SECTION
                .scope(target.section_id, next.run(request)).await;
        }
        let allowed = match principal.role {
            PrincipalRole::Otk => crate::http::handlers::otk::allows(request.method(), request.uri().path())
                && (request.uri().path() == "/v1/mobile/auth/logout"
                    || state.admin.principal_has_capability(&principal, Capability::OtkAccess).await),
            PrincipalRole::Hr => super::hr::allows(request.method(), request.uri().path())
                && (request.uri().path() == "/v1/mobile/auth/logout"
                    || state.admin.principal_has_capability(&principal, Capability::HrAccess).await),
            PrincipalRole::Director => super::director::allows(request.method(), request.uri().path())
                && (request.uri().path() == "/v1/mobile/auth/logout"
                    || state.admin.principal_has_capability(&principal, Capability::DirectorAccess).await),
            PrincipalRole::Brigader => allows(request.method(), request.uri().path()),
            PrincipalRole::TayyorlovIshchisi => matches!(
                request.uri().path(),
                "/v1/mobile/me" | "/v1/mobile/profile" | "/v1/mobile/profile/avatar"
                    | "/v1/mobile/profile/avatar/view" | "/v1/mobile/profile/google" | "/v1/mobile/profile/credentials" | "/v1/mobile/auth/logout"
            ) || allows_preparation_cutting(request.method(), request.uri().path()),
            PrincipalRole::RezkaMaster => {
                super::rezka_master::allows(request.method(), request.uri().path())
                    && state
                        .admin
                        .principal_has_capability(&principal, Capability::RezkaMasterAccess)
                        .await
            }
            _ => true,
        };
        if !allowed {
            return (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({"error":"forbidden"})),
            )
                .into_response();
        }
    }
    next.run(request).await
}

fn allows_preparation_cutting(method: &Method, path: &str) -> bool {
    if method == Method::GET {
        return matches!(path,
            "/v1/mobile/preparation/worker-apparatus"
                | "/v1/mobile/preparation/cutting/queue"
                | "/v1/mobile/preparation/cutting/daily"
                | "/v1/mobile/preparation/cutting/history"
                | "/v1/mobile/raw-material-split/snapshot"
                | "/v1/mobile/raw-material-split/source"
                | "/v1/mobile/metalayzer/material");
    }
    method == Method::POST
        && (matches!(path, "/v1/mobile/auth/live-ticket" | "/v1/mobile/preparation/cutting/correction" | "/v1/mobile/metalayzer/complete" | "/v1/mobile/raw-material-split/start" | "/v1/mobile/raw-material-split/split" | "/v1/mobile/raw-material-split/print")
            || path
                .strip_prefix("/v1/mobile/preparation/cutting/queue/")
                .and_then(|value| value.strip_suffix("/action").or_else(|| value.strip_suffix("/label")))
                .is_some_and(|id| id.parse::<i64>().is_ok_and(|id| id > 0)))
}

fn under(path: &str, root: &str) -> bool {
    path == root
        || path
            .strip_prefix(root)
            .is_some_and(|tail| tail.starts_with('/'))
}

pub(super) fn allows(method: &Method, path: &str) -> bool {
    if *method == Method::OPTIONS {
        return true;
    }
    let Some(path) = path.strip_prefix("/v1/mobile/") else {
        return path == "/v1/telegram/start";
    };
    if matches!(path, "preparation/production/notes/scan" | "layer-roll-readings") {
        return *method == Method::GET;
    }
    // Ordinary account, communication and the dependencies of the shared pages.
    if [
        "auth",
        "profile",
        "chat",
        "notifications",
        "push",
        "calculate",
        "returned-paint",
        "rps/batch",
        "material-link-requests",
        "worker-material-use",
        "stock-entry",
    ]
    .iter()
    .any(|root| under(path, root))
    {
        return true;
    }
    if [
        "admin/production-maps",
        "admin/pending-orders",
        "admin/combos",
        "admin/suppliers",
        "admin/customers",
        "admin/material-taminotchilar",
        "admin/system-users",
        "admin/workers",
        "admin/worker-groups",
        "admin/items",
        "admin/item-groups",
        "admin/apparatus",
        "admin/apparatus-collections",
        "admin/factory-locations",
        "admin/warehouses",
        "admin/inventory",
        "admin/calculate-materials",
        "admin/raw-material-rules",
        "admin/raw-material-assignments",
        "admin/raw-material-start-receipt",
        "admin/raw-material-start-requirements",
        "admin/raw-material-intake",
        "admin/raw-material-intake-candidates",
        "admin/raw-material-stock",
        "admin/raw-material-history",
        "admin/app-update/settings",
        "admin/werka/code/regenerate",
    ]
    .iter()
    .any(|root| under(path, root))
    {
        return true;
    }
    if path == "admin/role-assignments" {
        return matches!(*method, Method::GET | Method::PUT);
    }
    if matches!(*method, Method::GET | Method::HEAD) {
        return matches!(
            path,
            "me" | "server/handshake"
                | "iroh-ticket"
                | "push-config"
                | "admin/users/list"
                | "admin/activity"
                | "admin/roles"
                | "admin/capabilities"
                | "admin/profile/avatar/view"
        ) || under(path, "app-update/android")
            || under(path, "qolip")
            || matches!(path, "gscale/items" | "gscale/material-tasks");
    }
    matches!(
        path,
        "gscale/material-receipt/print" | "gscale/material-receipt/simple"
    ) && *method == Method::POST
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preparation_worker_can_read_their_apparatus() {
        let path = "/v1/mobile/preparation/worker-apparatus";
        assert!(allows_preparation_cutting(&Method::GET, path));
        assert!(!allows_preparation_cutting(&Method::PATCH, path));
        assert!(!allows_preparation_cutting(
            &Method::GET,
            "/v1/mobile/preparation/workers",
        ));
    }

    #[test]
    fn preparation_worker_history_is_read_only_and_separate_from_master_history() {
        let path = "/v1/mobile/preparation/cutting/history";
        assert!(allows_preparation_cutting(&Method::GET, path));
        assert!(!allows_preparation_cutting(&Method::POST, path));
        assert!(!allows_preparation_cutting(
            &Method::GET,
            "/v1/mobile/preparation/cutting/work-map/completed",
        ));
    }

    #[test]
    fn preparation_metalayzer_uses_only_lookup_and_complete_alongside_worker_feed() {
        let read = "/v1/mobile/metalayzer/material";
        let write = "/v1/mobile/metalayzer/complete";
        assert!(allows_preparation_cutting(&Method::GET, read));
        assert!(allows_preparation_cutting(&Method::POST, write));
        assert!(!allows_preparation_cutting(&Method::POST, read));
        assert!(!allows_preparation_cutting(&Method::GET, write));
        assert!(!allows_preparation_cutting(&Method::GET, "/v1/mobile/metalayzer/materials"));
    }

    #[test]
    fn preparation_rezka_workers_can_read_save_and_print_guided_cuts() {
        for path in [
            "/v1/mobile/raw-material-split/snapshot",
            "/v1/mobile/raw-material-split/source",
        ] {
            assert!(allows_preparation_cutting(&Method::GET, path));
            assert!(!allows_preparation_cutting(&Method::POST, path));
        }
        for path in [
            "/v1/mobile/auth/live-ticket",
            "/v1/mobile/raw-material-split/start",
            "/v1/mobile/raw-material-split/split",
            "/v1/mobile/raw-material-split/print",
        ] {
            assert!(allows_preparation_cutting(&Method::POST, path));
            assert!(!allows_preparation_cutting(&Method::GET, path));
        }
        assert!(!allows_preparation_cutting(
            &Method::POST,
            "/v1/mobile/raw-material-split/issues",
        ));
    }

    #[test]
    fn brigader_reuses_requested_admin_operations_and_closes_system_administration() {
        for path in [
            "admin/production-maps/queue-action",
            "admin/production-maps/move",
            "admin/production-maps/paddons/management-settings",
            "admin/app-update/settings",
            "admin/workers",
            "admin/system-users",
            "admin/items",
            "admin/item-groups",
            "admin/apparatus/new/aasx",
            "admin/factory-locations/state",
            "admin/warehouses",
            "admin/raw-material-rules",
            "admin/calculate-materials",
            "calculate/orders",
        ] {
            assert!(
                allows(&Method::POST, &format!("/v1/mobile/{path}")),
                "{path}"
            );
        }
        for path in [
            "admin/settings",
            "admin/roles",
            "admin/telegram/settings",
            "admin/push-config",
            "admin/system/monitor",
            "admin/system/backups",
            "admin/emergency-reset/orders",
            "admin/training/restart",
            "admin/items-forged",
        ] {
            assert!(
                !allows(&Method::POST, &format!("/v1/mobile/{path}")),
                "{path}"
            );
        }
        assert!(allows(&Method::GET, "/v1/mobile/admin/roles"));
        assert!(!allows(&Method::PUT, "/v1/mobile/admin/roles"));
    }
}
