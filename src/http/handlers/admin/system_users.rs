use super::*;

use crate::core::admin::models::AdminUserListPage;
use crate::core::system_users::{SystemUser, SystemUserError, SystemUserUpsert};

#[derive(Debug, Deserialize)]
pub struct SystemUserIdQuery {
    id: Option<String>,
}

pub async fn system_users(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_capability(&state, &headers, Capability::AdminAccess).await?;
    match method {
        Method::GET => {
            let role = required_system_role(query.role.as_deref())?;
            if matches!(role, PrincipalRole::Director | PrincipalRole::Hr | PrincipalRole::Otk) && principal.role != PrincipalRole::Admin {
                return Err(forbidden());
            }
            state
                .system_users
                .users(
                    &role,
                    query.q.as_deref().unwrap_or_default(),
                    optional_search_limit(query.limit.as_deref(), 50, 500),
                )
                .await
                .map(json_response)
                .map_err(system_user_error)
        }
        Method::POST | Method::PUT => {
            let input: SystemUserUpsert = parse_json(&body)?;
            if matches!(input.role, PrincipalRole::Director | PrincipalRole::Hr | PrincipalRole::Otk) && (principal.role != PrincipalRole::Admin
                || (!input.id.trim().is_empty() && !input.id.trim().starts_with(&format!("{}_",system_role_key(&input.role))))) {
                return Err(forbidden());
            }
            require_brigader_identity_target(&principal, Some(&input.id))?;
            state
                .system_users
                .upsert_user(input)
                .await
                .map(json_response)
                .map_err(system_user_error)
        }
        _ => Err(method_not_allowed()),
    }
}

pub async fn system_user_detail(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<SystemUserIdQuery>,
) -> Result<Response, AdminError> {
    let principal = authorize_any_capability(&state, &headers, &[Capability::AdminAccess, Capability::DirectorAccess]).await?;
    require_brigader_identity_target(&principal, query.id.as_deref())?;
    if method != Method::GET {
        return Err(method_not_allowed());
    }
    let user = required_system_user(&state, query.id.as_deref()).await?;
    if matches!(user.role, PrincipalRole::Director | PrincipalRole::Hr | PrincipalRole::Otk) && principal.role != PrincipalRole::Admin {
        return Err(forbidden());
    }
    let mut detail = state
        .admin
        .system_user_detail(user)
        .await
        .map_err(|_| server_error("system user detail failed"))?;
    if principal.workspace_role() == PrincipalRole::Director {
        detail.code.clear();
        detail.code_locked = true;
        detail.code_retry_after_sec = 0;
    }
    detail.avatar_url = with_admin_profile_avatar_proxy(
        &headers,
        detail.avatar_url,
        system_role_key(&detail.role),
        &detail.id,
    );
    Ok(json_response(detail))
}

pub async fn system_user_code_regenerate(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<SystemUserIdQuery>,
) -> Result<Response, AdminError> {
    let principal = authorize_capability(&state, &headers, Capability::AdminAccess).await?;
    require_brigader_identity_target(&principal, query.id.as_deref())?;
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let user = required_system_user(&state, query.id.as_deref()).await?;
    if matches!(user.role, PrincipalRole::Director | PrincipalRole::Hr | PrincipalRole::Otk) && principal.role != PrincipalRole::Admin {
        return Err(forbidden());
    }
    state
        .admin
        .regenerate_system_user_code(user)
        .await
        .map(json_response)
        .map_err(|_| server_error("system user code regenerate failed"))
}

pub(super) async fn system_user_list_page(
    state: &AppState,
    query: &PageQuery,
) -> Result<AdminUserListPage, AdminError> {
    let limit = optional_search_limit(query.limit.as_deref(), 20, 50);
    let offset = optional_offset(query.offset.as_deref());
    let role = required_system_role(query.role.as_deref())?;
    let users = state
        .system_users
        .users(
            &role,
            query.q.as_deref().unwrap_or_default(),
            offset.saturating_add(limit).saturating_add(1),
        )
        .await
        .map_err(system_user_error)?;
    let has_more = users.len() > offset.saturating_add(limit);
    let items = state
        .admin
        .system_user_list_entries(users.into_iter().skip(offset).take(limit).collect())
        .await
        .map_err(|_| server_error("system user detail failed"))?;
    Ok(AdminUserListPage { items, has_more })
}

fn required_system_role(value: Option<&str>) -> Result<PrincipalRole, AdminError> {
    match value
        .unwrap_or("qolipchi")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "qolipchi" => Ok(PrincipalRole::Qolipchi),
        "boyoqchi" | "bo'yoqchi" | "bo‘yoqchi" => Ok(PrincipalRole::Boyoqchi),
        "tayyorlov_masteri" => Ok(PrincipalRole::TayyorlovMasteri),
        "homashyo_rezkachi" => Ok(PrincipalRole::HomashyoRezkachi),
        "sales_manager" => Ok(PrincipalRole::SalesManager),
        "brigader" => Ok(PrincipalRole::Brigader),
        "rezka_master" => Ok(PrincipalRole::RezkaMaster),
        "metalayzer" => Ok(PrincipalRole::Metalayzer),
        "hr" => Ok(PrincipalRole::Hr),
        "director" => Ok(PrincipalRole::Director),
        "otk" => Ok(PrincipalRole::Otk),
        "chiqindi_qabulchi" => Ok(PrincipalRole::ChiqindiQabulchi),
        _ => Err(bad_request("system user role is invalid")),
    }
}

fn system_role_key(role: &PrincipalRole) -> &'static str {
    match role {
        PrincipalRole::Qolipchi => "qolipchi",
        PrincipalRole::Boyoqchi => "boyoqchi",
        PrincipalRole::TayyorlovMasteri => "tayyorlov_masteri",
        PrincipalRole::HomashyoRezkachi => "homashyo_rezkachi",
        PrincipalRole::SalesManager => "sales_manager",
        PrincipalRole::Brigader => "brigader",
        PrincipalRole::RezkaMaster => "rezka_master",
        PrincipalRole::Metalayzer => "metalayzer",
        PrincipalRole::Hr => "hr",
        PrincipalRole::Director => "director",
        PrincipalRole::Otk => "otk",
        PrincipalRole::ChiqindiQabulchi => "chiqindi_qabulchi",
        _ => "system_user",
    }
}

async fn required_system_user(
    state: &AppState,
    id: Option<&str>,
) -> Result<SystemUser, AdminError> {
    let id = id.unwrap_or_default().trim();
    if id.is_empty() {
        return Err(bad_request("system user id is required"));
    }
    state
        .system_users
        .users_by_ids(&[id.to_string()])
        .await
        .map_err(system_user_error)?
        .into_iter()
        .next()
        .ok_or_else(|| not_found("system user not found"))
}

fn system_user_error(error: SystemUserError) -> AdminError {
    match error {
        SystemUserError::MissingName => bad_request("system user name is required"),
        SystemUserError::MissingPhone => bad_request("system user phone is required"),
        SystemUserError::InvalidRole => bad_request("system user role is invalid"),
        SystemUserError::DuplicatePhone => bad_request("system user phone already exists"),
        SystemUserError::NotFound => not_found("system user not found"),
        SystemUserError::StoreFailed => server_error("system user store failed"),
    }
}

// Access state is keyed by directory ref across roles. A new native user must
// never reuse a built-in account's ref to read or replace its credentials.
pub(super) fn require_brigader_identity_target(
    principal: &crate::core::auth::models::Principal,
    target: Option<&str>,
) -> Result<(), AdminError> {
    let target = target.unwrap_or_default().trim();
    if principal.workspace_role() == PrincipalRole::Brigader
        && (target.to_ascii_lowercase().starts_with("director_")
            || target.to_ascii_lowercase().starts_with("hr_")
            || target.to_ascii_lowercase().starts_with("otk_")
            || ["admin", "werka", "material_taminotchi"]
                .iter()
                .any(|reserved| target.eq_ignore_ascii_case(reserved)))
    {
        return Err(forbidden());
    }
    Ok(())
}
