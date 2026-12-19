//! A store-local cache of decoded map payloads, never of query membership.
//! Every read obtains the database's current order, including ties and removals.
use super::{PgPool, ProductionMapDefinition, ProductionMapError};
use sqlx::postgres::{PgArguments, PgRow, PgTransactionManager};
use sqlx::{Connection, Postgres, Row, TransactionManager, query::Query, types::Json};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

const MAX_MAPS: usize = 4096;

type IndexQuery<'a> = Query<'a, Postgres, PgArguments>;

struct Entry {
    version: i64,
    map: Option<ProductionMapDefinition>,
}

#[derive(Default)]
struct Entries {
    maps: HashMap<String, Arc<Entry>>,
    fifo: VecDeque<String>,
}

impl Entries {
    fn publish(&mut self, updates: HashMap<String, Arc<Entry>>) {
        for (id, entry) in updates {
            if !self.maps.contains_key(&id) {
                if self.maps.len() == MAX_MAPS {
                    let oldest = self.fifo.pop_front().unwrap();
                    self.maps.remove(&oldest);
                }
                self.fifo.push_back(id.clone());
            }
            self.maps.insert(id, entry);
        }
    }
}

#[derive(Default)]
pub(super) struct MapCache {
    entries: Mutex<Entries>,
    #[cfg(test)]
    pub(super) payloads: std::sync::atomic::AtomicUsize,
}

impl MapCache {
    pub(super) async fn maps(
        &self,
        pool: &PgPool,
        index: IndexQuery<'_>,
    ) -> Result<Vec<ProductionMapDefinition>, ProductionMapError> {
        Ok(self
            .read(pool, index, false)
            .await?
            .into_iter()
            .filter_map(|(_, map)| map)
            .collect())
    }

    pub(super) async fn read(
        &self,
        pool: &PgPool,
        index: IndexQuery<'_>,
        direct: bool,
    ) -> Result<Vec<(PgRow, Option<ProductionMapDefinition>)>, ProductionMapError> {
        self.try_read(pool, index, direct).await.map_err(|error| {
            tracing::warn!(%error, "production map snapshot read failed");
            ProductionMapError::StoreFailed
        })
    }

    async fn try_read(
        &self,
        pool: &PgPool,
        index: IndexQuery<'_>,
        direct: bool,
    ) -> Result<Vec<(PgRow, Option<ProductionMapDefinition>)>, sqlx::Error> {
        let mut conn = pool.acquire().await?;
        // Page readers already pin a read-only repeatable-read session.
        // Never publish entries from an outer transaction that can write.
        let pinned = PgTransactionManager::get_transaction_depth(&conn) != 0;
        let mut tx = if pinned {
            conn.begin().await?
        } else {
            conn.begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")
                .await?
        };
        let publish = !pinned
            || sqlx::query_scalar::<_, bool>(
                "SELECT current_setting('transaction_read_only')::boolean",
            )
            .fetch_one(&mut *tx)
            .await?;
        let rows = index.fetch_all(&mut *tx).await?;
        let keys = rows
            .iter()
            .map(|row| {
                Ok((
                    row.try_get::<&str, _>("id")?,
                    row.try_get::<i64, _>("map_payload_version")?,
                ))
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()?;
        let hits = {
            let entries = self.entries.lock().unwrap();
            keys.iter()
                .map(|(id, version)| {
                    entries
                        .maps
                        .get(*id)
                        .filter(|e| e.version == *version)
                        .cloned()
                })
                .collect::<Vec<_>>()
        };
        let missing = keys
            .iter()
            .zip(&hits)
            .filter_map(|((id, _), hit)| hit.is_none().then_some(*id))
            .collect::<Vec<_>>();
        let mut updates = HashMap::new();
        if !missing.is_empty() {
            // Both queries observe the same MVCC snapshot. A concurrent edit
            // cannot pair new JSON with an older version or membership list.
            let payloads = sqlx::query(
                "SELECT id, map_payload_version, map_json FROM mini_production_maps
                 WHERE id = ANY($1::text[])",
            )
            .bind(&missing)
            .fetch_all(&mut *tx)
            .await?;
            #[cfg(test)]
            self.payloads
                .fetch_add(payloads.len(), std::sync::atomic::Ordering::Relaxed);
            for row in payloads {
                let id: String = row.try_get("id")?;
                let version = row.try_get("map_payload_version")?;
                // Preserve the order-page decoder and the list decoder. A
                // malformed payload still participates in the peer index.
                let map = if direct {
                    row.try_get::<Json<ProductionMapDefinition>, _>("map_json")
                        .map(|v| v.0)
                } else {
                    serde_json::from_value(row.try_get("map_json")?)
                        .map_err(|e| sqlx::Error::Decode(Box::new(e)))
                }
                .map_err(|error| {
                    tracing::warn!(
                        ?error,
                        "skipping stored production map with invalid payload"
                    );
                })
                .ok();
                updates.insert(id, Arc::new(Entry { version, map }));
            }
        }
        tx.commit().await?;
        drop(conn);
        let ordered = keys
            .into_iter()
            .zip(hits)
            .map(|((id, version), hit)| {
                hit.or_else(|| updates.get(id).cloned())
                    .filter(|entry| entry.version == version)
                    .ok_or_else(|| sqlx::Error::Protocol("inconsistent map snapshot".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if publish && !updates.is_empty() {
            self.entries.lock().unwrap().publish(updates);
        }
        Ok(rows
            .into_iter()
            .zip(ordered)
            .map(|(row, entry)| (row, entry.map.clone()))
            .collect())
    }
}
