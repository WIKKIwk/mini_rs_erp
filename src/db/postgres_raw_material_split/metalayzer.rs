use super::*;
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
            return Ok(Self::Metalayzer(MetalayzerScope {
                master,
                machine,
                warehouses,
            }));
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
        Ok(Self::Rezka(PreparationRezkaScope::for_machine(
            &master,
            &setup,
            &machine,
            small_available,
        )))
    }
}

pub(super) struct MetalayzerScope {
    master: String,
    machine: machines::Machine,
    warehouses: Vec<String>,
}

impl MetalayzerScope {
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
            "scope":self.live_key(worker), "issues":[]
        });
        let names: Vec<_> = self
            .warehouses
            .iter()
            .map(|name| name.trim().to_lowercase())
            .collect();
        for (field, marked) in [("queue", false), ("history", true)] {
            let rows: Vec<Value> = sqlx::query_scalar(
                "SELECT jsonb_build_object('stock_id',id,'id',id,'barcode',barcode,
                    'warehouse',warehouse,'item_code',item_code,'item_name',item_name,
                    'qty',qty,'uom',uom,'is_metalayzer',is_metalayzer)
                 FROM mini_raw_material_stock
                 WHERE is_metalayzer=$1 AND status <> 'deleted'
                   AND ($1 OR (status <> 'consumed' AND qty > 0))
                   AND lower(btrim(warehouse)) = ANY($2::text[])
                   AND ($3='' OR lower(warehouse)=lower($3))
                 ORDER BY updated_at DESC,id DESC LIMIT NULLIF($4::bigint,0)",
            )
            .bind(marked)
            .bind(&names)
            .bind(warehouse)
            .bind(limit.unwrap_or(100))
            .fetch_all(&mut **tx)
            .await?;
            value[field] = Value::Array(rows);
        }
        Ok(value)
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
        let row = metalayzer_stock_tx(&mut tx, barcode, &scope.warehouses, complete)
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
        tx.commit().await?;
        Ok(row)
    }
}
