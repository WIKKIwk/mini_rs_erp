//! Cache complete, immutable batch histories only. Route resolution, permissions,
//! session state and queue actions are always computed by the existing service.
use super::order_query_helpers::read_queue_batches;
use super::{OrderProgressBatch, PgPool, ProductionMapError, load_queue_control_batches};
use sqlx::{Connection, TransactionManager, postgres::PgTransactionManager};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

pub(super) type Histories = BTreeMap<String, Arc<Vec<OrderProgressBatch>>>;

#[derive(Default)]
pub(super) struct BatchCache(Mutex<Option<Arc<Baseline>>>);

struct Baseline {
    cursor: String,
    // Missing rows are also a result. Never confuse a new scope with an empty order.
    orders: BTreeSet<String>,
    histories: Histories,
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
const CHANGES: &str = "
WITH bounds AS (
  SELECT $1::text::pg_snapshot AS prev, pg_current_snapshot() AS cur
)
SELECT cur::text, CASE WHEN
    pg_snapshot_xmin(prev) >= public.mini_queue_snapshot_floor(pg_snapshot_xmax(cur))
    AND pg_snapshot_xmax(prev) <= pg_snapshot_xmax(cur)
  THEN ARRAY(
    SELECT order_id FROM public.mini_progress_batch_changes
    WHERE writer >= pg_snapshot_xmin(prev) AND NOT pg_visible_in_snapshot(writer, prev)
    LIMIT 2049
  ) END FROM bounds";

impl BatchCache {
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
            return uncached(pool, details, peers).await;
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
            sqlx::query_as::<_, (String, Option<Vec<Option<String>>>)>(CHANGES)
                .bind(&saved.cursor)
                .fetch_one(&mut *tx)
                .await
                .map_err(|_| ProductionMapError::StoreFailed)?
        } else {
            let token = sqlx::query_scalar::<_, Option<String>>(
                "SELECT CASE WHEN to_regclass('public.mini_progress_batch_changes') IS NOT NULL
                 THEN pg_current_snapshot()::text END",
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
            let Some(token) = token else {
                tx.rollback()
                    .await
                    .map_err(|_| ProductionMapError::StoreFailed)?;
                drop(conn);
                return uncached(pool, details, peers).await;
            };
            (token, None)
        };
        // An expired cursor, a truncate marker or an oversized journal gap
        // requires a fresh read. Do not publish a partially decoded snapshot.
        let mut histories = Histories::new();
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
            let rows = read_queue_batches(&mut tx, &reload, &[]).await?;
            histories.extend(rows.into_iter().map(|(id, rows)| (id, Arc::new(rows))));
        }
        tx.rollback()
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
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
        Ok(histories)
    }
}
