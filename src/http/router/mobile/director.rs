use axum::http::Method;

// Business requests are opt-in, even for cached or custom role assignments.
pub(super) fn allows(method: &Method, path: &str) -> bool {
    let Some(path) = path.strip_prefix("/v1/mobile/") else { return false };
    if matches!(path, "profile" | "profile/avatar" | "auth/logout" | "auth/live-ticket" | "push/token") {
        return true;
    }
    if method != Method::GET && method != Method::HEAD {
        return false;
    }
    matches!(path, "me" | "profile/avatar/view" | "server/handshake" | "iroh-ticket" | "push-config")
}
