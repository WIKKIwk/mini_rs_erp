use super::*;
use crate::core::production_map::SequenceMoveState;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str) -> Value {
        json!({"stock_id":id, "revision":"1"})
    }

    #[test]
    fn shared_stock_has_independent_ranks_with_fixed_work_first() {
        let active = json!({"stock_id":"active","started_at":"now","paused":true});
        let common = vec![active.clone(), row("a"), row("b"), row("new")];
        let mut first = common.clone();
        let mut second = common.clone();
        apply_order(&mut first, &["missing".into(), "a".into()]);
        apply_order(&mut second, &["b".into(), "a".into()]);
        assert_eq!(first, common);
        assert_eq!(second, vec![active, row("b"), row("a"), row("new")]);
        let mut movement = RezkaMove {
            apparatus_id: "second".into(),
            stock_id: "b".into(),
            before_id: Some("a".into()),
            expected_version: version("second", &first),
            request_id: "request".into(),
        };
        assert_eq!(movement.reorder(&first).unwrap(), ["b", "a", "new"]);
        assert!(movement.reorder(&second).is_err());
        movement.apparatus_id = "first".into();
        assert!(movement.reorder(&first).is_err());
        movement.apparatus_id = "second".into();
        movement.stock_id = "active".into();
        assert!(movement.reorder(&first).is_err());
        movement.stock_id = "b".into();
        movement.before_id = Some("active".into());
        assert!(movement.reorder(&first).is_err());
        first[2]["started_at"] = json!("now");
        assert!(movement.reorder(&first).is_err());
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RezkaMove {
    pub apparatus_id: String,
    stock_id: String,
    before_id: Option<String>,
    expected_version: String,
    request_id: String,
}

pub(crate) fn topic(master: &str, machine: &str) -> String {
    format!(
        "rezka:{:x}",
        Sha256::digest(json!([master, machine]).to_string())
    )
}

// Same tuple encoding as MobileApi.preparationMoveRezkaSequence. Membership,
// stock revisions and barriers all belong to the drag's original view.
pub(crate) fn version(machine: &str, rows: &[Value]) -> String {
    let state: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                &row["stock_id"],
                &row["revision"],
                !row["started_at"].is_null(),
                row["paused"] == true,
            )
        })
        .collect();
    format!("{:x}", Sha256::digest(json!([machine, state]).to_string()))
}

fn apply_order(rows: &mut [Value], saved: &[String]) {
    let positions: HashMap<_, _> = saved
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    // Stable ordering keeps the existing FIFO order for newly eligible rolls.
    rows.sort_by_key(|row| {
        if !row["started_at"].is_null() {
            return (false, 0);
        }
        let rank = positions
            .get(row["stock_id"].as_str().unwrap_or_default())
            .copied();
        (true, rank.unwrap_or(usize::MAX))
    });
}

impl RezkaMove {
    fn reorder(&self, rows: &[Value]) -> Result<Vec<String>, SplitError> {
        if self.request_id.trim().is_empty()
            || self.request_id.len() > 128
            || self.before_id.as_ref() == Some(&self.stock_id)
        {
            return Err(SplitError::Invalid("Siljitish so‘rovini tekshiring"));
        }
        if self.expected_version != version(&self.apparatus_id, rows) {
            return Err(SplitError::Conflict(
                "Rezka navbati o‘zgardi. Qayta urinib ko‘ring.",
            ));
        }
        let state = SequenceMoveState {
            apparatus: self.apparatus_id.clone(),
            order_ids: rows
                .iter()
                .filter(|row| row["started_at"].is_null())
                .map(|row| {
                    row["stock_id"]
                        .as_str()
                        .map(str::to_owned)
                        .ok_or(SplitError::StoreFailed)
                })
                .collect::<Result<_, _>>()?,
            states: Default::default(),
            frozen: Default::default(),
        };
        state
            .move_relative(&self.stock_id, self.before_id.as_deref(), None)
            .map(|(ids, _)| ids)
            .map_err(|_| SplitError::Conflict("Faqat navbatdagi rulonni siljitish mumkin"))
    }
}

impl PreparationRezkaScope {
    fn master_machine(master: &str, settings: &Value, id: &str) -> Result<Self, SplitError> {
        let setup = configured_rezka(settings).ok_or(SplitError::Forbidden)?;
        let list = machines::machines(settings, &setup);
        let machine = list
            .iter()
            .find(|m| m.active && m.apparatus_id == id)
            .ok_or(SplitError::Forbidden)?;
        let small_available = list.iter().any(|m| m.active && m.stage == "small");
        Ok(Self::for_machine(master, &setup, machine, small_available))
    }

    pub(super) async fn order_queue(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        rows: &mut [Value],
    ) -> Result<(), SplitError> {
        let saved:Option<Vec<String>>=sqlx::query_scalar(
            "SELECT stock_ids FROM mini_preparation_rezka_sequences WHERE owner_ref=$1 AND apparatus_id=$2")
            .bind(&self.master).bind(&self.assigned().apparatus_id).fetch_optional(&mut **tx).await?;
        if let Some(ids) = saved {
            apply_order(rows, &ids);
        }
        Ok(())
    }
}

impl PostgresRawMaterialSplitStore {
    pub(crate) async fn master_sequence(
        &self,
        master: &str,
        id: &str,
    ) -> Result<Value, SplitError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ")
            .execute(&mut *tx)
            .await?;
        let settings = locked_apparatus_settings(&mut tx, master)
            .await
            .map_err(preparation_scope_error)?;
        let snapshot = Self::machine_queue(&mut tx, master, &settings, id).await?;
        tx.commit().await?;
        Ok(snapshot)
    }

    async fn machine_queue(tx: &mut Transaction<'_, Postgres>, master: &str, settings: &Value, id: &str) -> Result<Value, SplitError> {
        let warehouses = Self::warehouses(tx, master, "tayyorlov_masteri").await?;
        if let Some(machine) = machines::assigned_metalayzer(settings, Some(id)) {
            let scope = metalayzer::MetalayzerScope::new(master.into(), machine, warehouses);
            return scope.snapshot(tx, master, Some(0), "").await;
        }
        let scope = PreparationRezkaScope::master_machine(master, settings, id)?;
        let queue = scope.queue(tx, None).await?;
        Ok(json!({"warehouses":warehouses,"history":[],"queue":queue,
            "apparatus_id":id,"apparatus":scope.stage,"apparatus_name":scope.name,
            "scope":scope.live_key(master,&warehouses)}))
    }

    pub(crate) async fn move_rezka(
        &self,
        master: &str,
        movement: RezkaMove,
    ) -> Result<(), SplitError> {
        let mut tx = self.pool.begin().await?;
        // Worker starts, splits and master plans take a shared settings lock.
        // Read the effective order only after any of those transactions commit.
        let settings: Value = sqlx::query_scalar(
            "SELECT settings_json FROM mini_preparation_apparatus_settings
            WHERE owner_ref=$1 FOR UPDATE",
        )
        .bind(master)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(SplitError::Forbidden)?;
        let id = &movement.apparatus_id;
        let request = json!(movement);
        let prior: Option<Value> = sqlx::query_scalar(
            "SELECT last_move FROM mini_preparation_rezka_sequences
             WHERE owner_ref=$1 AND apparatus_id=$2 AND last_move->>'request_id'=$3",
        )
        .bind(master)
        .bind(id)
        .bind(&movement.request_id)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(previous) = prior {
            if previous != request {
                return Err(SplitError::Conflict("So‘rov kaliti takrorlandi"));
            }
            return Ok(());
        }
        let snapshot = Self::machine_queue(&mut tx, master, &settings, id).await?;
        let rows = snapshot["queue"].as_array().ok_or(SplitError::StoreFailed)?;
        let ids = movement.reorder(rows)?;
        sqlx::query("INSERT INTO mini_preparation_rezka_sequences(owner_ref,apparatus_id,stock_ids,last_move)
            VALUES($1,$2,$3,$4) ON CONFLICT(owner_ref,apparatus_id) DO UPDATE
            SET stock_ids=EXCLUDED.stock_ids,last_move=EXCLUDED.last_move")
            .bind(master).bind(id).bind(ids).bind(request).execute(&mut *tx).await?;
        sqlx::query("SELECT pg_notify('mini_inventory_live',$1)")
            .bind(topic(master, id))
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}
