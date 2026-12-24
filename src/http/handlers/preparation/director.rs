use super::*;

pub(super) async fn require_director(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<String, ApiError> {
    let token = super::super::auth::bearer_token(headers).unwrap_or_default();
    let viewer = state.sessions.get(&token).await.map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"unauthorized"})),
        )
    })?;
    if viewer.role != PrincipalRole::Director
        || !state
            .admin
            .principal_has_capability(&viewer, Capability::DirectorAccess)
            .await
    {
        return Err(error(PreparationError::Forbidden));
    }
    Ok(viewer.ref_)
}

pub(crate) async fn qadoq(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let owner = require_director(&state, &headers).await?;
    Ok(Json(json!({
        "ref": owner,
        "capabilities": crate::core::authz::capability_codes_for_role(PrincipalRole::Brigader),
    })))
}

// The master's identity only selects the existing warehouse and journal scopes.
pub(super) async fn director_master(
    state: &AppState,
    headers: &HeaderMap,
    id: &str,
) -> Result<Principal, ApiError> {
    require_director(state, headers).await?;
    lookup_master(state, id).await
}

pub(super) async fn lookup_master(state: &AppState, id: &str) -> Result<Principal, ApiError> {
    let master = state
        .system_users
        .users_by_ids(&[id.to_owned()])
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"master_lookup"})),
            )
        })?
        .into_iter()
        .find(|u| u.id == id && u.role == PrincipalRole::TayyorlovMasteri)
        .ok_or_else(|| error(PreparationError::Forbidden))?;
    Ok(Principal {
        role: master.role,
        ref_: master.id,
        display_name: master.name,
        legal_name: String::new(),
        phone: master.phone,
        avatar_url: String::new(),
    })
}

#[derive(Deserialize)]
pub struct MasterQuery {
    master_ref: String,
}

pub async fn director_preparation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<MasterQuery>,
) -> Result<Json<Value>, ApiError> {
    let master = director_master(&state, &headers, &query.master_ref).await?;
    let scopes = warehouse_material_scopes(&state, &master).await?;
    let mut snapshot = store(&state)?
        .snapshot_with_warehouse_material_scopes(&master.ref_, &scopes)
        .await
        .map_err(error)?;
    snapshot["history"] = json!([]);
    Ok(Json(snapshot))
}

#[derive(Deserialize)]
pub struct StockQuery {
    #[serde(default)]
    after: String,
}

pub async fn director_stock(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StockQuery>,
) -> Result<Json<Value>, ApiError> {
    require_director(&state, &headers).await?;
    store(&state)?
        .director_stock(&query.after)
        .await
        .map(Json)
        .map_err(error)
}

async fn material_options(state: &AppState) -> Result<BTreeMap<String, String>, ApiError> {
    Ok(state
        .calculate_materials
        .list()
        .await
        .map_err(|_| error(PreparationError::StoreFailed))?
        .into_iter()
        .filter(|m| m.active)
        .map(|m| (m.id, m.name))
        .collect())
}

pub(crate) async fn sections(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    require_director(&state, &headers).await?;
    let mut result = store(&state)?.sections().await.map_err(error)?;
    result["materials"] = json!(material_options(&state).await?);
    Ok(Json(result))
}

pub(crate) async fn save_section(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut input): Json<crate::db::postgres_preparation::sections::SectionInput>,
) -> Result<Json<Value>, ApiError> {
    let editor = require_director(&state, &headers).await?;
    input.validate().map_err(error)?;
    let catalog = material_options(&state).await?;
    let section = store(&state)?
        .save_section(input, &editor, &catalog)
        .await
        .map_err(error)?;
    Ok(Json(json!({"saved":true,"section":section})))
}
