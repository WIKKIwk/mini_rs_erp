//! Preparation jobs and split rolls share worker delivery and replay.
//! Each projection supplies its own authorized rows and change topics.
use super::worker_snapshot::WorkerQueueWindow;
use super::{
    live_delta::{self, map_patch, sequence_map_patch},
    live_hub::{FeedView, StateFeed, StateFeedData},
};
use crate::http::handlers::{preparation, raw_material_split};
use crate::{
    app::AppState,
    core::{
        auth::models::{Principal, PrincipalRole},
        raw_material_split::SplitError,
    },
    http::{router::LiveSession, ws::WebSocketUpgrade},
};
use axum::Json;
use axum::{
    Extension,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::Arc, time::Duration};
use tokio::time::timeout;

type ApiError = (StatusCode, Json<Value>);

pub(super) struct SplitView {
    epoch: String,
    scope: String,
    revision: u64,
    watermark: u64,
    topics: Vec<String>,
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
                .map(str::to_owned)
                .or_else(|| row[key].as_i64().map(|n| n.to_string()))
                .ok_or(SplitError::StoreFailed)?;
            if rows.insert(id.to_owned(), row.clone()).is_some() {
                return Err(SplitError::StoreFailed);
            }
            ids.push(id.to_owned());
        }
        sequences.insert(field.to_owned(), ids);
        Ok(rows)
    };
    let rolls = index(
        "queue",
        if snapshot["apparatus"] == "preparation" {
            "id"
        } else {
            "stock_id"
        },
    )?;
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
            watermark: 0,
            topics: Vec::new(),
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

#[derive(Deserialize, Default)]
pub(crate) struct Window {
    pub(crate) queue_limit: Option<usize>,
    #[serde(default)]
    queue_search: String,
    #[serde(default)]
    warehouse: String,
}

#[derive(Deserialize)]
pub(crate) struct LiveQuery {
    pub(crate) apparatus_id: Option<String>,
    pub(crate) epoch: Option<String>,
    scope: Option<String>,
    rev: Option<u64>,
}

fn invalid() -> ApiError {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({"error":"invalid worker window"})),
    )
}

struct Projection {
    worker: String,
    master_machine: Option<String>,
    cutting: bool,
    window: WorkerQueueWindow,
    warehouse: String,
}

impl Projection {
    fn new(worker: &str, query: Window, cutting: bool) -> Result<Self, ApiError> {
        if (cutting && (query.queue_limit.is_none() || !query.warehouse.is_empty()))
            || query.warehouse.len() > 512
        {
            return Err(invalid());
        }
        let window = WorkerQueueWindow::new(query.queue_limit, &query.queue_search, true)
            .map_err(|_| invalid())?;
        Ok(Self {
            worker: worker.to_owned(),
            master_machine: None,
            cutting,
            window,
            warehouse: query.warehouse.to_lowercase(),
        })
    }

    fn master(master: &str, machine: String) -> Result<Self, ApiError> {
        if machine.trim().is_empty() || machine.len() > 200 { return Err(invalid()); }
        let mut projection = Self::new(master, Window::default(), false)?;
        projection.master_machine = Some(machine);
        Ok(projection)
    }

    fn feed(&self, state: &AppState) -> Arc<StateFeed<SplitView>> {
        state.production_state_live.split_feed(
            &self
                .window
                .scope(&json!([self.worker, self.cutting, self.warehouse, self.master_machine]).to_string()),
        )
    }

    async fn read(&self, state: &AppState) -> Result<(Value, Vec<String>), ApiError> {
        let unavailable = || {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"error":"worker_store"})),
            )
        };
        let limit = self.window.limit.map(|n| n as i64);
        let (mut snapshot, topics) = if self.cutting {
            let store = state.preparation.as_ref().ok_or_else(unavailable)?;
            let (team, queue, history) = store
                .worker_window(
                    &self.worker,
                    Some((
                        self.window.search().trim_start_matches('#'),
                        limit.filter(|n| *n > 0),
                    )),
                )
                .await
                .map_err(preparation::error)?;
            let mut value = json!(queue);
            value["queue"] = value.as_object_mut().unwrap().remove("jobs").unwrap();
            value["history"] = json!(history);
            value["apparatus"] = json!("preparation");
            value["scope"] = json!(format!(
                "{:x}",
                Sha256::digest(json!([team, self.worker, value["warehouses"]]).to_string())
            ));
            (value, vec![format!("team:{team}")])
        } else {
            let mut topics = vec!["split".into()];
            let store = state.raw_material_split.as_ref().ok_or_else(unavailable)?;
            let value = if let Some(machine) = &self.master_machine {
                topics.push(crate::db::postgres_raw_material_split::sequence::topic(&self.worker, machine));
                store.master_sequence(&self.worker, machine).await.map_err(raw_material_split::error)?
            } else {
                let mut value = store.read_snapshot(
                    &self.worker,
                    true,
                    if self.window.search_active() {
                        Some(0)
                    } else {
                        limit
                    },
                    &self.warehouse,
                )
                .await
                .map_err(raw_material_split::error)?;
                if let Some(Value::String(topic)) = value.as_object_mut().and_then(|row| row.remove("sequence_topic")) {
                    topics.push(topic);
                }
                value
            };
            for name in value["warehouses"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                topics.push(format!("stock:{:x}", Sha256::digest(name.to_lowercase())));
            }
            (value, topics)
        };
        self.project(&mut snapshot);
        Ok((snapshot, topics))
    }

    fn project(&self, snapshot: &mut Value) {
        if self.window.limit.is_none() {
            return;
        }
        let scope = json!([snapshot["scope"], self.warehouse]);
        snapshot["scope"] = json!(self.window.scope(&scope.to_string()));
        let rows = snapshot["queue"].as_array_mut().unwrap();
        let active = |row: &Value| {
            if self.cutting {
                row["status"] == "in_progress"
                    || (row["status"] == "paused" && row["roll_detached"] != true)
            } else {
                !row["started_at"].is_null()
            }
        };
        // Include the true head in filtered results as a guard for action sheets.
        let head = self
            .cutting
            .then(|| {
                rows.iter().position(active).or_else(|| {
                    rows.iter().position(|row| {
                        row["control_state"] == "active"
                            && !row["plan"]["preparation_formula"].is_null()
                            && matches!(row["status"].as_str(), Some("pending" | "paused"))
                    })
                })
            })
            .flatten();
        let matches = |row: &Value| {
            if !self.window.search_active() {
                return true;
            }
            let source = if row["source"].is_object() {
                &row["source"]
            } else {
                row
            };
            let mut text = String::new();
            let mut add = |field: &Value| {
                if let Some(value) = field.as_str() {
                    text.push_str(value);
                } else if field.is_number() {
                    text.push_str(&field.to_string());
                }
                text.push(' ');
            };
            if self.cutting {
                let plan = &row["plan"];
                for field in ["material_name", "micron", "width_mm"] {
                    add(&plan[field]);
                }
                for order in plan["orders"].as_array().into_iter().flatten() {
                    add(&order["code"]);
                    add(&order["title"]);
                }
            } else {
                for field in [
                    "barcode",
                    "warehouse",
                    "item_code",
                    "item_name",
                    "width_mm",
                    "micron",
                ] {
                    add(&source[field]);
                }
                for lane in source["lanes"].as_array().into_iter().flatten() {
                    add(&lane["code"]);
                }
                for output in row["outputs"].as_array().into_iter().flatten() {
                    add(&output["barcode"]);
                }
            }
            let text = text.to_lowercase();
            self.window
                .search()
                .split(|c: char| c.is_whitespace() || matches!(c, '/' | '#' | '·'))
                .filter(|part| !part.is_empty() && !matches!(*part, "mm" | "µm"))
                .all(|part| text.contains(part))
        };
        let mut ids = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                (self.warehouse.is_empty()
                    || row["warehouse"]
                        .as_str()
                        .is_some_and(|w| w.to_lowercase() == self.warehouse))
                    && matches(row)
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        let visible = self
            .window
            .retain_visible(&mut ids, |id| active(&rows[*id]));
        let mut index = 0;
        rows.retain(|_| {
            let keep = head == Some(index) || visible.contains(&index);
            index += 1;
            keep
        });
        if !self.cutting {
            let history = snapshot["history"].as_array_mut().unwrap();
            history.retain(matches);
            history.truncate(self.window.history_limit());
        }
    }

    async fn refresh(
        &self,
        state: &AppState,
        feed: &StateFeed<SplitView>,
        rest: bool,
    ) -> Result<Value, ApiError> {
        let mut data = feed.data.lock().await;
        if !rest
            && data.view.as_ref().is_some_and(|view| {
                state.warehouse_events.worker_version(&view.topics) <= view.watermark
            })
        {
            return Ok(Value::Null);
        }
        // Capture before the transaction. A concurrent commit must remain dirty.
        let watermark = state.warehouse_events.worker_watermark();
        let (mut snapshot, topics) = self.read(state).await?;
        publish(&mut data, &mut snapshot).map_err(raw_material_split::error)?;
        let view = data.view.as_mut().unwrap();
        view.watermark = watermark;
        view.topics = topics;
        Ok(snapshot)
    }
}

pub(crate) async fn master_snapshot(state: &AppState, master: &str, id: String) -> Result<Value,ApiError> {
    let projection = Projection::master(master, id)?;
    projection.refresh(state, &projection.feed(state), true).await
}

pub(crate) async fn snapshot(
    state: &AppState,
    worker: &str,
    window: Window,
    cutting: bool,
) -> Result<Value, ApiError> {
    let projection = Projection::new(worker, window, cutting)?;
    projection
        .refresh(state, &projection.feed(state), true)
        .await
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
    Query(cursor): Query<LiveQuery>,
    Query(window): Query<Window>,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    let scope = authorized_scope(&state, &session.principal)
        .await
        .ok_or_else(|| raw_material_split::error(SplitError::Forbidden))?;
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
    upgrade(state, worker, ws, cursor, window, false)
}

pub(crate) fn upgrade(
    state: AppState,
    worker: String,
    ws: WebSocketUpgrade,
    query: LiveQuery,
    window: Window,
    cutting: bool,
) -> Result<Response, ApiError> {
    let projection = Projection::new(&worker, window, cutting)?;
    upgrade_projection(state, projection, ws, query)
}

pub(crate) fn master_upgrade(
    state: AppState, master: String, machine: String, ws: WebSocketUpgrade, query: LiveQuery,
) -> Result<Response, ApiError> {
    upgrade_projection(state, Projection::master(&master, machine)?, ws, query)
}

fn upgrade_projection(
    state: AppState, projection: Projection, ws: WebSocketUpgrade, query: LiveQuery,
) -> Result<Response, ApiError> {
    let (Some(epoch), Some(scope), Some(rev)) = (query.epoch, query.scope, query.rev) else {
        return Err(invalid());
    };
    Ok(ws
        .on_upgrade(move |mut socket| async move {
            let mut events = state.warehouse_events.subscribe_workers();
            let feed = projection.feed(&state);
            let feed_ref = &feed;
            let state = &state;
            let projection = &projection;
            live_delta::drive_worker_feed(
                &mut socket,
                &mut events,
                &feed,
                epoch,
                Some(rev),
                scope,
                |_, _| async move {
                    match timeout(
                        Duration::from_secs(15),
                        projection.refresh(state, feed_ref, false),
                    )
                    .await
                    {
                        Ok(Ok(_)) => Ok(()),
                        Ok(Err((status, _))) => {
                            Err(json!({"type":"error","status":status.as_u16()}))
                        }
                        Err(_) => Err(json!({"type":"error","status":504})),
                    }
                },
            )
            .await;
        })
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cutting_window_reuses_replay_and_scopes() {
        let projection = Projection::new(
            "worker",
            Window {
                queue_limit: Some(5),
                ..Default::default()
            },
            true,
        )
        .unwrap();
        let mut snapshot = json!({"scope":"team","apparatus":"preparation","history":[],
            "queue":(1..=8).map(|id|json!({"id":id,"status":if id==8 {"in_progress"} else {"pending"}})).collect::<Vec<_>>()});
        projection.project(&mut snapshot);
        assert_eq!(snapshot["queue"].as_array().unwrap().len(), 5);
        assert_eq!(snapshot["queue"][4]["id"], 8);
        let feed = super::super::StateLiveHub::default().split_feed("worker");
        publish(&mut *feed.data.lock().await, &mut snapshot).unwrap();
        let epoch = snapshot["epoch"].clone();
        let scope = snapshot["scope"].clone();
        snapshot["queue"][0]["revision"] = json!(2);
        publish(&mut *feed.data.lock().await, &mut snapshot).unwrap();
        assert_eq!(
            live_delta::delivery(
                &feed,
                epoch.as_str().unwrap(),
                Some(1),
                scope.as_str().unwrap(),
                true
            )
            .await
            .delivered_revision(),
            Some(2)
        );
        assert!(
            Projection::new(
                "worker",
                Window {
                    queue_limit: Some(3),
                    ..Default::default()
                },
                true
            )
            .is_err()
        );
    }

    #[tokio::test]
    async fn queue_policy_change_reaches_a_filtered_worker_without_moving_the_head() {
        let projection = Projection::new("worker", Window {
            queue_limit: Some(5), queue_search: "second".into(), warehouse: "B".into(),
        }, false).unwrap();
        let feed = super::super::StateLiveHub::default().split_feed("worker");
        let mut data = feed.data.lock().await;
        let mut snapshot = json!({"scope":"team","queue":[
            {"stock_id":"1","barcode":"first","warehouse":"A"},
            {"stock_id":"2","barcode":"second","warehouse":"B","queue_blocked":true}
        ],"history":[]});
        projection.project(&mut snapshot);
        assert_eq!(snapshot["queue"][0]["queue_blocked"], true);
        publish(&mut data,&mut snapshot).unwrap();
        snapshot["queue"][0]["queue_blocked"] = json!(false);
        publish(&mut data,&mut snapshot).unwrap();
        let frames = data.history.recover(1,2).unwrap();
        let frame: Value = serde_json::from_str(frames[0].frame(2).as_str()).unwrap();
        assert_eq!(frame["patch"]["queue"]["upsert"]["2"]["queue_blocked"], false);
        assert!(frame["patch"]["sequences"].is_null());
    }

    #[test]
    fn split_window_matches_warehouse_and_dimensions_before_limit() {
        let projection = Projection::new(
            "worker",
            Window {
                queue_limit: Some(5),
                queue_search: "1000/20".into(),
                warehouse: "A".into(),
            },
            false,
        )
        .unwrap();
        let mut snapshot = json!({"scope":"s","history":[],"queue":[
            {"warehouse":"B","width_mm":"1000","micron":"20"},
            {"warehouse":"A","width_mm":"1000","micron":"30"},
            {"warehouse":"A","width_mm":"1000","micron":"20"}
        ]});
        projection.project(&mut snapshot);
        assert_eq!(
            snapshot["queue"],
            json!([{"warehouse":"A","width_mm":"1000","micron":"20"}])
        );
    }

    #[test]
    fn unrelated_inventory_and_team_changes_do_not_rebuild_workers() {
        let hub = crate::core::warehouse_events::WarehouseEventHub::new();
        let topics = ["split".into(), "stock:mine".into()];
        hub.invalidate_inventory();
        hub.invalidate_workers("stock:other");
        hub.invalidate_preparation_cutting(Some(12));
        assert_eq!(hub.worker_version(&topics), 0);
        assert_eq!(hub.worker_version(&["team:11".into()]), 0);
        assert!(hub.worker_version(&["team:12".into()]) > 0);
        hub.invalidate_workers("stock:mine");
        assert_eq!(hub.worker_version(&topics), hub.worker_watermark());
        hub.invalidate_preparation_cutting(None);
        assert_eq!(
            hub.worker_version(&["team:11".into()]),
            hub.worker_watermark()
        );
    }

    fn view(scope: &str, rolls: &[&str]) -> Value {
        json!({"scope":scope,"history":[],"queue":rolls.iter().map(|id| json!({"stock_id":id})).collect::<Vec<_>>()})
    }

    #[tokio::test]
    async fn reorder_only_sends_the_shared_worker_sequence_delta() {
        let feed = super::super::StateLiveHub::default().split_feed("worker");
        let mut data = feed.data.lock().await;
        publish(&mut data, &mut view("small-2", &["a","b"])).unwrap();
        publish(&mut data, &mut view("small-2", &["b","a"])).unwrap();
        let frames = data.history.recover(1,2).unwrap();
        let frame: Value = serde_json::from_str(frames[0].frame(2).as_str()).unwrap();
        assert!(frame["patch"]["queue"].is_null());
        assert!(frame["patch"]["sequences"].is_object());
    }

    #[tokio::test]
    async fn metalayzer_uses_worker_delta_for_mark_and_replay() {
        let feed = super::super::StateLiveHub::default().split_feed("metal-worker");
        let mut first = view("metal", &["stock"]);
        first["apparatus"] = json!("metalayzer");
        let mut data = feed.data.lock().await;
        publish(&mut data, &mut first).unwrap();
        let mut done = view("metal", &[]);
        done["apparatus"] = json!("metalayzer");
        done["history"] = json!([{"id":"stock","stock_id":"stock","is_metalayzer":true}]);
        publish(&mut data, &mut done).unwrap();
        publish(&mut data, &mut done).unwrap();
        assert_eq!(done["rev"], 2);
        let frames = data.history.recover(1, 2).unwrap();
        let frame: Value = serde_json::from_str(frames[0].frame(2).as_str()).unwrap();
        assert_eq!(frame["protocol"], "state_delta_v2");
        assert_eq!(frame["patch"]["queue"]["remove"], json!(["stock"]));
        assert_eq!(frame["patch"]["history"]["upsert"]["stock"]["is_metalayzer"], true);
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
