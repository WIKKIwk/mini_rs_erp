//! Cache complete per-order query results, never access checks, queue actions
//! or route decisions. Each source has an independent cursor and baseline.
#[cfg(test)]
use super::load_queue_control_batches;
use super::order_query_helpers::{load_batch_histories, read_queue_batches};
use super::{OrderProgressBatch, PgPool, ProductionMapError};
use super::{
    OrderRunSession, ProductionOrderLogEntry, load_order_run_sessions_for_orders,
    load_queue_snapshot_logs_for_orders,
};
use sqlx::{Connection, TransactionManager, postgres::PgTransactionManager};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

type Shared<T> = BTreeMap<String, Arc<Vec<T>>>;
pub(super) type Histories = Shared<OrderProgressBatch>;

pub(super) struct HistoryCache<T, const CONTROLS: bool = false>(Mutex<Option<Arc<Baseline<T>>>>);

impl<T, const CONTROLS: bool> Default for HistoryCache<T, CONTROLS> {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

struct Baseline<T> {
    cursor: String,
    // Missing rows are also a result. Never confuse a new scope with an empty order.
    orders: BTreeMap<String, usize>,
    histories: Shared<T>,
}

#[cfg(test)]
pub(super) async fn uncached(
    pool: &PgPool,
    details: &[String],
    peers: &[String],
) -> Result<Histories, ProductionMapError> {
    Ok(load_queue_control_batches(pool, details, peers)
        .await?
        .into_iter()
        .map(|(id, rows)| (id, Arc::new(rows)))
        .collect())
}

// Only committed changes visible now but invisible to the last read matter.
// This includes a lower transaction ID that committed after a higher one.
macro_rules! changes {
    ($source:literal, $filter:literal) => {
        concat!(
            "
WITH bounds AS (
  SELECT $1::text::pg_snapshot AS prev, pg_current_snapshot() AS cur
)
SELECT cur::text, CASE WHEN
    pg_snapshot_xmin(prev) >= public.mini_queue_snapshot_floor(pg_snapshot_xmax(cur))
    AND pg_snapshot_xmax(prev) <= pg_snapshot_xmax(cur)
  THEN ARRAY(
    SELECT order_id FROM ",
            $source,
            "
    WHERE writer >= pg_snapshot_xmin(prev) AND NOT pg_visible_in_snapshot(writer, prev)
      ",
            $filter,
            "
    LIMIT 2049
  ) END FROM bounds"
        )
    };
}

#[async_trait::async_trait]
pub(super) trait HistoryRow<const CONTROLS: bool = false>: Sized + Send + Sync {
    const JOURNAL: &'static str;
    const CHANGES: &'static str;

    // Existing session, log and full batch readers retain the row budget.
    const BUDGET: usize = 8192;
    fn weight(rows: &[Self]) -> usize {
        rows.len()
    }

    async fn load(
        conn: &mut sqlx::PgConnection,
        ids: &[String],
        peers: &[String],
    ) -> Result<BTreeMap<String, Vec<Self>>, ProductionMapError>;
}

// Full histories take precedence, including those already in the cache.
// Preserve the SQL reader's exact peer IDs and borrow the usual disjoint list.
fn peer_only_ids<'a>(orders: &BTreeMap<String, usize>, peers: &'a [String]) -> Cow<'a, [String]> {
    if peers.iter().any(|id| orders.contains_key(id)) {
        Cow::Owned(
            peers
                .iter()
                .filter(|id| !orders.contains_key(*id))
                .cloned()
                .collect(),
        )
    } else {
        Cow::Borrowed(peers)
    }
}

fn bounded_controls<T>(
    orders: &mut BTreeMap<String, usize>,
    histories: &Shared<T>,
    mut remaining: usize,
) -> Shared<T> {
    let mut retained = Shared::new();
    orders.retain(|id, weight| {
        let cost = *weight + 256 + 2 * id.len();
        let Some(rest) = remaining.checked_sub(cost) else {
            return false;
        };
        remaining = rest;
        if let Some(rows) = histories.get(id) {
            retained.insert(id.clone(), rows.clone());
        }
        true
    });
    retained
}

#[cfg(test)]
#[test]
fn control_budget_distinguishes_empty_orders_from_evicted_histories() {
    let mut orders = BTreeMap::from([
        ("a".to_owned(), 4096),
        ("b".to_owned(), 30),
        ("empty".to_owned(), 0),
    ]);
    let rows = Shared::from([
        ("a".to_owned(), Arc::new(vec![1])),
        ("b".to_owned(), Arc::new(vec![2])),
    ]);
    let cached = bounded_controls(&mut orders, &rows, 1024);
    assert!(!orders.contains_key("a"));
    assert!(!cached.contains_key("a"));
    assert_eq!(rows["a"].as_slice(), &[1]);
    assert!(Arc::ptr_eq(&cached["b"], &rows["b"]));
    assert!(orders.contains_key("empty"));
    assert!(!cached.contains_key("empty"));
}

// Estimated retained bytes, not a process RSS limit. Include heap storage
// for arbitrary pinned route JSON rather than pricing every batch equally.
fn json_heap(value: &serde_json::Value) -> usize {
    use serde_json::Value;
    match value {
        Value::String(s) => s.capacity(),
        Value::Array(items) => {
            items.capacity() * size_of::<Value>() + items.iter().map(json_heap).sum::<usize>()
        }
        Value::Object(fields) => {
            // Account for spare B-tree slots, including small objects.
            let slots = (fields.len() * 2).max(11);
            slots * size_of::<(String, Value)>()
                + fields
                    .iter()
                    .map(|(k, v)| k.capacity() + json_heap(v))
                    .sum::<usize>()
        }
        _ => 0,
    }
}

fn control_bytes(batch: &OrderProgressBatch) -> usize {
    let status = &batch.status_detail;
    let strings = [
        &batch.batch_id,
        &batch.order_id,
        &batch.session_id,
        &batch.apparatus,
        &batch.next_apparatus,
        &batch.current_apparatus,
        &batch.used_by_apparatus,
        &batch.used_by_session_id,
        &batch.processed_by_apparatus,
        &batch.processed_by_session_id,
        &status.work_status,
        &status.wip_status,
        &status.flow_status,
        &status.stock_status,
    ];
    size_of::<OrderProgressBatch>()
        + strings.into_iter().map(String::capacity).sum::<usize>()
        + json_heap(&batch.payload_json)
}

#[async_trait::async_trait]
impl<const CONTROLS: bool> HistoryRow<CONTROLS> for OrderProgressBatch {
    const JOURNAL: &'static str = "public.mini_progress_batch_changes";
    const CHANGES: &'static str = changes!("public.mini_progress_batch_changes", "");

    const BUDGET: usize = if CONTROLS { 160 * 1024 * 1024 } else { 8192 };
    fn weight(rows: &[Self]) -> usize {
        if CONTROLS {
            rows.iter().map(control_bytes).sum()
        } else {
            rows.len()
        }
    }

    async fn load(
        conn: &mut sqlx::PgConnection,
        ids: &[String],
        peers: &[String],
    ) -> Result<BTreeMap<String, Vec<Self>>, ProductionMapError> {
        read_queue_batches(conn, ids, peers, CONTROLS).await
    }
}

#[async_trait::async_trait]
impl HistoryRow for ProductionOrderLogEntry {
    const JOURNAL: &'static str = "public.mini_queue_history_changes";
    const CHANGES: &'static str = changes!(
        "public.mini_queue_history_changes",
        "AND source = 'mini_queue_action_events'"
    );

    async fn load(
        conn: &mut sqlx::PgConnection,
        ids: &[String],
        _peers: &[String],
    ) -> Result<BTreeMap<String, Vec<Self>>, ProductionMapError> {
        load_queue_snapshot_logs_for_orders(conn, ids).await
    }
}

#[async_trait::async_trait]
impl HistoryRow for OrderRunSession {
    const JOURNAL: &'static str = "public.mini_queue_history_changes";
    const CHANGES: &'static str = changes!(
        "public.mini_queue_history_changes",
        "AND source = 'mini_order_run_sessions'"
    );

    async fn load(
        conn: &mut sqlx::PgConnection,
        ids: &[String],
        _peers: &[String],
    ) -> Result<BTreeMap<String, Vec<Self>>, ProductionMapError> {
        load_order_run_sessions_for_orders(conn, ids).await
    }
}

impl<const CONTROLS: bool> HistoryCache<OrderProgressBatch, CONTROLS> {
    pub(super) async fn read(
        &self,
        pool: &PgPool,
        details: &[String],
        peers: &[String],
    ) -> Result<Histories, ProductionMapError> {
        // Only the controls path retains an explicit subset of the response.
        // Other readers still bypass the cache for representative peer rows.
        if (peers.is_empty() || CONTROLS)
            && details.len() >= 2
            && let Some(rows) = self.read_shared(pool, details, peers).await?
        {
            return Ok(rows);
        }
        Ok(load_batch_histories(pool, details, peers, CONTROLS)
            .await?
            .into_iter()
            .map(|(id, rows)| (id, Arc::new(rows)))
            .collect())
    }
}

impl<T: HistoryRow + Clone> HistoryCache<T> {
    // Preserve the existing owned service API without sharing mutable values.
    pub(super) async fn read_owned(
        &self,
        pool: &PgPool,
        ids: &[String],
    ) -> Result<Option<BTreeMap<String, Vec<T>>>, ProductionMapError> {
        if ids.len() < 2 || ids.len() > 4096 {
            return Ok(None);
        }
        Ok(self.read_shared(pool, ids, &[]).await?.map(|rows| {
            rows.into_iter()
                .map(|(id, rows)| (id, Arc::unwrap_or_clone(rows)))
                .collect()
        }))
    }
}

impl<T: HistoryRow<CONTROLS>, const CONTROLS: bool> HistoryCache<T, CONTROLS> {
    async fn read_shared(
        &self,
        pool: &PgPool,
        details: &[String],
        peers: &[String],
    ) -> Result<Option<Shared<T>>, ProductionMapError> {
        let mut orders = details
            .iter()
            .map(|id| id.trim())
            .filter(|id| !id.is_empty())
            .map(|id| (id.to_owned(), 0))
            .collect::<BTreeMap<_, usize>>();
        let mut conn = pool
            .acquire()
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
        if PgTransactionManager::get_transaction_depth(&conn) != 0 {
            // A page reader can own an older snapshot or have uncommitted changes.
            drop(conn);
            return Ok(None);
        }
        let previous = self
            .0
            .lock()
            .map_err(|_| ProductionMapError::StoreFailed)?
            .clone();
        // The journal and the payloads must see exactly the same committed rows.
        let mut tx = conn
            .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
        let (cursor, changes) = if let Some(saved) = &previous {
            sqlx::query_as::<_, (String, Option<Vec<Option<String>>>)>(T::CHANGES)
                .bind(&saved.cursor)
                .fetch_one(&mut *tx)
                .await
                .map_err(|_| ProductionMapError::StoreFailed)?
        } else {
            let token = sqlx::query_scalar::<_, Option<String>>(
                "SELECT CASE WHEN to_regclass($1::text) IS NOT NULL
                 THEN pg_current_snapshot()::text END",
            )
            .bind(T::JOURNAL)
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
            let Some(token) = token else {
                tx.rollback()
                    .await
                    .map_err(|_| ProductionMapError::StoreFailed)?;
                drop(conn);
                return Ok(None);
            };
            (token, None)
        };
        // An expired cursor, a truncate marker or an oversized journal gap
        // requires a fresh read. Do not publish a partially decoded snapshot.
        let mut histories = Shared::new();
        let mut reload = Vec::new();
        if let (Some(saved), Some(changes)) = (&previous, changes)
            && changes.len() <= 2048
            && changes.iter().all(Option::is_some)
        {
            let dirty = changes.into_iter().flatten().collect::<BTreeSet<_>>();
            for (id, weight) in &mut orders {
                if !dirty.contains(id)
                    && let Some(cost) = saved.orders.get(id)
                {
                    *weight = *cost;
                    if let Some(rows) = saved.histories.get(id) {
                        histories.insert(id.clone(), rows.clone());
                    }
                } else {
                    reload.push(id.clone());
                }
            }
        } else {
            reload.extend(orders.keys().cloned());
        }
        // Reload representatives even on a complete detail cache hit.
        let peer_only = peer_only_ids(&orders, peers);
        let loaded = if reload.is_empty() && peer_only.is_empty() {
            BTreeMap::new()
        } else {
            T::load(&mut tx, &reload, &peer_only).await?
        };
        tx.rollback()
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
        drop(conn);
        // Account for a changed history once, outside the transaction. A
        // journal hit reuses the same Arc and its previously computed weight.
        for (id, mut history) in loaded {
            if CONTROLS {
                history.shrink_to_fit();
                if let Some(weight) = orders.get_mut(&id) {
                    *weight = T::weight(&history);
                }
            }
            histories.insert(id, Arc::new(history));
        }
        // Retain whole orders only. A skipped order MUST be absent from both
        // maps so the next revision reloads it rather than assuming zero rows.
        // The response always includes every order, even over budget.
        let retained = if CONTROLS {
            // Only IDs from the detail set are in orders. Never publish a
            // partial peer history as a reusable full history.
            bounded_controls(&mut orders, &histories, T::BUDGET)
        } else {
            if histories.values().map(|rows| rows.len()).sum::<usize>() > T::BUDGET {
                return Ok(Some(histories));
            }
            histories.clone()
        };
        // No lock across I/O. If another read won the race, return our own
        // consistent result without replacing its newer baseline.
        let mut slot = self.0.lock().map_err(|_| ProductionMapError::StoreFailed)?;
        if match (slot.as_ref(), previous.as_ref()) {
            (None, None) => true,
            (Some(current), Some(old)) => Arc::ptr_eq(current, old),
            _ => false,
        } {
            *slot = Some(Arc::new(Baseline {
                cursor,
                orders,
                histories: retained,
            }));
        }
        Ok(Some(histories))
    }
}

#[test]
fn control_snapshot_keeps_peer_representatives_out_of_the_next_detail_read() {
    let mut details = BTreeMap::from([("detail".to_owned(), 1), ("empty".to_owned(), 0)]);
    let peers = ["peer".to_owned(), " peer ".to_owned()];
    assert!(matches!(peer_only_ids(&details, &peers), Cow::Borrowed(_)));
    let mixed = [
        "detail".to_owned(),
        "empty".to_owned(),
        "peer".into(),
        " peer ".into(),
    ];
    assert_eq!(peer_only_ids(&details, &mixed).as_ref(), &peers);
    let response = BTreeMap::from([
        ("detail".to_owned(), Arc::new(vec![1, 2])),
        ("peer".to_owned(), Arc::new(vec![3])),
    ]);
    let kept = bounded_controls(&mut details, &response, 4096);
    assert_eq!(kept.len(), 1);
    assert!(Arc::ptr_eq(&kept["detail"], &response["detail"]));
    assert!(details.contains_key("empty"));
    assert!(!details.contains_key("peer"));
    assert!(response.contains_key("peer"));
}
