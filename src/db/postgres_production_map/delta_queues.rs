//! Shared raw inputs for both role projections. The existing commit-only
//! listener wakes the service. Database visibility decides what to reload.
use super::{ApparatusId, PgPool, ProductionMapError};
use crate::core::production_map::{SnapshotQueues, queue_state};
use deltasync::postgres::PgSource;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct QueueCache {
    cursor: Option<String>,
    queues: SnapshotQueues,
}

fn source(cursor: Option<&str>) -> Result<PgSource, ProductionMapError> {
    const CHANNEL: &str = "mini_production_live";
    match cursor {
        None => PgSource::new(CHANNEL, include_str!("delta_queues.sql")),
        Some(token) => PgSource::new(CHANNEL, include_str!("delta_queue_changes.sql"))
            .and_then(|s| s.bind(token)),
    }
    .map_err(|_| ProductionMapError::StoreFailed)
}

async fn load(pool: &PgPool, cursor: Option<&str>) -> Result<Vec<Value>, ProductionMapError> {
    source(cursor)?
        .load(pool)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)
}

impl QueueCache {
    pub(super) async fn read(
        &mut self,
        pool: &PgPool,
    ) -> Result<SnapshotQueues, ProductionMapError> {
        if let Some(token) = self.cursor.as_deref() {
            let rows = load(pool, Some(token)).await?;
            if self.advance(rows)? {
                return Ok(self.queues.clone());
            }
        }
        self.replace(load(pool, None).await?)?;
        Ok(self.queues.clone())
    }

    fn replace(&mut self, rows: Vec<Value>) -> Result<(), ProductionMapError> {
        let mut fresh = Self::default();
        fresh.apply(rows, true)?;
        *self = fresh;
        Ok(())
    }

    fn advance(&mut self, rows: Vec<Value>) -> Result<bool, ProductionMapError> {
        if rows.len() == 1 && rows[0]["id"] == "reset" {
            return Ok(false);
        }
        self.apply(rows, false)?;
        Ok(true)
    }

    fn apply(&mut self, rows: Vec<Value>, full: bool) -> Result<(), ProductionMapError> {
        // Decode everything before changing a single order or the cursor.
        let mut cursor = None;
        let mut changes = Vec::with_capacity(rows.len());
        for row in rows {
            let mut fields = match row {
                Value::Object(fields) => fields,
                _ => return Err(ProductionMapError::StoreFailed),
            };
            let data = fields
                .remove("payload")
                .ok_or(ProductionMapError::StoreFailed)?;
            let id = fields
                .get("id")
                .and_then(Value::as_str)
                .ok_or(ProductionMapError::StoreFailed)?;
            if id == "cursor" && cursor.is_none() {
                cursor = Some(match data {
                    Value::String(token) if !token.is_empty() => Some(token),
                    Value::Null if full => None,
                    _ => return Err(ProductionMapError::StoreFailed),
                });
            } else if let Some(key) = id.strip_prefix("q:") {
                // Preserve legacy decoding of missing/malformed saved lists.
                let sequence = serde_json::from_value::<(i64, Vec<String>)>(data)
                    .ok()
                    .filter(|_| queue_state::is_canonical_apparatus_id(key));
                changes.push(Change::Sequence(key.to_owned(), sequence));
            } else if let Some(key) = id.strip_prefix("s:").filter(|_| full) {
                if ApparatusId::is_valid(key) {
                    let states = serde_json::from_value(data)
                        .map_err(|_| ProductionMapError::StoreFailed)?;
                    changes.push(Change::States(key.to_owned(), states));
                }
            } else if let Some(key) = id.strip_prefix("d:").filter(|_| !full) {
                let order = fields
                    .get("order_id")
                    .and_then(Value::as_str)
                    .ok_or(ProductionMapError::StoreFailed)?;
                if ApparatusId::is_valid(key) {
                    let state = serde_json::from_value(data)
                        .map_err(|_| ProductionMapError::StoreFailed)?;
                    changes.push(Change::State(key.to_owned(), order.to_owned(), state));
                }
            } else {
                return Err(ProductionMapError::StoreFailed);
            }
        }
        let cursor = cursor.ok_or(ProductionMapError::StoreFailed)?;
        let ((sequences, revisions), states) = &mut self.queues;
        for change in changes {
            match change {
                Change::Sequence(key, Some((revision, ids))) => {
                    sequences.insert(key.clone(), ids);
                    revisions.insert(key, revision);
                }
                Change::Sequence(key, None) => {
                    sequences.remove(&key);
                    revisions.remove(&key);
                }
                Change::States(key, rows) => {
                    states.insert(key, rows);
                }
                Change::State(key, order, Some(state)) => {
                    states.entry(key).or_default().insert(order, state);
                }
                Change::State(key, order, None) => {
                    if let Some(group) = states.get_mut(&key) {
                        group.remove(&order);
                        if group.is_empty() {
                            states.remove(&key);
                        }
                    }
                }
            }
        }
        self.cursor = cursor;
        Ok(())
    }
}

enum Change {
    Sequence(String, Option<(i64, Vec<String>)>),
    States(String, BTreeMap<String, String>),
    State(String, String, Option<String>),
}

#[cfg(test)]
#[path = "delta_queues_tests.rs"]
mod tests;
