use super::cutting_work::{CuttingRollLabel, cutting_master, print_roll};
use super::*;
use crate::core::gscale::models::MaterialReceiptPrintResponse;
use crate::db::postgres_preparation::opening_wip::OpeningRoll;

pub(crate) async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Query(query): axum::extract::Query<Resume>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let db = store(&state)?;
    match query.cursor.as_deref() {
        Some(cursor) => db.opening_frame(&master.ref_, Some(cursor)).await,
        None => db.opening_page(&master.ref_).await,
    }
    .map(Json)
    .map_err(error)
}

pub(crate) async fn receive(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(roll): Json<OpeningRoll>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let saved = store(&state)?
        .receive_opening(&master, roll)
        .await
        .map_err(error)?;
    if let Some(warehouse) = saved["warehouse"].as_str() {
        state
            .warehouse_events
            .notify_updated(warehouse, "raw_material_stock");
    }
    state
        .warehouse_events
        .invalidate_preparation_journal(&master.ref_);
    Ok(Json(saved))
}

#[derive(Deserialize)]
pub(crate) struct Cancel {
    barcode: String,
}

pub(crate) async fn cancel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<Cancel>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let warehouse = store(&state)?
        .cancel_opening(&master, &input.barcode)
        .await
        .map_err(error)?;
    state
        .warehouse_events
        .notify_updated(&warehouse, "raw_material_stock");
    state
        .warehouse_events
        .invalidate_preparation_journal(&master.ref_);
    Ok(Json(json!({"ok":true})))
}

pub(crate) async fn label(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CuttingRollLabel>,
) -> Result<Json<MaterialReceiptPrintResponse>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let label = store(&state)?
        .opening_label(&master.ref_, &input.barcode)
        .await
        .map_err(error)?;
    print_roll(state, label, input).await
}

#[derive(Deserialize)]
pub(crate) struct Resume {
    cursor: Option<String>,
}

async fn live_master(state: &AppState, actor: Principal) -> Result<Principal, ApiError> {
    let master = require_preparation_access(state, actor).await?;
    super::cutting_work::require_active_master(state, master).await
}

pub(crate) async fn live(
    State(state): State<AppState>,
    axum::extract::Query(query): axum::extract::Query<Resume>,
    axum::Extension(session): axum::Extension<crate::http::router::LiveSession>,
    ws: crate::http::ws::WebSocketUpgrade,
) -> Result<axum::response::Response, ApiError> {
    use crate::http::ws::Message;
    use axum::response::IntoResponse;
    use tokio::time::{Duration, timeout};
    let owner = live_master(&state, session.principal.clone()).await?.ref_;
    let db = store(&state)?.clone();
    let ws = session
        .protect(ws, &state, |state, actor| async move {
            live_master(&state, actor).await.is_ok()
        })
        .with_denial_notices(
            Some(r#"{"type":"error","status":401}"#),
            Some(r#"{"type":"error","status":403}"#),
        );
    Ok(ws.on_upgrade(move |mut socket| async move {
        let hub = &state.warehouse_events;
        // Subscribe before the first read and sample before each transaction:
        // a commit racing a snapshot is either in the read or wakes the loop.
        let mut changes = hub.subscribe_workers();
        let topics = ["preparation_orders".to_owned(), "preparation_opening".to_owned()];
        let mut cursor = query.cursor;
        let mut first = true;
        let deadline = Duration::from_secs(10);
        loop {
            let watermark = hub.worker_version(&topics);
            let read = db.opening_frame(&owner, cursor.as_deref());
            let Ok(Ok(frame)) = timeout(deadline, read).await else { return };
            cursor = frame["cursor"].as_str().map(str::to_owned);
            if first || frame["type"] != "unchanged" {
                let message = Message::Text(crate::http::json_research::value_to_string(&frame).into());
                if !matches!(timeout(deadline, socket.send(message)).await, Ok(Ok(_))) {
                    return;
                }
            }
            first = false;
            while hub.worker_version(&topics) == watermark {
                tokio::select! {
                    result = changes.recv() => {
                        if matches!(result, Err(tokio::sync::broadcast::error::RecvError::Closed)) {
                            return;
                        }
                    },
                    message = socket.recv() => match message {
                        Some(Ok(Message::Ping(bytes))) => {
                            let pong = socket.send(Message::Pong(bytes));
                            if !matches!(timeout(deadline, pong).await, Ok(Ok(_))) {
                                return;
                            }
                        },
                        Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return,
                        _ => {}
                    }
                }
            }
        }
    }).into_response())
}
