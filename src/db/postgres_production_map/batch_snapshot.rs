//! Cache complete per-order query results, never access checks, queue actions
//! or route decisions. Each source has an independent cursor and baseline.
use super::order_query_helpers::read_queue_batches;
use super::{OrderProgressBatch, PgPool, ProductionMapError, load_queue_control_batches};
use super::{
    OrderRunSession, ProductionOrderLogEntry, load_order_run_sessions_for_orders,
    load_queue_snapshot_logs_for_orders,
};
use sqlx::{Connection, TransactionManager, postgres::PgTransactionManager};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

type Shared<T> = BTreeMap<String, Arc<Vec<T>>>;
pub(super) type Histories = Shared<OrderProgressBatch>;

pub(super) struct HistoryCache<T>(Mutex<Option<Arc<Baseline<T>>>>);

impl<T> Default for HistoryCache<T> {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

struct Baseline<T> {
    cursor: String,
    // Missing rows are also a result. Never confuse a new scope with an empty order.
    orders: BTreeSet<String>,
    histories: Shared<T>,
}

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
pub(super) trait HistoryRow: Sized + Send + Sync {
    const JOURNAL: &'static str;
    const CHANGES: &'static str;

    async fn load(
        conn: &mut sqlx::PgConnection,
        ids: &[String],
    ) -> Result<BTreeMap<String, Vec<Self>>, ProductionMapError>;
}

#[async_trait::async_trait]
impl HistoryRow for OrderProgressBatch {
    const JOURNAL: &'static str = "public.mini_progress_batch_changes";
    const CHANGES: &'static str = changes!("public.mini_progress_batch_changes", "");

    async fn load(
        conn: &mut sqlx::PgConnection,
        ids: &[String],
    ) -> Result<BTreeMap<String, Vec<Self>>, ProductionMapError> {
        read_queue_batches(conn, ids, &[]).await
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
    ) -> Result<BTreeMap<String, Vec<Self>>, ProductionMapError> {
        load_order_run_sessions_for_orders(conn, ids).await
    }
}

impl HistoryCache<OrderProgressBatch> {
    pub(super) async fn read(
        &self,
        pool: &PgPool,
        details: &[String],
        peers: &[String],
    ) -> Result<Histories, ProductionMapError> {
        // A peer is a route representative, never a complete order history.
        if !peers.is_empty() || details.len() < 2 {
            return uncached(pool, details, peers).await;
        }
        match self.read_shared(pool, details).await? {
            Some(rows) => Ok(rows),
            None => uncached(pool, details, peers).await,
        }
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
        Ok(self.read_shared(pool, ids).await?.map(|rows| {
            rows.into_iter()
                .map(|(id, rows)| (id, Arc::unwrap_or_clone(rows)))
                .collect()
        }))
    }
}

impl<T: HistoryRow> HistoryCache<T> {
    async fn read_shared(
        &self,
        pool: &PgPool,
        details: &[String],
    ) -> Result<Option<Shared<T>>, ProductionMapError> {
        let orders = details
            .iter()
            .map(|id| id.trim())
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .collect::<BTreeSet<_>>();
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
            for id in &orders {
                if dirty.contains(id) || !saved.orders.contains(id) {
                    reload.push(id.clone());
                } else if let Some(rows) = saved.histories.get(id) {
                    histories.insert(id.clone(), rows.clone());
                }
            }
        } else {
            reload.extend(orders.iter().cloned());
        }
        if !reload.is_empty() {
            let rows = T::load(&mut tx, &reload).await?;
            histories.extend(rows.into_iter().map(|(id, rows)| (id, Arc::new(rows))));
        }
        tx.rollback()
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
        // Keep at most one bounded baseline. Oversized reads still return
        // complete results, but never retain their payloads for later requests.
        if histories.values().map(|rows| rows.len()).sum::<usize>() > 8192 {
            return Ok(Some(histories));
        }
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
                histories: histories.clone(),
            }));
        }
        Ok(Some(histories))
    }
}
