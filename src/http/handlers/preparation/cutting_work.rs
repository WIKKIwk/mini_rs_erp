use super::super::admin::production_maps::split_live;
use super::{ApiError, authorize, error, store};
use crate::{
    app::AppState,
    core::{
        auth::models::{Principal, PrincipalRole},
        gscale::{GscaleServiceError, models::MaterialReceiptPrintResponse},
        preparation::{
            PreparationError,
            cutting_work::{CuttingCommand, CuttingPlanRequest},
        },
    },
};
use crate::db::postgres_preparation::cutting_work::{
    CompletedCuttingPage, CuttingControl, CuttingPlanEdit, CuttingSequenceMove, CuttingSeriyoEdit, CuttingWorkMap,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};

async fn cutting_worker(state: &AppState, headers: &HeaderMap) -> Result<Principal, ApiError> {
    let token = super::super::auth::bearer_token(headers).unwrap_or_default();
    let principal = state.sessions.get(&token).await.map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"unauthorized"})),
        )
    })?;
    require_cutting_worker(state, principal).await
}

async fn require_cutting_worker(state: &AppState, principal: Principal) -> Result<Principal, ApiError> {
    if principal.role != PrincipalRole::TayyorlovIshchisi
        || !state
            .admin
            .principal_is_active(&principal)
            .await
            .map_err(|_| error(PreparationError::StoreFailed))?
    {
        return Err(error(PreparationError::Forbidden));
    }
    Ok(principal)
}

pub(super) async fn cutting_master(state: &AppState, headers: &HeaderMap) -> Result<Principal, ApiError> {
    require_active_master(state, authorize(state, headers).await?).await
}

pub(super) async fn require_active_master(state: &AppState, master: Principal) -> Result<Principal, ApiError> {
    if !state
        .admin
        .principal_is_active(&master)
        .await
        .map_err(|_| error(PreparationError::StoreFailed))?
    {
        return Err(error(PreparationError::Forbidden));
    }
    Ok(master)
}

pub(crate) async fn submit_cutting_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(plan): Json<CuttingPlanRequest>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?
        .submit_cutting_job(&master.ref_, plan)
        .await
        .map_err(error)?;
    Ok(Json(json!({"job": job})))
}

#[derive(Deserialize)]
pub(crate) struct SequenceQuery {
    apparatus_id: String,
}

pub(crate) async fn rezka_sequence(
    State(state): State<AppState>, headers: HeaderMap, Query(query): Query<SequenceQuery>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    split_live::master_snapshot(&state, &master.ref_, query.apparatus_id).await.map(Json)
}

pub(crate) async fn move_rezka_sequence(
    State(state): State<AppState>, headers: HeaderMap,
    Json(command): Json<crate::db::postgres_raw_material_split::sequence::RezkaMove>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let split = state.raw_material_split.as_ref().ok_or_else(|| error(PreparationError::StoreFailed))?;
    split.move_rezka(&master.ref_, command).await.map_err(super::super::raw_material_split::error)?;
    Ok(Json(json!({"ok":true})))
}

pub(crate) async fn cutting_work_map(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<CuttingWorkMap>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    store(&state)?.cutting_work_map(&master.ref_).await.map(Json).map_err(error)
}

pub(crate) async fn cutting_edit_source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?.cutting_edit_source(&master.ref_, id).await.map_err(error)?;
    Ok(Json(json!({"job": job})))
}

pub(crate) async fn edit_cutting_plan(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(edit): Json<CuttingPlanEdit>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?.edit_cutting_plan(&master.ref_, id, edit).await.map_err(error)?;
    Ok(Json(json!({"job": job})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LegacyCuttingWarehouse {
    revision: i64,
    warehouse: String,
}

pub(crate) async fn set_legacy_cutting_warehouse(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(input): Json<LegacyCuttingWarehouse>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?
        .set_legacy_cutting_warehouse(&master.ref_, id, input.revision, &input.warehouse)
        .await.map_err(error)?;
    Ok(Json(json!({"job": job})))
}

pub(crate) async fn move_cutting_sequence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(command): Json<CuttingSequenceMove>,
) -> Result<Json<CuttingWorkMap>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    store(&state)?.move_cutting_sequence(&master.ref_, command).await.map(Json).map_err(error)
}

pub(crate) async fn replace_cutting_seriyo(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(edit): Json<CuttingSeriyoEdit>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?.replace_cutting_seriyo(&master.ref_, id, edit).await.map_err(error)?;
    Ok(Json(json!({"job":job})))
}

pub(crate) async fn control_cutting_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(command): Json<CuttingControl>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let job = store(&state)?.control_cutting_job(&master.ref_, id, command).await.map_err(error)?;
    Ok(Json(json!({"job":job})))
}

async fn cutting_team(state: &AppState, actor: Principal) -> Result<i64, ApiError> {
    let worker = actor.role == PrincipalRole::TayyorlovIshchisi;
    let actor = if worker {
        require_cutting_worker(state, actor).await?
    } else {
        require_active_master(state, super::require_preparation_access(state, actor).await?).await?
    };
    store(state)?.cutting_live_team(&actor.ref_, worker).await.map_err(error)
}

pub(crate) async fn cutting_live(
    Query(query): Query<split_live::LiveQuery>,
    Query(window): Query<split_live::Window>,
    State(state): State<AppState>,
    axum::Extension(session): axum::Extension<crate::http::router::LiveSession>,
    ws: crate::http::ws::WebSocketUpgrade,
) -> Result<axum::response::Response, ApiError> {
    use axum::response::IntoResponse;
    if let Some(machine) = query.apparatus_id.clone() {
        let master = super::require_preparation_access(&state, session.principal.clone()).await?;
        let master = require_active_master(&state, master).await?;
        let ws = session.protect(ws, &state, |state, actor| async move {
            super::require_preparation_access(&state, actor).await.is_ok()
        }).with_denial_notices(
            Some(r#"{"type":"error","status":401}"#),
            Some(r#"{"type":"error","status":403}"#),
        );
        return split_live::master_upgrade(state, master.ref_, machine, ws, query);
    }
    let updates = state.warehouse_events.subscribe_preparation_cutting();
    let team = cutting_team(&state, session.principal.clone()).await?;
    let worker = session.principal.ref_.clone();
    let is_worker = session.principal.role == PrincipalRole::TayyorlovIshchisi;
    let store = store(&state)?.clone();
    let ws = session.protect(ws, &state, move |state, actor| async move {
        cutting_team(&state, actor).await.is_ok_and(|current| current == team)
    }).with_denial_notices(
        Some(r#"{"type":"error","status":401}"#),
        Some(r#"{"type":"error","status":403}"#),
    );
    if is_worker && query.epoch.is_some() {
        return split_live::upgrade(state, worker, ws, query, window, true);
    }
    Ok(ws.on_upgrade(move |socket| stream_cutting(socket, store, team, updates)).into_response())
}

async fn stream_cutting(
    mut socket: crate::http::ws::WebSocket,
    store: crate::db::postgres_preparation::PostgresPreparationStore,
    team: i64,
    mut updates: tokio::sync::broadcast::Receiver<Option<i64>>,
) {
    use crate::http::ws::Message;
    use std::{collections::BTreeMap, time::Duration};
    use tokio::{sync::broadcast::error::RecvError, time::timeout};
    const IO_TIMEOUT: Duration = Duration::from_secs(10);

    let mut previous = Vec::new();
    let mut revision = 0u64;
    loop {
        let Ok(Ok(map)) = timeout(IO_TIMEOUT, store.cutting_live_map(team)).await else {
            break;
        };
        let current = map.jobs.iter().map(|job| (job.id, job.revision)).collect::<Vec<_>>();
        if revision == 0 || previous != current {
            let frame = if revision == 0 {
                json!({"type":"snapshot","revision":1,"jobs":map.jobs,"sequence_version":map.sequence_version})
            } else {
                let known = previous.iter().copied().collect::<BTreeMap<_, _>>();
                let changed = map.jobs.iter().filter(|job| known.get(&job.id) != Some(&job.revision)).collect::<Vec<_>>();
                let mut frame = json!({"type":"delta","base_revision":revision,"revision":revision + 1,
                    "jobs":changed,"sequence_version":map.sequence_version});
                if !previous.iter().map(|(id, _)| id).eq(current.iter().map(|(id, _)| id)) {
                    let before = previous.iter().map(|(id, _)| id.to_string()).collect::<Vec<_>>();
                    let after = current.iter().map(|(id, _)| id.to_string()).collect::<Vec<_>>();
                    let edit = crate::http::handlers::admin::production_maps::sequence_delta::sequence_edit(&before, &after);
                    if let Some(edit) = edit {
                        frame["sequence_edit"] = edit;
                    } else {
                        frame["ids"] = json!(after);
                    }
                }
                frame
            };
            let message = Message::Text(crate::http::json_research::value_to_string(&frame).into());
            if !timeout(IO_TIMEOUT, socket.send(message)).await.is_ok_and(|result| result.is_ok()) {
                break;
            }
            revision += 1;
            previous = current;
        }
        loop {
            tokio::select! {
                updated = updates.recv() => match updated {
                    Ok(Some(changed)) if changed != team => continue,
                    Ok(_) | Err(RecvError::Lagged(_)) => break,
                    Err(RecvError::Closed) => return,
                },
                message = socket.recv() => match message {
                    Some(Ok(Message::Ping(bytes))) => {
                        if !timeout(IO_TIMEOUT, socket.send(Message::Pong(bytes))).await.is_ok_and(|result| result.is_ok()) {
                            return;
                        }
                    }
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return,
                    _ => {}
                }
            }
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct CompletedCuttingQuery {
    before_id: Option<i64>,
    #[serde(default)]
    q: String,
}

pub(crate) async fn completed_cutting_work(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CompletedCuttingQuery>,
) -> Result<Json<CompletedCuttingPage>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    store(&state)?
        .completed_cutting_work(&master.ref_, query.before_id, query.q.trim())
        .await
        .map(Json)
        .map_err(error)
}

pub(crate) async fn cutting_queue(
    Query(window): Query<split_live::Window>,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    if window.queue_limit.is_none() {
        return store(&state)?.cutting_queue(&worker.ref_).await.map(|q| Json(json!(q))).map_err(error);
    }
    split_live::snapshot(&state, &worker.ref_, window, true).await.map(Json)
}

#[derive(Deserialize)]
pub(crate) struct CuttingHistoryQuery {
    limit: Option<u16>,
    #[serde(default)]
    q: String,
}

pub(crate) async fn cutting_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CuttingHistoryQuery>,
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let limit = match query.limit.unwrap_or(10) {
        0 => None,
        limit @ (5 | 10 | 20 | 50) => Some(i64::from(limit)),
        _ => return Err(error(PreparationError::Invalid("Ro‘yxat chegarasi noto‘g‘ri"))),
    };
    let search = query.q.trim().trim_start_matches('#').trim();
    let jobs = store(&state)?
        .cutting_history(&worker.ref_, search, limit)
        .await
        .map_err(error)?;
    Ok(Json(json!({"jobs": jobs})))
}

pub(crate) async fn worker_apparatus(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let apparatus = store(&state)?.worker_apparatus(&worker.ref_).await.map_err(error)?;
    Ok(Json(json!({"apparatus": apparatus})))
}

#[derive(Deserialize)]
pub(crate) struct CuttingDay {
    date: Option<String>,
}

pub(crate) async fn cutting_daily(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CuttingDay>,
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let day = match query.date {
        Some(date) => chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")
            .map_err(|_| error(PreparationError::Invalid("Sana noto‘g‘ri")))?,
        None => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| error(PreparationError::StoreFailed))?;
            chrono::DateTime::from_timestamp(now.as_secs() as i64, 0)
                .ok_or_else(|| error(PreparationError::StoreFailed))?
                .with_timezone(&chrono_tz::Asia::Tashkent)
                .date_naive()
        }
    };
    let daily = store(&state)?
        .cutting_daily(&worker.ref_, day)
        .await
        .map_err(error)?;
    Ok(Json(json!({
        "date": day.to_string(),
        "apparatus": daily.apparatus,
        "jobs": daily.jobs,
        "splits": daily.splits,
    })))
}

pub(crate) async fn apply_cutting_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(command): Json<CuttingCommand>,
) -> Result<Json<Value>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let printer = command.bluetooth_printer.clone();
    let preparation = store(&state)?;
    let applied = preparation
        .apply_cutting_command(&worker, id, command)
        .await
        .map_err(error)?;
    if let Some((master, warehouse)) = applied.receipt_scope {
        state.warehouse_events.notify_updated(&warehouse, "raw_material_stock");
        state.warehouse_events.invalidate_preparation_journal(&master);
    }
    let mut response = json!({"job": applied.job});
    if let Some(printer) = printer {
        let mut print = None;
        if let Some(barcode) = applied.label_barcode {
            match preparation.cutting_roll_label(id, &worker.ref_, &barcode).await {
                Ok(mut label) => {
                    label.printer = printer.printer;
                    label.print_mode = printer.print_mode;
                    match state.gscale.label_saved_material_receipt(&label, &barcode, true).await {
                        Ok(label) => print = Some(label),
                        Err(failure) => tracing::warn!(job_id = id, %failure, "Cutting label preparation failed"),
                    }
                }
                Err(failure) => tracing::warn!(job_id = id, ?failure, "Cutting label receipt lookup failed"),
            }
        }
        response["print"] = json!(print);
    }
    Ok(Json(response))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingRollLabel {
    pub(super) barcode: String,
    printer: String,
    print_mode: String,
    driver_url: Option<String>,
}

pub(crate) async fn cutting_roll_label(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(input): Json<CuttingRollLabel>,
) -> Result<Json<MaterialReceiptPrintResponse>, ApiError> {
    let worker = cutting_worker(&state, &headers).await?;
    let label = store(&state)?.cutting_roll_label(id, &worker.ref_, &input.barcode)
        .await.map_err(error)?;
    print_roll(state, label, input).await
}

pub(super) async fn print_roll(
    state: AppState, mut label: crate::core::gscale::models::MaterialReceiptPrintRequest,
    input: CuttingRollLabel,
) -> Result<Json<MaterialReceiptPrintResponse>, ApiError> {
    let local = input.driver_url.is_none();
    label.driver_url = input.driver_url.unwrap_or_default();
    label.printer = input.printer;
    label.print_mode = input.print_mode;
    state.gscale.label_saved_material_receipt(&label, &input.barcode, local)
        .await
        .map(Json)
        .map_err(|failure| {
            let status = match failure {
                GscaleServiceError::InvalidInput(_) => StatusCode::BAD_REQUEST,
                GscaleServiceError::NotConfigured(_) => StatusCode::SERVICE_UNAVAILABLE,
                _ => StatusCode::BAD_GATEWAY,
            };
            (status, Json(json!({"code": failure.code(), "error": failure.to_string()})))
        })
}
