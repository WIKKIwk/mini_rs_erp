use super::*;
use crate::core::{preparation::queue_policy, production_map::ApparatusQueuePolicy};
use crate::core::gscale::{models::RawMaterialStockEntry, ports::GscalePortError};
use crate::db::postgres_gscale_receipt::metalayzer_stock_tx;
use sha2::{Digest, Sha256};

pub(super) enum WorkerScope {
    Rezka(PreparationRezkaScope),
    Metalayzer(MetalayzerScope),
}

impl WorkerScope {
    pub(super) async fn load(
        tx: &mut Transaction<'_, Postgres>,
        worker: &str,
    ) -> Result<Self, SplitError> {
        let (team, stage, binding) = lock_worker_membership(tx, worker)
            .await
            .map_err(preparation_scope_error)?;
        let stage = stage.ok_or(SplitError::Forbidden)?;
        let master = cutting_team_master(tx, team)
            .await
            .map_err(preparation_scope_error)?;
        let settings = locked_apparatus_settings(tx, &master)
            .await
            .map_err(preparation_scope_error)?;
        if stage == "metalayzer" {
            let machine = machines::assigned_metalayzer(&settings, binding.as_deref())
                .ok_or(SplitError::Forbidden)?;
            let warehouses =
                PostgresRawMaterialSplitStore::warehouses(tx, &master, "tayyorlov_masteri").await?;
            let mut scope = MetalayzerScope::new(master, machine, warehouses);
            scope.strict = queue_policy(&settings, &scope.machine.apparatus_id) == ApparatusQueuePolicy::StrictSequence;
            return Ok(Self::Metalayzer(scope));
        }
        if !matches!(stage.as_str(), "large" | "small") {
            return Err(SplitError::Forbidden);
        }
        let setup = configured_rezka(&settings).ok_or(SplitError::Forbidden)?;
        let machine = machines::assigned(&settings, &setup, &stage, binding.as_deref())
            .ok_or(SplitError::Forbidden)?;
        let small_available = stage == "small"
            || machines::machines(&settings, &setup)
                .iter()
                .any(|m| m.active && m.stage == "small");
        let mut scope = PreparationRezkaScope::for_machine(
            &master,
            &setup,
            &machine,
            small_available,
        );
        scope.strict = queue_policy(&settings, &machine.apparatus_id) == ApparatusQueuePolicy::StrictSequence;
        Ok(Self::Rezka(scope))
    }
}

pub(super) struct MetalayzerScope {
    strict: bool,
    master: String,
    machine: machines::Machine,
    warehouses: Vec<String>,
}

impl MetalayzerScope {
    pub(super) fn new(master: String, machine: machines::Machine, warehouses: Vec<String>) -> Self {
        Self { strict: false, master, machine, warehouses }
    }

    pub(super) fn live_key(&self, worker: &str) -> String {
        let key = json!([worker, self.master, self.machine, self.warehouses]);
        format!("{:x}", Sha256::digest(key.to_string()))
    }

    pub(super) async fn snapshot(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        worker: &str,
        limit: Option<i64>,
        warehouse: &str,
    ) -> Result<Value, SplitError> {
        // Unmarked rows follow the scan rules. Completed history also includes consumed rolls.
        let mut value = json!({
            "apparatus":"metalayzer","apparatus_id":self.machine.apparatus_id,
            "apparatus_name":self.machine.name, "warehouses":self.warehouses,
            "sequence_topic":sequence::topic(&self.master,&self.machine.apparatus_id),
            "scope":self.live_key(worker), "issues":[]
        });
        value["queue"] = Value::Array(self.rows(tx, false, limit, warehouse).await?);
        if worker != self.master {
            value["history"] = Value::Array(self.rows(tx, true, limit, warehouse).await?);
        } else {
            value["history"] = json!([]);
        }
        Ok(value)
    }

    async fn rows(&self, tx: &mut Transaction<'_, Postgres>, marked: bool, limit: Option<i64>, warehouse: &str) -> Result<Vec<Value>, SplitError> {
        let names: Vec<_> = self
            .warehouses
            .iter()
            .map(|name| name.trim().to_lowercase())
            .collect();
        let rows: Vec<Value> = sqlx::query_scalar(
                "SELECT jsonb_build_object('stock_id',id,'id',id,'barcode',barcode,
                    'warehouse',warehouse,'item_code',item_code,'item_name',item_name,
                    'qty',qty,'uom',uom,'is_metalayzer',is_metalayzer,
                    'queue_blocked',$7 AND rank_no > 1)
                 FROM (
                    SELECT s.*, row_number() OVER (ORDER BY array_position(seq.stock_ids,s.id)
                        NULLS LAST,s.updated_at DESC,s.id DESC) AS rank_no
                    FROM mini_raw_material_stock s
                    LEFT JOIN mini_preparation_rezka_sequences seq
                        ON NOT $1 AND seq.owner_ref=$5 AND seq.apparatus_id=$6
                    WHERE s.is_metalayzer=$1 AND s.status <> 'deleted'
                      AND ($1 OR (s.status <> 'consumed' AND s.qty > 0))
                      AND lower(btrim(s.warehouse)) = ANY($2::text[])
                 ) ranked
                 WHERE ($3='' OR lower(warehouse)=lower($3))
                 ORDER BY rank_no LIMIT NULLIF($4::bigint,0)",
            )
            .bind(marked)
            .bind(&names)
            .bind(warehouse)
            .bind(limit.unwrap_or(100))
            .bind(&self.master)
            .bind(&self.machine.apparatus_id)
            .bind(self.strict && !marked)
            .fetch_all(&mut **tx)
            .await?;
        Ok(rows)
    }
}

impl PostgresRawMaterialSplitStore {
    pub(crate) async fn worker_metalayzer(
        &self,
        worker: &str,
        barcode: &str,
        complete: bool,
    ) -> Result<RawMaterialStockEntry, SplitError> {
        // Hold the membership, machine and warehouse grants until the stock update commits.
        let mut tx = self.pool.begin().await?;
        let WorkerScope::Metalayzer(scope) = WorkerScope::load(&mut tx, worker).await? else {
            return Err(SplitError::Forbidden);
        };
        if barcode.trim().is_empty() {
            return Err(SplitError::Invalid("Xomashyo kodini kiriting"));
        }
        let allowed = !complete || !scope.strict || scope.rows(&mut tx, false, Some(1), "").await?
            .first().and_then(|head| head["barcode"].as_str())
            .is_some_and(|first| first.eq_ignore_ascii_case(barcode.trim()));
        let row = metalayzer_stock_tx(&mut tx, barcode, &scope.warehouses, complete && allowed)
            .await
            .map_err(|err| match err {
                GscalePortError::InvalidInput(code)
                    if code == "metalayzer_material_unavailable" =>
                {
                    SplitError::Conflict("Bu xomashyo sarflangan")
                }
                GscalePortError::InvalidInput(_) => SplitError::Forbidden,
                _ => SplitError::StoreFailed,
            })?;
        if !allowed && !row.is_metalayzer {
            return Err(SplitError::Conflict("Avval navbat boshidagi rulonni tugating"));
        }
        tx.commit().await?;
        Ok(row)
    }
}
