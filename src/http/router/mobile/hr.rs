use axum::http::Method;

pub(super) fn allows(method: &Method, path: &str) -> bool {
    let Some(path) = path.strip_prefix("/v1/mobile/") else {
        return false;
    };
    match path {
        "people/card" | "people/incident" => method == Method::POST,
        "people/staff" | "people/incidents" => method == Method::GET,
        "profile" | "profile/google" | "profile/credentials" | "profile/avatar" | "auth/logout" | "push/token" => true,
        "me" | "profile/avatar/view" | "server/handshake" | "iroh-ticket" | "push-config" => {
            method == Method::GET
        }
        _ => false,
    }
}
