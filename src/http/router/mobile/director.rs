use axum::http::Method;

// Business requests are opt-in, even for cached or custom role assignments.
pub(super) fn allows(method: &Method, path: &str) -> bool {
    let Some(path) = path.strip_prefix("/v1/mobile/") else { return false };
    if matches!(path, "profile" | "profile/google" | "profile/credentials" | "profile/avatar" | "auth/logout" | "auth/live-ticket" | "push/token") {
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
        | "director/qadoq"
        | "director/metrics"
        | "director/molds"
        | "director/stock"
        | "director/preparation"
        | "director/preparation/workspace"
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

// Only the eight master modules and their supporting reads/printing. The
// normal handlers still enforce the selected master's capabilities and scope.
pub(super) fn preparation_operation(method: &Method, path: &str) -> bool {
    let Some(path) = path.strip_prefix("/v1/mobile/") else { return false };
    if let Some(op) = path.strip_prefix("preparation/") {
        return match op.split('/').next().unwrap_or_default() {
            "apparatus-settings" => method == Method::GET,
            "snapshot" | "history" | "material-stock" | "production" | "orders" |
            "formula-orders" | "formula-catalog" | "formula-sets" | "formula-variants" |
            "formulas" | "materials" | "order-materials" | "warehouses" | "receipts" |
            "receipt-reversals" | "consumptions" | "transfers" | "cutting" |
            "rezka-sequence" | "rezka-plan" | "rezka-machines" | "rezka-layout" => true,
            _ => false,
        };
    }
    matches!(path, "raw-material-paddons" | "gscale/items" | "gscale/material-receipt/print"
        | "gscale/material-receipt/simple" | "admin/raw-material-stock" |
        "admin/raw-material-assignments" | "admin/raw-material-history")
        || path.starts_with("raw-material-paddons/")
        || path.starts_with("admin/inventory/")
        || path.starts_with("admin/raw-material-stock/reprint/")
        || path.starts_with("admin/raw-material-assignments/")
        || path.starts_with("rps/batch/")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn director_workspace_is_limited_to_master_modules() {
        for path in ["preparation/orders/mark-cut", "preparation/cutting/work-map/sequence",
            "preparation/production/notes", "preparation/receipts", "admin/inventory/transfers",
            "raw-material-paddons", "preparation/materials", "preparation/formula-variants"] {
            let route = format!("/v1/mobile/{path}");
            assert!(preparation_operation(&Method::POST, &route));
            assert!(!allows(&Method::POST, &route));
        }
        for path in ["me", "profile", "auth/logout", "admin/system-users", "preparation/workers",
            "preparation/opening-wip", "preparation/opening-wip/cancel", "preparation/apparatus-settings"] {
            assert!(!preparation_operation(&Method::POST, &format!("/v1/mobile/{path}")));
        }
    }
}
