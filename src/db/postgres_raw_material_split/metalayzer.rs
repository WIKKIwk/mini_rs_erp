use super::*;
use crate::core::gscale::{models::RawMaterialStockEntry, ports::GscalePortError};
use crate::core::{preparation::queue_policy, production_map::ApparatusQueuePolicy};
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
            scope.strict = queue_policy(&settings, &scope.machine.apparatus_id)
                == ApparatusQueuePolicy::StrictSequence;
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
        let mut scope =
            PreparationRezkaScope::for_machine(&master, &setup, &machine, small_available);
        scope.strict =
            queue_policy(&settings, &machine.apparatus_id) == ApparatusQueuePolicy::StrictSequence;
        Ok(Self::Rezka(scope))
    }
}

pub(super) struct MetalayzerScope {
    pub(super) strict: bool,
    pub(super) master: String,
    pub(super) machine: machines::Machine,
    pub(super) warehouses: Vec<String>,
}

impl MetalayzerScope {
    pub(super) fn new(master: String, machine: machines::Machine, warehouses: Vec<String>) -> Self {
        Self {
            strict: false,
            master,
            machine,
            warehouses,
        }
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
        value["queue"] = Value::Array(self.rows(tx, false, limit, warehouse, worker).await?);
        if worker != self.master {
            value["history"] = Value::Array(self.rows(tx, true, limit, warehouse, worker).await?);
        } else {
            value["history"] = json!([]);
        }
        Ok(value)
    }

    async fn rows(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        marked: bool,
        limit: Option<i64>,
        warehouse: &str,
        worker: &str,
    ) -> Result<Vec<Value>, SplitError> {
        let names: Vec<_> = self
            .warehouses
            .iter()
            .map(|name| name.trim().to_lowercase())
            .collect();
        let rows: Vec<Value> = sqlx::query_scalar(
                "SELECT jsonb_build_object('stock_id',id,'id',id,'barcode',barcode,
                    'warehouse',warehouse,'item_code',item_code,'item_name',item_name,
                    'qty',qty,'uom',uom,'is_metalayzer',is_metalayzer,
                    'revision',extract(epoch FROM updated_at)::text,'apparatus_id',$6::text,
                    'started_at',work_started,'paused',coalesce(work_paused,false),'can_cancel_start',can_cancel,
                    'queue_blocked',($7 AND rank_no > 1) OR (work_owner IS NOT NULL AND work_owner<>$8 AND $8<>$5))
                 FROM (
                    SELECT s.*,a.started_at AS work_started,a.worker_id AS work_owner,a.paused AS work_paused,
                        a.cancel_checkpoint IS NOT NULL AS can_cancel,
                        row_number() OVER (ORDER BY a.started_at NULLS LAST,array_position(seq.stock_ids,s.id)
                        NULLS LAST,s.updated_at DESC,s.id DESC) AS rank_no
                    FROM mini_raw_material_stock s
                    LEFT JOIN mini_preparation_split_starts a ON NOT $1 AND a.stock_id=s.id
                        AND a.revision=extract(epoch FROM s.updated_at)::text
                    LEFT JOIN mini_preparation_rezka_sequences seq
                        ON NOT $1 AND seq.owner_ref=$5 AND seq.apparatus_id=$6
                    WHERE s.is_metalayzer=$1 AND s.status <> 'deleted'
                      AND ($1 OR (s.status <> 'consumed' AND s.qty > 0 AND (a.stock_id IS NULL OR a.apparatus_id=$6)))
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
            .bind(self.strict && !marked).bind(worker)
            .fetch_all(&mut **tx)
            .await?;
        Ok(rows)
    }
}

impl MetalayzerScope {
    async fn check_head(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        barcode: &str,
    ) -> Result<(), SplitError> {
        if self.strict
            && self
                .rows(tx, false, Some(1), "", &self.master)
                .await?
                .first()
                .and_then(|head| head["barcode"].as_str())
                .is_none_or(|first| !first.eq_ignore_ascii_case(barcode.trim()))
        {
            return Err(SplitError::Conflict(
                "Avval navbat boshidagi rulonni tugating",
            ));
        }
        Ok(())
    }

    pub(super) async fn start(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        worker: &str,
        input: &SplitStart,
    ) -> Result<Value, SplitError> {
        if input.guided_apparatus_id != self.machine.apparatus_id || input.cut_mode.is_some() {
            return Err(SplitError::Forbidden);
        }
        corrections::lock_machine(tx, &self.master, &input.guided_apparatus_id).await?;
        let warehouse: String = sqlx::query_scalar(
            "SELECT warehouse FROM mini_raw_material_stock
            WHERE id=$1 AND lower(barcode)=lower($2) AND extract(epoch FROM updated_at)::text=$3
            AND NOT is_metalayzer AND status NOT IN ('deleted','consumed') AND qty>0 FOR UPDATE",
        )
        .bind(&input.stock_id)
        .bind(&input.source_barcode)
        .bind(&input.expected_revision)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(SplitError::Forbidden)?;
        if !self
            .warehouses
            .iter()
            .any(|w| w.eq_ignore_ascii_case(&warehouse))
        {
            return Err(SplitError::Forbidden);
        }
        self.check_head(tx, &input.source_barcode).await?;
        start_clock(tx, worker, &self.master, input, None).await?;
        sqlx::query_scalar("SELECT jsonb_build_object('stock_id',stock_id,'started_at',started_at)
            FROM mini_preparation_split_starts WHERE stock_id=$1 AND revision=$2 AND worker_id=$3 AND apparatus_id=$4 AND NOT paused")
            .bind(&input.stock_id).bind(&input.expected_revision).bind(worker).bind(&input.guided_apparatus_id)
            .fetch_optional(&mut **tx).await?.ok_or(SplitError::Conflict("Rulon band yoki pauzada"))
    }
}

impl PostgresRawMaterialSplitStore {
    pub(crate) async fn worker_metalayzer(
        &self,
        worker: &str,
        barcode: &str,
        expected_revision: Option<&str>,
    ) -> Result<(RawMaterialStockEntry, Value), SplitError> {
        // Hold the membership, machine and warehouse grants until the stock update commits.
        let mut tx = self.pool.begin().await?;
        let WorkerScope::Metalayzer(scope) = WorkerScope::load(&mut tx, worker).await? else {
            return Err(SplitError::Forbidden);
        };
        if barcode.trim().is_empty() {
            return Err(SplitError::Invalid("Xomashyo kodini kiriting"));
        }
        let machine = &scope.machine.apparatus_id;
        if expected_revision.is_some() {
            corrections::lock_machine(&mut tx, &scope.master, machine).await?;
        }
        let (id,revision,marked):(String,String,bool)=sqlx::query_as(
            "SELECT id,extract(epoch FROM updated_at)::text,is_metalayzer FROM mini_raw_material_stock
                WHERE lower(barcode)=lower($1) FOR UPDATE")
            .bind(barcode.trim()).fetch_optional(&mut *tx).await?.ok_or(SplitError::Forbidden)?;
        let mut work:Value=sqlx::query_scalar("SELECT jsonb_build_object('started_at',started_at,'paused',paused,
             'can_cancel_start',cancel_checkpoint IS NOT NULL,'owned',worker_id=$3 AND apparatus_id=$4)
             FROM mini_preparation_split_starts WHERE stock_id=$1 AND revision=$2 FOR UPDATE")
            .bind(&id).bind(&revision).bind(worker).bind(machine).fetch_optional(&mut *tx).await?.unwrap_or(json!({}));
        if work["owned"] == false {
            return Err(SplitError::Conflict("Rulon boshqa ishchida"));
        }
        if let Some(expected) = expected_revision {
            if !marked {
                scope.check_head(&mut tx, barcode).await?;
                if revision != expected || work["owned"] != true || work["paused"] != false {
                    return Err(SplitError::Conflict("Avval ushbu rulonda ishni boshlang"));
                }
            }
        }
        let row = metalayzer_stock_tx(
            &mut tx,
            barcode,
            &scope.warehouses,
            expected_revision.is_some(),
        )
        .await
        .map_err(|err| match err {
            GscalePortError::InvalidInput(code) if code == "metalayzer_material_unavailable" => {
                SplitError::Conflict("Bu xomashyo sarflangan")
            }
            GscalePortError::InvalidInput(_) => SplitError::Forbidden,
            _ => SplitError::StoreFailed,
        })?;
        if expected_revision.is_some() && !marked {
            sqlx::query("DELETE FROM mini_preparation_split_starts WHERE stock_id=$1")
                .bind(&id)
                .execute(&mut *tx)
                .await?;
            sqlx::query("UPDATE mini_raw_material_stock s SET payload_json=payload_json ||
                jsonb_build_object('preparation_metalayzer',jsonb_build_object('worker',$2::text,'machine',$3::text,
                'master',$4::text,'revision',extract(epoch FROM updated_at)::text,'started_at',$5::jsonb,
                'last_event',(SELECT max(id) FROM mini_raw_material_events WHERE barcode_key=lower(s.barcode))))
                WHERE id=$1").bind(&id).bind(worker).bind(machine).bind(&scope.master).bind(&work["started_at"])
                .execute(&mut *tx).await?;
            work = json!({});
        }
        work["revision"] = json!(revision);
        work["apparatus_id"] = json!(machine);
        tx.commit().await?;
        Ok((row, work))
    }
}
