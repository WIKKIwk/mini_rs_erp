use axum::http::Method;

// Business requests are opt-in, even for cached or custom role assignments.
pub(super) fn allows(method: &Method, path: &str) -> bool {
    let Some(path) = path.strip_prefix("/v1/mobile/") else { return false };
    if matches!(path, "profile" | "profile/avatar" | "auth/logout" | "auth/live-ticket" | "push/token") {
        return true;
    }
    if path == "preparation/apparatus-settings" {
        return matches!(*method, Method::GET | Method::PUT | Method::PATCH);
    }
    if path == "director/sections" {
        return matches!(*method, Method::GET | Method::POST);
    }
    if method == Method::POST {
        return matches!(path, "admin/production-maps/production-report/matches"
            | "admin/production-maps/production-report/exports");
    }
    if method != Method::GET && method != Method::HEAD {
        return false;
    }
    if path.starts_with("admin/production-maps/production-report/exports/") {
        return true;
    }
    matches!(path, "me"
        | "waste/warehouses"
        | "qolip/blocks"
        | "qolip/locations"
        | "qolip/products/page"
        | "qolip/products/detail"
        | "qolip/products/cover"
        | "qolip/products"
        | "people/staff"
        | "people/incidents"
        | "director/metrics"
        | "director/molds"
        | "director/stock"
        | "director/preparation"
        | "preparation/production/orders"
        | "preparation/production/order"
        | "preparation/production/batch"
        | "admin/production-maps/audit"
        | "admin/production-maps/completion-requests"
        | "admin/production-maps/completion-request-decisions"
        | "admin/users/list"
        | "admin/workers/detail"
        | "admin/workers/profile-detail"
        | "admin/system-users/detail"
        | "admin/profile/avatar/view"
        | "admin/production-maps/production-report"
        | "admin/apparatus"
        | "admin/apparatus/options"
        | "admin/raw-material-assignments"
        | "admin/production-maps"
        | "admin/production-maps/sequence"
        | "admin/production-maps/live"
        | "admin/production-maps/order-page"
        | "admin/production-maps/order-summary"
        | "admin/production-maps/closed-order"
        | "admin/production-maps/order-image/view"
        | "admin/production-maps/wip-batches"
        | "admin/production-maps/completed-orders"
        | "admin/production-maps/closed-orders"
        | "admin/production-maps/progress-qr/report"
        | "admin/production-maps/progress-qr/history"
        | "admin/production-maps/queue-policies" | "profile/avatar/view" | "server/handshake" | "iroh-ticket" | "push-config")
}
