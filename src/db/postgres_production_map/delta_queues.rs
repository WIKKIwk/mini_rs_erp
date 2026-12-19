//! Shared PostgreSQL inputs only. Authorization and derived controls stay in
//! the service. A missing notification cannot make a later read use stale data.
use super::{ApparatusId, PgPool, ProductionMapError};
use crate::core::production_map::{SnapshotQueues, queue_state};
use deltasync::postgres::PgSource;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct QueueCache {
    stamps: BTreeMap<String, String>,
    queues: SnapshotQueues,
}

fn source(stamps: &BTreeMap<String, String>) -> Result<PgSource, ProductionMapError> {
    PgSource::keyed(
        "mini_production_live",
        include_str!("delta_queues.sql"),
        "id",
        None,
    )
    .and_then(|s| s.bind(sqlx::types::Json(stamps)))
    .map_err(|_| ProductionMapError::StoreFailed)
}

impl QueueCache {
    pub(super) async fn read(
        &mut self,
        pool: &PgPool,
    ) -> Result<SnapshotQueues, ProductionMapError> {
        let rows = source(&self.stamps)?
            .load(pool)
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
        self.apply(rows)?;
        Ok(self.queues.clone())
    }

    fn apply(&mut self, rows: Vec<Value>) -> Result<(), ProductionMapError> {
        // Validate the entire result before advancing any stamp.
        let mut changes = Vec::with_capacity(rows.len());
        for mut row in rows {
            let id = row["id"]
                .as_str()
                .ok_or(ProductionMapError::StoreFailed)?
                .to_owned();
            let stamp = row["stamp"].as_str().map(str::to_owned);
            let data = row["payload"].take();
            if stamp.is_none() != data.is_null() {
                return Err(ProductionMapError::StoreFailed);
            }
            let change = if let Some(key) = id.strip_prefix("q:") {
                // Preserve the legacy decoder's tolerance of malformed saved lists.
                let sequence = serde_json::from_value::<(i64, Vec<String>)>(data)
                    .ok()
                    .filter(|_| queue_state::is_canonical_apparatus_id(key));
                Change::Sequence(key.to_owned(), sequence)
            } else if let Some(key) = id.strip_prefix("s:") {
                let states = if data.is_null() || !ApparatusId::is_valid(key) {
                    None
                } else {
                    Some(
                        serde_json::from_value(data)
                            .map_err(|_| ProductionMapError::StoreFailed)?,
                    )
                };
                Change::States(key.to_owned(), states)
            } else {
                return Err(ProductionMapError::StoreFailed);
            };
            changes.push((id, stamp, change));
        }
        let ((sequences, revisions), states) = &mut self.queues;
        for (id, stamp, change) in changes {
            if let Some(stamp) = stamp {
                self.stamps.insert(id, stamp);
            } else {
                self.stamps.remove(&id);
            }
            match change {
                Change::Sequence(key, Some((revision, ids))) => {
                    sequences.insert(key.clone(), ids);
                    revisions.insert(key, revision);
                }
                Change::Sequence(key, None) => {
                    sequences.remove(&key);
                    revisions.remove(&key);
                }
                Change::States(key, Some(rows)) => {
                    states.insert(key, rows);
                }
                Change::States(key, None) => {
                    states.remove(&key);
                }
            }
        }
        Ok(())
    }
}

enum Change {
    Sequence(String, Option<(i64, Vec<String>)>),
    States(String, Option<BTreeMap<String, String>>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn isolated_refresh_tombstones_and_invalid_batches() {
        let mut cache = QueueCache::default();
        source(&cache.stamps).unwrap();
        let a = "apparatus:default:press";
        let b = "apparatus:default:other";
        let sequence = format!("q:{a}");
        let status = format!("s:{a}");
        cache
            .apply(vec![
                json!({"id":sequence,"stamp":"1","payload":[5,["a","b"]]}),
                json!({"id":status,"stamp":"2","payload":{"a":"pending"}}),
                json!({"id":format!("s:{b}"),"stamp":"3","payload":{"b":"paused"}}),
            ])
            .unwrap();
        source(&cache.stamps).unwrap();
        let update = json!({"id":status,"stamp":"4","payload":{"a":"in_progress"}});
        assert!(
            cache
                .apply(vec![update.clone(), json!({"id":"invalid"})])
                .is_err()
        );
        assert_eq!(cache.stamps[&status], "2");
        assert_eq!(cache.queues.1[a]["a"], "pending");
        cache.apply(vec![update]).unwrap();
        assert_eq!(cache.queues.1[b]["b"], "paused");
        assert_eq!(cache.queues.1[a]["a"], "in_progress");
        let ((ids, revisions), _) = &cache.queues;
        assert_eq!(ids[a], ["a", "b"]);
        assert_eq!(revisions[a], 5);
        cache
            .apply(vec![json!({"id":sequence,"stamp":null,"payload":null})])
            .unwrap();
        let ((ids, revisions), _) = &cache.queues;
        assert!(ids.is_empty() && revisions.is_empty() && !cache.stamps.contains_key(&sequence));
    }
}
