//! Preparation split queues share the worker delivery protocol. Only the
//! projection (stock rolls and personal split history) differs.
use super::{
    live_delta::{self, map_patch, sequence_map_patch},
    live_hub::{FeedView, StateFeed, StateFeedData},
};
use crate::{
    app::AppState,
    core::{
        auth::models::{Principal, PrincipalRole},
        raw_material_split::SplitError,
    },
    http::{
        router::LiveSession,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
};
use axum::{
    Extension,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc, time::Duration};
use tokio::{sync::broadcast::error::RecvError, time::timeout};

pub(super) struct SplitView {
    epoch: String,
    scope: String,
    revision: u64,
    rolls: BTreeMap<String, Value>,
    history: BTreeMap<String, Value>,
    sequences: BTreeMap<String, Vec<String>>,
}

impl FeedView for SplitView {
    fn cursor(&self) -> (&str, &str, u64) {
        (&self.epoch, &self.scope, self.revision)
    }
}

fn publish(data: &mut StateFeedData<SplitView>, snapshot: &mut Value) -> Result<(), SplitError> {
    let scope = snapshot["scope"].as_str().ok_or(SplitError::StoreFailed)?;
    let mut sequences = BTreeMap::new();
    let mut index = |field: &str, key: &str| -> Result<_, SplitError> {
        let mut rows = BTreeMap::new();
        let mut ids = Vec::new();
        for row in snapshot[field].as_array().ok_or(SplitError::StoreFailed)? {
            let id = row[key]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or(SplitError::StoreFailed)?;
            if rows.insert(id.to_owned(), row.clone()).is_some() {
                return Err(SplitError::StoreFailed);
            }
            ids.push(id.to_owned());
        }
        sequences.insert(field.to_owned(), ids);
        Ok(rows)
    };
    let rolls = index("queue", "stock_id")?;
    let history = index("history", "id")?;
    let before = data.view.as_ref().filter(|view| view.scope == scope);
    let mut patch = json!({});
    if let Some(old) = before {
        if let Some(change) = map_patch(&old.rolls, &rolls) {
            patch["queue"] = change;
        }
        if let Some(change) = map_patch(&old.history, &history) {
            patch["history"] = change;
        }
        if let Some(change) = sequence_map_patch(&old.sequences, &sequences) {
            patch["sequences"] = change;
        }
    }
    let epoch = before
        .map(|old| old.epoch.clone())
        .unwrap_or_else(|| format!("{:032x}", rand::random::<u128>()));
    let revision = before.map_or(1, |old| old.revision + u64::from(patch != json!({})));
    let patch = crate::http::json_research::value_to_string(&patch);
    data.replace(
        SplitView {
            epoch: epoch.clone(),
            scope: scope.to_owned(),
            revision,
            rolls,
            history,
            sequences,
        },
        (patch.len() <= live_delta::MAX_STATE_DELTA_BYTES - 512).then(|| Arc::from(patch)),
    );
    snapshot["epoch"] = json!(epoch);
    snapshot["rev"] = json!(revision);
    Ok(())
}

async fn refresh(
    state: &AppState,
    worker: &str,
    feed: &StateFeed<SplitView>,
) -> Result<Value, SplitError> {
    // Serialize REST and socket reads for an actor so a slow older read
    // can never be published as a newer revision.
    let mut data = feed.data.lock().await;
    let store = state
        .raw_material_split
        .as_ref()
        .ok_or(SplitError::StoreFailed)?;
    let mut snapshot = store.preparation_snapshot(worker).await?;
    publish(&mut data, &mut snapshot)?;
    Ok(snapshot)
}

pub(crate) async fn snapshot(state: &AppState, worker: &str) -> Result<Value, SplitError> {
    let feed = state.production_state_live.split_feed(worker);
    refresh(state, worker, &feed).await
}

#[derive(Deserialize)]
pub(crate) struct Cursor {
    epoch: String,
    scope: String,
    rev: u64,
}

async fn authorized_scope(state: &AppState, actor: &Principal) -> Option<String> {
    if actor.role != PrincipalRole::TayyorlovIshchisi
        || !state.admin.principal_is_active(actor).await.ok()?
    {
        return None;
    }
    state
        .raw_material_split
        .as_ref()?
        .preparation_live_scope(&actor.ref_)
        .await
        .ok()
}

pub(crate) async fn live(
    State(state): State<AppState>,
    Extension(session): Extension<LiveSession>,
    Query(cursor): Query<Cursor>,
    ws: WebSocketUpgrade,
) -> Result<Response, StatusCode> {
    let scope = authorized_scope(&state, &session.principal)
        .await
        .ok_or(StatusCode::FORBIDDEN)?;
    let worker = session.principal.ref_.clone();
    let ws = session
        .protect(ws, &state, move |state, actor| {
            let scope = scope.clone();
            async move { authorized_scope(&state, &actor).await == Some(scope) }
        })
        .with_denial_notices(
            Some(r#"{"type":"error","status":401}"#),
            Some(r#"{"type":"error","status":403}"#),
        );
    Ok(ws
        .on_upgrade(move |socket| stream(state, socket, worker, cursor))
        .into_response())
}

async fn stream(state: AppState, mut socket: WebSocket, worker: String, mut cursor: Cursor) {
    let mut events = state.warehouse_events.subscribe_inventory();
    let feed = state.production_state_live.split_feed(&worker);
    let mut initial = true;
    loop {
        match timeout(Duration::from_secs(15), refresh(&state, &worker, &feed)).await {
            Ok(Ok(_)) => {}
            Ok(Err(SplitError::Forbidden)) => {
                let _ = live_delta::send(&mut socket, json!({"type":"error","status":403})).await;
                return;
            }
            _ => return,
        }
        let delivery = live_delta::delivery(
            &feed,
            &cursor.epoch,
            Some(cursor.rev),
            &cursor.scope,
            initial,
        )
        .await;
        if !live_delta::send_delivery(&mut socket, &delivery, initial).await {
            return;
        }
        let Some(rev) = delivery.delivered_revision() else {
            return;
        };
        cursor.rev = rev;
        initial = false;
        loop {
            tokio::select! {
                event = events.recv() => match event {
                    Ok(()) | Err(RecvError::Lagged(_)) => break,
                    Err(RecvError::Closed) => return,
                },
                message = socket.recv() => match message {
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return,
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(scope: &str, rolls: &[&str]) -> Value {
        json!({"scope":scope,"history":[],"queue":rolls.iter().map(|id| json!({"stock_id":id})).collect::<Vec<_>>()})
    }

    #[tokio::test]
    async fn split_live_replays_only_changed_rows_and_completed_work() {
        let feed = super::super::StateLiveHub::default().split_feed("worker");
        let mut first = view("large", &["parent", "unchanged"]);
        publish(&mut *feed.data.lock().await, &mut first).unwrap();
        let epoch = first["epoch"].as_str().unwrap();
        let mut started = first.clone();
        started["queue"][0]["started_at"] = json!("now");
        publish(&mut *feed.data.lock().await, &mut started).unwrap();
        publish(&mut *feed.data.lock().await, &mut started).unwrap();
        assert_eq!(started["rev"], 2);
        let mut done = view("large", &["unchanged"]);
        done["history"] = json!([{"id":"split"}]);
        publish(&mut *feed.data.lock().await, &mut done).unwrap();
        let replay = live_delta::delivery(&feed, epoch, Some(1), "large", true).await;
        assert_eq!(replay.delivered_revision(), Some(3));
        let mut data = feed.data.lock().await;
        let frames = data.history.recover(1, 3).unwrap();
        let frame = |i: usize| -> Value {
            serde_json::from_str(frames[i].frame(i as u64 + 1).as_str()).unwrap()
        };
        assert_eq!(frame(0)["protocol"], "state_delta_v2");
        assert_eq!(
            frame(0)["patch"]["queue"]["upsert"],
            json!({"parent":{"stock_id":"parent","started_at":"now"}})
        );
        assert_eq!(frame(1)["patch"]["queue"]["remove"], json!(["parent"]));
        assert_eq!(
            frame(1)["patch"]["history"]["upsert"]["split"]["id"],
            "split"
        );
    }

    #[tokio::test]
    async fn split_live_small_accepts_children_but_never_replays_another_scope() {
        let hub = super::super::StateLiveHub::default();
        let feed = hub.split_feed("worker");
        assert!(!Arc::ptr_eq(&feed, &hub.split_feed("other")));
        let mut first = view("small", &[]);
        publish(&mut *feed.data.lock().await, &mut first).unwrap();
        let epoch = first["epoch"].as_str().unwrap();
        let mut children = view("small", &["left", "right"]);
        publish(&mut *feed.data.lock().await, &mut children).unwrap();
        assert_eq!(
            live_delta::delivery(&feed, epoch, Some(1), "small", true)
                .await
                .delivered_revision(),
            Some(2)
        );
        for (e, r, s) in [
            (epoch, 1, "large"),
            ("other", 1, "small"),
            (epoch, 0, "small"),
        ] {
            assert_eq!(
                live_delta::delivery(&feed, e, Some(r), s, true)
                    .await
                    .delivered_revision(),
                None
            );
        }
        publish(&mut *feed.data.lock().await, &mut view("large", &["other"])).unwrap();
        assert_eq!(
            live_delta::delivery(&feed, epoch, Some(1), "small", true)
                .await
                .delivered_revision(),
            None
        );
    }
}
