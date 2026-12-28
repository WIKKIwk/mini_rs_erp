use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    app::AppState,
    core::{
        auth::models::{Principal, PrincipalRole},
        authz::Capability,
        production_map::{QueueActionActor, queue_state::apparatus_matches_assigned},
    },
    db::postgres_waste_bins::{PostgresWasteBinStore, WasteBinAccessInput, WasteBinError},
};

mod operators;

type ApiError = (StatusCode, Json<Value>);
type ApiResponse = ([(header::HeaderName, &'static str); 1], Json<Value>);

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/mobile/waste/daily", get(daily))
        .route("/v1/mobile/waste/bins", get(list))
        .route("/v1/mobile/waste/bins/active", get(active))
        .route("/v1/mobile/waste/bins/detail", get(detail))
        .route("/v1/mobile/waste/bins/history", get(history))
        .route("/v1/mobile/waste/bins/options", get(options))
        .route("/v1/mobile/waste/bins/register", post(register))
        .route("/v1/mobile/waste/bins/configure", post(configure))
        .route("/v1/mobile/waste/bins/assign", post(assign))
        .route("/v1/mobile/waste/bins/submit", post(submit))
        .route("/v1/mobile/waste/bins/reconcile", post(reconcile))
        .route("/v1/mobile/waste/warehouses", get(warehouses))
        .route("/v1/mobile/waste/bins/receive", post(receive))
        .route(
            "/v1/mobile/waste/bins/destination",
            post(record_destination),
        )
        .route("/v1/mobile/waste/bins/reset", post(reset))
}

fn error(status: StatusCode, code: &'static str, message: &'static str) -> ApiError {
    (status, Json(json!({"code": code, "error": message})))
}

fn forbidden() -> ApiError {
    error(
        StatusCode::FORBIDDEN,
        "forbidden",
        "Bu amal uchun ruxsat yo‘q",
    )
}

fn domain_error(err: WasteBinError) -> ApiError {
    let (status, message) = match err {
        WasteBinError::InvalidInput => (StatusCode::BAD_REQUEST, "Chiqindi ma’lumotini tekshiring"),
        WasteBinError::NotFound => (
            StatusCode::NOT_FOUND,
            "Chiqindi qutisi yoki partiyasi topilmadi",
        ),
        WasteBinError::Conflict => (
            StatusCode::CONFLICT,
            "Quti yoki partiya holati o‘zgargan. Yangilang",
        ),
        WasteBinError::Forbidden => (StatusCode::FORBIDDEN, "Bu amal uchun ruxsat yo‘q"),
        WasteBinError::DiscrepancyNoteRequired => (StatusCode::CONFLICT, "Tafovut sababini yozing"),
        WasteBinError::ExpectedWeightChanged => (
            StatusCode::CONFLICT,
            "Qayd etilgan vazn o‘zgardi. Yangilangan vaznni tekshirib, qayta tasdiqlang",
        ),
        WasteBinError::WarehouseRequired => (StatusCode::BAD_REQUEST, "Chiqindi omborini tanlang"),
        WasteBinError::WarehouseNotAssigned => (
            StatusCode::FORBIDDEN,
            "Bu chiqindi ombori sizga biriktirilmagan",
        ),
        WasteBinError::StoreFailed => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Chiqindi ma’lumoti saqlanmadi. Qayta tekshiring",
        ),
    };
    error(status, err.code(), message)
}

fn result(value: Result<Value, WasteBinError>) -> Result<ApiResponse, ApiError> {
    value
        .map(|value| ([(header::CACHE_CONTROL, "no-store")], Json(value)))
        .map_err(domain_error)
}

fn warehouse_credit(
    state: &AppState,
    value: Result<Value, WasteBinError>,
) -> Result<ApiResponse, ApiError> {
    let snapshot = value.map_err(domain_error)?;
    if let Some(warehouse) = snapshot
        .pointer("/cycle/receipt/warehouse")
        .and_then(Value::as_str)
    {
        state
            .warehouse_events
            .notify_updated(warehouse, "waste_receipt");
    }
    result(Ok(snapshot))
}

fn store(state: &AppState) -> Result<&PostgresWasteBinStore, ApiError> {
    state.waste_bins.as_ref().ok_or_else(|| {
        error(
            StatusCode::SERVICE_UNAVAILABLE,
            "waste_unavailable",
            "Chiqindi qutilari hozir mavjud emas",
        )
    })
}

async fn principal(state: &AppState, headers: &HeaderMap) -> Result<Principal, ApiError> {
    let token = super::auth::bearer_token(headers).ok_or_else(|| {
        error(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Avval akkauntga kiring",
        )
    })?;
    state.sessions.get(&token).await.map_err(|_| {
        error(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Avval akkauntga kiring",
        )
    })
}

async fn is_receiver(state: &AppState, principal: &Principal) -> bool {
    principal.role == PrincipalRole::ChiqindiQabulchi
        && state
            .admin
            .principal_has_capability(principal, Capability::WasteReceive)
            .await
}

async fn can_inspect_all(state: &AppState, principal: &Principal) -> bool {
    is_receiver(state, principal).await
        || (principal.role == PrincipalRole::Admin
            && state
                .admin
                .principal_has_capability(principal, Capability::AdminAccess)
                .await)
}

async fn receiver(state: &AppState, headers: &HeaderMap) -> Result<QueueActionActor, ApiError> {
    let principal = principal(state, headers).await?;
    if !is_receiver(state, &principal).await {
        return Err(forbidden());
    }
    Ok(actor(&principal))
}

async fn warehouses(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<ApiResponse, ApiError> {
    let principal = principal(&state, &headers).await?;
    let receiver_ref = if is_receiver(&state, &principal).await {
        Some(principal.ref_.as_str())
    } else if principal.role == PrincipalRole::Director
        && state.admin.principal_has_capability(&principal, Capability::DirectorAccess).await
    {
        None
    } else if principal.role == PrincipalRole::Admin
        && state
            .admin
            .principal_has_capability(&principal, Capability::AdminAccess)
            .await
    {
        None
    } else {
        return Err(forbidden());
    };
    result(store(&state)?.warehouses(receiver_ref).await)
}

fn actor(principal: &Principal) -> QueueActionActor {
    QueueActionActor {
        role: actor_role(principal.role).into(),
        ref_: principal.ref_.clone(),
        display_name: principal.display_name.clone(),
    }
}

fn actor_role(role: PrincipalRole) -> &'static str {
    match role {
        PrincipalRole::ChiqindiQabulchi => "chiqindi_qabulchi",
        PrincipalRole::RezkaMaster => "rezka_master",
        PrincipalRole::TayyorlovMasteri => "tayyorlov_masteri",
        PrincipalRole::Metalayzer => "metalayzer",
        PrincipalRole::HomashyoRezkachi => "homashyo_rezkachi",
        _ => "aparatchi",
    }
}

async fn operator_scope(
    state: &AppState,
    principal: &Principal,
    apparatus: &str,
    write: bool,
) -> Result<(), ApiError> {
    let capability = operator_capability(principal.role, write).ok_or_else(forbidden)?;
    if !state
        .admin
        .principal_has_capability(principal, capability)
        .await
        || !apparatus_matches_assigned(
            apparatus,
            &state.principal_assigned_apparatus(principal).await,
        )
    {
        return Err(forbidden());
    }
    state
        .production_maps
        .resolve_canonical_apparatus_text(apparatus)
        .await
        .map_err(|_| {
            error(
                StatusCode::CONFLICT,
                "waste_apparatus_unavailable",
                "Apparat hozir faol emas",
            )
        })?;
    Ok(())
}

fn operator_capability(role: PrincipalRole, write: bool) -> Option<Capability> {
    Some(match role {
        PrincipalRole::Aparatchi | PrincipalRole::RezkaMaster if write => {
            Capability::ApparatusQueueManage
        }
        PrincipalRole::Aparatchi | PrincipalRole::RezkaMaster => Capability::ApparatusQueueRead,
        PrincipalRole::TayyorlovMasteri => Capability::PreparationAccess,
        PrincipalRole::Metalayzer => Capability::MetalayzerAccess,
        PrincipalRole::HomashyoRezkachi => Capability::RawMaterialSplitAccess,
        _ => return None,
    })
}

#[derive(Deserialize)]
struct DailyQuery {
    date: String,
}

async fn daily(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DailyQuery>,
) -> Result<ApiResponse, ApiError> {
    let principal = principal(&state, &headers).await?;
    let day = chrono::NaiveDate::parse_from_str(&query.date, "%Y-%m-%d")
        .map_err(|_| error(StatusCode::BAD_REQUEST, "invalid_date", "Sanani tekshiring"))?;
    let (unit, entries) = match principal.role {
        PrincipalRole::Aparatchi
            if state
                .admin
                .principal_has_capability(&principal, Capability::ApparatusQueueRead)
                .await =>
        {
            let entries = store(&state)?
                .daily_entries(&actor(&principal), day)
                .await
                .map_err(domain_error)?;
            ("kg", entries)
        }
        PrincipalRole::TayyorlovIshchisi => {
            if !state
                .admin
                .principal_is_active(&principal)
                .await
                .map_err(|_| domain_error(WasteBinError::StoreFailed))?
            {
                return Err(forbidden());
            }
            let preparation = state.preparation.as_ref().ok_or_else(|| {
                error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "waste_unavailable",
                    "Astatka qaydlari hozir mavjud emas",
                )
            })?;
            let entries = preparation
                .daily_cutting_remainders(&principal.ref_, day)
                .await
                .map_err(|err| {
                    tracing::warn!(%err, "could not read daily preparation remainders");
                    domain_error(WasteBinError::StoreFailed)
                })?;
            ("m", entries)
        }
        _ => return Err(forbidden()),
    };
    result(Ok(json!({"date": day.to_string(), "unit": unit, "entries": entries})))
}

#[derive(Deserialize)]
struct ListQuery {
    status: Option<String>,
    apparatus_id: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<ApiResponse, ApiError> {
    let principal = principal(&state, &headers).await?;
    let status = query.status.as_deref();
    let apparatus = query.apparatus_id.as_deref().map(str::trim);
    if can_inspect_all(&state, &principal).await {
        return result(store(&state)?.list(status, apparatus).await);
    }
    let apparatus = apparatus.ok_or_else(forbidden)?;
    operator_scope(&state, &principal, apparatus, false).await?;
    result(
        store(&state)?
            .list_for_operator(status, apparatus)
            .await,
    )
}

#[derive(Deserialize)]
struct ApparatusQuery {
    apparatus_id: String,
}

async fn active(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ApparatusQuery>,
) -> Result<ApiResponse, ApiError> {
    let principal = principal(&state, &headers).await?;
    let apparatus = query.apparatus_id.trim();
    if can_inspect_all(&state, &principal).await {
        return result(store(&state)?.active(apparatus).await);
    }
    operator_scope(&state, &principal, apparatus, false).await?;
    result(
        store(&state)?
            .active_for_operator(apparatus, &actor(&principal))
            .await,
    )
}

#[derive(Deserialize)]
struct DetailQuery {
    code: String,
    apparatus_id: Option<String>,
    cycle_id: Option<String>,
}

async fn detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DetailQuery>,
) -> Result<ApiResponse, ApiError> {
    let principal = principal(&state, &headers).await?;
    let cycle_id = query.cycle_id.as_deref();
    if can_inspect_all(&state, &principal).await {
        let store = store(&state)?;
        return result(match cycle_id {
            Some(cycle_id) => store.detail_cycle(&query.code, cycle_id).await,
            None => store.detail(&query.code).await,
        });
    }
    let apparatus = query.apparatus_id.as_deref().ok_or_else(forbidden)?.trim();
    operator_scope(&state, &principal, apparatus, false).await?;
    result(
        store(&state)?
            .detail_for_operator(&query.code, cycle_id, apparatus)
            .await,
    )
}

#[derive(Deserialize)]
struct CodeQuery {
    code: String,
}

async fn history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CodeQuery>,
) -> Result<ApiResponse, ApiError> {
    let principal = principal(&state, &headers).await?;
    if !can_inspect_all(&state, &principal).await {
        return Err(forbidden());
    }
    result(store(&state)?.history(&query.code).await)
}

#[derive(Deserialize)]
struct OptionsQuery {
    #[serde(default)]
    apparatus_only: bool,
}

async fn options(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OptionsQuery>,
) -> Result<ApiResponse, ApiError> {
    receiver(&state, &headers).await?;
    if query.apparatus_only {
        return result(Ok(json!({
            "apparatuses": operators::apparatus_options(&state).await?,
        })));
    }
    // Older mobile builds still load the operator catalog for their form.
    let catalog = operators::catalog(&state).await?;
    result(Ok(json!(catalog)))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegisterRequest {
    #[serde(alias = "code")]
    request_id: String,
    tare_kg: f64,
    tolerance_kg: Option<f64>,
    name: String,
    apparatus_ids: Vec<String>,
    waste_mode: Option<String>,
    #[serde(rename = "operators")]
    _legacy_operators: Option<serde::de::IgnoredAny>,
}

async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<RegisterRequest>,
) -> Result<ApiResponse, ApiError> {
    let actor = receiver(&state, &headers).await?;
    let access = WasteBinAccessInput {
        name: input.name,
        apparatus_ids: input.apparatus_ids,
        waste_mode: input.waste_mode,
    };
    operators::validate_apparatuses(&state, &access.apparatus_ids, access.waste_mode.as_deref()).await?;
    result(
        store(&state)?
            .register(
                &input.request_id,
                input.tare_kg,
                input.tolerance_kg,
                &access,
                &actor,
            )
            .await,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigureRequest {
    code: String,
    tare_kg: Option<f64>,
    tolerance_kg: Option<f64>,
    name: String,
    apparatus_ids: Vec<String>,
    waste_mode: Option<String>,
    #[serde(rename = "operators")]
    _legacy_operators: Option<serde::de::IgnoredAny>,
}

async fn configure(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<ConfigureRequest>,
) -> Result<ApiResponse, ApiError> {
    let actor = receiver(&state, &headers).await?;
    let access = WasteBinAccessInput {
        name: input.name,
        apparatus_ids: input.apparatus_ids,
        waste_mode: input.waste_mode,
    };
    operators::validate_apparatuses(&state, &access.apparatus_ids, access.waste_mode.as_deref()).await?;
    result(
        store(&state)?
            .configure(
                &input.code,
                input.tare_kg,
                input.tolerance_kg,
                &access,
                &actor,
            )
            .await,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AssignRequest {
    code: String,
    apparatus_id: String,
}

async fn assign(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<AssignRequest>,
) -> Result<ApiResponse, ApiError> {
    let principal = principal(&state, &headers).await?;
    operator_scope(&state, &principal, &input.apparatus_id, true).await?;
    result(
        store(&state)?
            .assign(&input.code, input.apparatus_id.trim(), &actor(&principal))
            .await,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SubmitRequest {
    code: String,
    cycle_id: String,
    apparatus_id: String,
    replacement_code: Option<String>,
}

async fn submit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<SubmitRequest>,
) -> Result<ApiResponse, ApiError> {
    let principal = principal(&state, &headers).await?;
    operator_scope(&state, &principal, &input.apparatus_id, true).await?;
    let store = store(&state)?;
    if !store
        .cycle_matches_apparatus(&input.code, &input.cycle_id, &input.apparatus_id)
        .await
        .map_err(domain_error)?
    {
        return Err(forbidden());
    }
    result(
        store
            .submit(
                &input.code,
                &input.cycle_id,
                input.replacement_code.as_deref(),
                &actor(&principal),
            )
            .await,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReconcileRequest {
    code: String,
    cycle_id: String,
    apparatus_id: String,
    entry_ids: Vec<String>,
}

async fn reconcile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<ReconcileRequest>,
) -> Result<ApiResponse, ApiError> {
    let principal = principal(&state, &headers).await?;
    operator_scope(&state, &principal, &input.apparatus_id, true).await?;
    let store = store(&state)?;
    if !store
        .cycle_matches_apparatus(&input.code, &input.cycle_id, &input.apparatus_id)
        .await
        .map_err(domain_error)?
    {
        return Err(forbidden());
    }
    result(
        store
            .reconcile(
                &input.code,
                &input.cycle_id,
                &input.entry_ids,
                &actor(&principal),
            )
            .await,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReceiveRequest {
    code: String,
    cycle_id: String,
    #[serde(default)]
    warehouse_id: String,
    gross_kg: f64,
    checked_expected_kg: Option<f64>,
    checked_split: Option<crate::core::production_map::WasteSplit>,
    actual_split: Option<crate::core::production_map::WasteSplit>,
    measurement_source: String,
    #[serde(default)]
    note: String,
}

async fn receive(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<ReceiveRequest>,
) -> Result<ApiResponse, ApiError> {
    let actor = receiver(&state, &headers).await?;
    warehouse_credit(
        &state,
        store(&state)?
            .receive_materials(
                &input.code,
                &input.cycle_id,
                &input.warehouse_id,
                input.gross_kg,
                &input.measurement_source,
                &input.note,
                &actor,
                input.checked_expected_kg,
                input.checked_split,
                input.actual_split,
            )
            .await,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DestinationRequest {
    code: String,
    cycle_id: String,
    warehouse_id: String,
}

async fn record_destination(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<DestinationRequest>,
) -> Result<ApiResponse, ApiError> {
    let actor = receiver(&state, &headers).await?;
    warehouse_credit(
        &state,
        store(&state)?
            .record_legacy_destination(&input.code, &input.cycle_id, &input.warehouse_id, &actor)
            .await,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResetRequest {
    code: String,
    cycle_id: String,
}

async fn reset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<ResetRequest>,
) -> Result<ApiResponse, ApiError> {
    let actor = receiver(&state, &headers).await?;
    result(
        store(&state)?
            .reset(&input.code, &input.cycle_id, &actor)
            .await,
    )
}
