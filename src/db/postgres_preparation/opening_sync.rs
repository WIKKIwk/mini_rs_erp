//! Opening WIP uses the committed order journal (0259) and one repeatable-read
//! snapshot. Replay coalesces writes into authoritative rows, never metre deltas.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashSet, VecDeque},
    sync::{Arc, Mutex},
};

struct Baseline {
    owner: String,
    cursor: String,
    snapshot: String,
    orders: Vec<String>,
    rolls: Vec<String>,
    warehouses: Value,
}

// Opaque cursors never expose or accept SQL snapshots. Eviction, process
// changes and journal pruning all have the same safe recovery: a snapshot.
#[derive(Clone, Default)]
pub(super) struct Cursors(Arc<Mutex<VecDeque<Arc<Baseline>>>>);

impl Cursors {
    fn find(&self, owner: &str, cursor: &str) -> Option<Arc<Baseline>> {
        self.0
            .lock()
            .ok()?
            .iter()
            .rev()
            .find(|b| b.owner == owner && b.cursor == cursor)
            .cloned()
    }

    fn save(&self, b: Baseline) {
        let Ok(mut entries) = self.0.lock() else {
            return;
        };
        entries.retain(|e| e.cursor != b.cursor);
        entries.push_back(Arc::new(b));
        let mut rows: usize = entries.iter().map(|e| e.orders.len() + e.rolls.len()).sum();
        while entries.len() > 128 || (entries.len() > 1 && rows > 200_000) {
            let Some(e) = entries.pop_front() else { break };
            rows -= e.orders.len() + e.rolls.len();
        }
    }
}

fn tag(rows: &mut Value) -> Vec<String> {
    rows.as_array_mut()
        .expect("Opening WIP rows")
        .iter_mut()
        .map(|row| {
            let id = format!("{:x}", Sha256::digest(row.to_string().as_bytes()));
            row["sync_id"] = json!(id);
            id
        })
        .collect()
}

fn patch(rows: &Value, before: &[String], after: &[String]) -> Value {
    let known: HashSet<_> = before.iter().collect();
    let added: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .zip(after)
        .filter_map(|(row, id)| (!known.contains(id)).then_some(row))
        .collect();
    if let Some(edit) = deltasync::patch::sequence_edit(before, after) {
        json!({"edit":edit,"upserts":added})
    } else {
        json!({"ids":after,"upserts":added})
    }
}

impl PostgresPreparationStore {
    pub(crate) async fn opening_page(&self, owner: &str) -> Result<Value, PreparationError> {
        self.opening_frame(owner, None).await
    }

    pub(crate) async fn opening_frame(
        &self,
        owner: &str,
        cursor: Option<&str>,
    ) -> Result<Value, PreparationError> {
        let mut base = cursor.and_then(|c| self.opening_cursors.find(owner, c));
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        // Visibility, not max(writer), also catches an older transaction
        // committing after a newer one. LISTEN is only a wake-up signal.
        let (snapshot, retained): (String, Option<bool>) = sqlx::query_as(
            "SELECT pg_current_snapshot()::text,
                pg_snapshot_xmin($1::text::pg_snapshot) >= mini_preparation_change_floor()",
        )
        .bind(base.as_ref().map(|b| b.snapshot.as_str()))
        .fetch_one(&mut *tx)
        .await?;
        if retained != Some(true) {
            base = None;
        }
        // Replay every unseen writer, collapsing repeated changes to each
        // projection. Access changes always re-evaluate both projections.
        let (mut orders, mut rolls) = (false, false);
        if let Some(previous) = &base {
            let events: Vec<String> = sqlx::query_scalar(
                "SELECT DISTINCT CASE WHEN kind='opening' THEN ref ELSE kind END
                 FROM mini_preparation_order_changes
                 WHERE writer >= pg_snapshot_xmin($1::text::pg_snapshot)
                   AND NOT pg_visible_in_snapshot(writer,$1::text::pg_snapshot)",
            )
            .bind(&previous.snapshot)
            .fetch_all(&mut *tx)
            .await?;
            if events.is_empty() {
                tx.commit().await?;
                return Ok(json!({"type":"unchanged","cursor":previous.cursor}));
            }
            for event in events {
                match event.as_str() {
                    "order"
                    | "label"
                    | "job"
                    | "stock"
                    | "split"
                    | "mini_production_maps"
                    | "mini_preparation_apparatus_settings" => orders = true,
                    "mini_inventory_placements"
                    | "mini_inventory_locations"
                    | "mini_raw_material_events"
                    | "mini_raw_material_assignments" => rolls = true,
                    "reset" => {
                        base = None;
                        break;
                    }
                    _ => {
                        orders = true;
                        rolls = true;
                    }
                }
            }
        }
        let mut page = Self::opening_page_tx(
            &mut tx,
            owner,
            orders || base.is_none(),
            rolls || base.is_none(),
        )
        .await?;
        tx.commit().await?;
        let mut next = Baseline {
            owner: owner.into(),
            cursor: format!("{:032x}", rand::random::<u128>()),
            snapshot,
            orders: match &base {
                Some(b) if !orders => b.orders.clone(),
                _ => tag(&mut page["orders"]),
            },
            rolls: match &base {
                Some(b) if !rolls => b.rolls.clone(),
                _ => tag(&mut page["rolls"]),
            },
            warehouses: page["warehouses"].clone(),
        };
        let frame = if let Some(old) = base {
            if old.orders == next.orders
                && old.rolls == next.rolls
                && old.warehouses == next.warehouses
            {
                next.cursor = old.cursor.clone();
                json!({"type":"unchanged","cursor":next.cursor})
            } else {
                let mut delta =
                    json!({"type":"delta","base_cursor":old.cursor,"cursor":next.cursor});
                if old.orders != next.orders {
                    delta["orders"] = patch(&page["orders"], &old.orders, &next.orders);
                }
                if old.rolls != next.rolls {
                    delta["rolls"] = patch(&page["rolls"], &old.rolls, &next.rolls);
                }
                if old.warehouses != next.warehouses {
                    delta["warehouses"] = next.warehouses.clone();
                }
                delta
            }
        } else {
            page["type"] = json!("snapshot");
            page["cursor"] = json!(next.cursor);
            page
        };
        self.opening_cursors.save(next);
        Ok(frame)
    }
}
