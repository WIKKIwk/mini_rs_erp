pub(crate) mod sequence;
mod metalayzer;
pub(crate) mod corrections;
use metalayzer::WorkerScope;

use crate::core::{
    auth::models::{Principal, PrincipalRole},
    gscale::{epc::GscaleEpcGenerator, ports::EpcSource},
    inventory_movements::inventory_role_code,
    preparation::{PreparationError, cutting_work::{CuttingPlan, automatic_guided_roll, guided_roll_for_order}},
    raw_material_split::*,
};
use crate::db::postgres_preparation::paddons::issue_prepared_roll_for_split;
use crate::db::postgres_preparation::{
    cutting_work::{cutting_team_master, LEGACY_FEED},
    workers::{configured_rezka, lock_worker_membership, locked_apparatus_settings},
};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction, types::Json};

impl From<sqlx::Error> for SplitError {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "raw material split storage failed");
        Self::StoreFailed
    }
}
// A split can unpack an existing QR roll from its current warehouse pallet.
const PACKED_ROLL: &str = "LEFT JOIN LATERAL (
 SELECT p.id,p.code FROM mini_raw_material_paddon_units u
 JOIN mini_raw_material_paddons p ON p.id=u.paddon_id
 JOIN mini_warehouses w ON w.id=p.warehouse_id
 WHERE s.status='on_paddon' AND u.stock_id=s.id AND u.issue_id IS NULL AND u.prepared_roll
 AND NOT w.is_group AND lower(w.name)=lower(s.warehouse)
) packed ON true";
const SPLITTABLE: &str = "(s.status='available' OR packed.id IS NOT NULL) AND s.reserved_order_id='' AND s.uom='kg'
 AND s.qty > 0 AND s.width_mm > 0 AND s.micron > 0
 AND btrim(COALESCE(s.payload_json->>'inventory_transfer_id',''))=''
 AND NOT EXISTS(SELECT 1 FROM mini_raw_material_assignments a WHERE lower(a.barcode)=lower(s.barcode)
 AND COALESCE(a.payload_json->>'assigned_by_role','') <> 'tayyorlov_masteri')
 AND NOT EXISTS(SELECT 1 FROM mini_inventory_placements p
 JOIN mini_inventory_locations l ON l.id=p.physical_location_id
 LEFT JOIN mini_warehouses w ON w.id=l.warehouse_id
 WHERE p.asset_kind='raw_material' AND lower(p.asset_ref)=lower(s.id)
 AND (l.kind<>'warehouse' OR w.name IS NULL OR lower(w.name)<>lower(s.warehouse)))";
const SOURCE_JSON: &str = "jsonb_build_object('stock_id',s.id,'barcode',s.barcode,
 'revision',extract(epoch FROM s.updated_at)::text,
 'warehouse',s.warehouse,'item_code',s.item_code,'item_name',s.item_name,
 'kg',trim_scale(s.qty)::text,'width_mm',trim_scale(s.width_mm)::text,'micron',trim_scale(s.micron)::text,
 'length_m',trim_scale(s.length_m)::text,
 'rezka_machine_id',s.payload_json->'rezka_machine_id',
 'rezka_plan',s.payload_json->'rezka_plan',
 'active_cut',(SELECT a.cut_mode FROM mini_preparation_split_starts a
               WHERE a.stock_id=s.id AND a.revision=extract(epoch FROM s.updated_at)::text),
 'guided_roll',COALESCE(s.payload_json->'guided_roll', (SELECT r.payload_json#>'{order_assignment,guided_roll}' FROM mini_gscale_receipts r
   WHERE r.name=s.source_receipt_id AND r.barcode=s.barcode AND r.status='submitted'
   AND r.payload_json->>'actor_role'='tayyorlov_masteri'
   AND COALESCE(r.payload_json#>>'{order_assignment,order_id}','')='')),
 'preparation_owner_ref', (SELECT r.payload_json->>'actor_ref' FROM mini_gscale_receipts r
   WHERE r.name=s.source_receipt_id AND r.status='submitted' AND r.payload_json->>'actor_role'='tayyorlov_masteri'),
 'cutting_orders',COALESCE((SELECT j.plan->'orders' FROM mini_gscale_receipts r
   JOIN mini_preparation_cutting_jobs j ON j.id::text=r.payload_json->>'cutting_job_id'
   WHERE r.name=s.source_receipt_id AND r.barcode=s.barcode AND r.status='submitted'
   AND r.payload_json->>'actor_role'='tayyorlov_masteri' AND r.payload_json->>'actor_ref'=j.submitted_by
   AND COALESCE(r.payload_json#>>'{order_assignment,order_id}','')=''), '[]'::jsonb))";
const SCOPE: &str = "EXISTS(SELECT 1 FROM mini_warehouse_assignments a JOIN mini_warehouses w
 ON lower(w.name)=lower(a.warehouse_name) WHERE a.assignment_kind='warehouse'
 AND a.principal_role=$3 AND a.principal_ref=$1
 AND NOT w.is_group AND lower(w.name)=lower(s.warehouse))";

pub(crate) fn guided_roll(source: &Value) -> Result<Option<guided::GuidedRoll>, SplitError> {
    let mut layout: Option<guided::GuidedRoll> =
        serde_json::from_value(source["guided_roll"].clone()).map_err(|_| SplitError::StoreFailed)?;
    if let Some(layout) = &mut layout {
        // Old receipts carry the previous catalog IDs. Keep their lane layout
        // and resolve the two cut stages to the dedicated preparation machines.
        layout.setup.use_preparation_apparatus();
    }
    Ok(layout)
}

pub(crate) struct PreparationRezkaScope {
    strict: bool,
    master: String,
    stage: String,
    setup: guided::RezkaSetup,
    diameter_enabled: bool,
    name: String,
    small_available: bool,
}

impl PreparationRezkaScope {
    fn for_machine(master: &str, setup: &guided::RezkaSetup, machine: &machines::Machine, small_available: bool) -> Self {
        let mut setup = setup.clone();
        let assigned = if machine.stage == "large" { &mut setup.large } else { &mut setup.small };
        assigned.apparatus_id.clone_from(&machine.apparatus_id);
        assigned.max_width_mm = machine.max_width_mm;
        Self { strict: false, master: master.into(), stage: machine.stage.clone(), setup,
            diameter_enabled: machine.diameter_enabled, name: machine.name.clone(), small_available }
    }

    fn assigned(&self) -> &guided::RezkaMachine {
        if self.stage == "large" { &self.setup.large } else { &self.setup.small }
    }

    pub(crate) fn layout(&self, source: &Value) -> Result<Option<guided::GuidedRoll>, SplitError> {
        if source["rezka_machine_id"].as_str().is_some_and(|id| id != self.assigned().apparatus_id) {
            return Err(SplitError::Forbidden);
        }
        Ok(guided_roll(source)?.map(|mut layout| {
            layout.setup = self.setup.clone();
            layout
        }))
    }

    fn live_key(&self, worker: &str, warehouses: &[String]) -> String {
        use sha2::{Digest, Sha256};
        let key = json!([worker, self.master, self.stage, self.setup, self.name, self.diameter_enabled, self.small_available, warehouses]);
        format!("{:x}", Sha256::digest(key.to_string().as_bytes()))
    }

    async fn load(tx: &mut Transaction<'_, Postgres>, worker: &str) -> Result<Self, SplitError> {
        match WorkerScope::load(tx, worker).await? {
            WorkerScope::Rezka(scope) => Ok(scope),
            WorkerScope::Metalayzer(_) => Err(SplitError::Forbidden),
        }
    }

    async fn resolve_source(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        source: &mut Value,
    ) -> Result<bool, SplitError> {
        if source["preparation_owner_ref"].as_str() != Some(self.master.as_str()) {
            return Err(SplitError::Forbidden);
        }
        if !source["guided_roll"].is_null() {
            return Ok(false);
        }

        // Rolls posted before automatic layouts can use their original cutting job.
        let saved: Option<(Json<CuttingPlan>, Option<String>)> = sqlx::query_as(&format!(
            "SELECT j.plan, {LEGACY_FEED} FROM mini_raw_material_stock s
             JOIN mini_gscale_receipts r ON r.name=s.source_receipt_id AND r.barcode=s.barcode
             JOIN mini_preparation_cutting_jobs j ON j.id::text=r.payload_json->>'cutting_job_id'
             WHERE s.id=$1 AND r.status='submitted' AND r.payload_json->>'actor_role'='tayyorlov_masteri'
             AND r.payload_json->>'actor_ref'=$2 AND j.submitted_by=$2
             AND COALESCE(r.payload_json#>>'{{order_assignment,order_id}}','')=''",
        ))
        .bind(source["stock_id"].as_str().ok_or(SplitError::StoreFailed)?)
        .bind(&self.master)
        .fetch_optional(&mut **tx)
        .await?;
        let (plan, offset) = saved.unzip();
        self.restore_layout(source, plan.map(|Json(plan)| plan), offset.flatten().as_deref())?;
        Ok(true)
    }

    fn restore_layout(&self, source: &mut Value, plan: Option<CuttingPlan>, offset: Option<&str>) -> Result<(), SplitError> {
        let missing = SplitError::Invalid("Bu rulon uchun avtomatik Rezka sxemasi mavjud emas");
        let Some(plan) = plan else { return Err(missing) };
        let layout = match plan.guided_roll {
            Some(layout) => layout,
            None => {
                let width = source["width_mm"].as_str().and_then(|value| value.parse().ok())
                    .ok_or(SplitError::StoreFailed)?;
                if plan.lane_order.is_empty() {
                    automatic_guided_roll(self.setup.clone(), &plan.orders, &plan.variants,
                        plan.extra_width_mm, width, None)
                } else {
                    let ids: Vec<_> = plan.lane_order.iter().map(String::as_str).collect();
                    guided_roll_for_order(self.setup.clone(), &plan.orders, &plan.variants,
                        &ids, plan.extra_width_mm, width).map(Some)
                }
                    .map_err(|error| match error {
                        PreparationError::Invalid(message) => SplitError::Invalid(message),
                        _ => SplitError::StoreFailed,
                    })?
                    .ok_or(missing)?
            }
        };
        let length = quantity(source["length_m"].as_str().unwrap_or(""), false)?;
        source["guided_roll"] = json!(layout.segment(quantity(offset.unwrap_or("0"), true)?, length)?);
        Ok(())
    }

    pub(crate) fn choices<'a>(&self, source: &Value, layout: &'a guided::GuidedRoll)
        -> Result<Vec<guided::GuidedCut<'a>>, SplitError>
    {
        let width = source["width_mm"].as_str().ok_or(SplitError::StoreFailed)?;
        let units = quantity(width, false)?;
        let mut choices = Vec::new();
        let default = if self.small_available { layout.cut(width)? } else { layout.direct(width)? };
        let Some(default) = default else { return Ok(choices) };
        let add_direct = self.stage == "large" && default.mode != guided::CutMode::Direct;
        choices.push(default);
        if add_direct && let Some(cut) = layout.direct(width)? {
            choices.push(cut);
        }
        choices.retain(|cut| {
            self.allows_cut(cut, units)
                && ["rezka_plan", "active_cut"].iter().all(|key| {
                    source[*key].is_null() || source[*key] == cut.mode.name()
                })
        });
        Ok(choices)
    }

    // Only the master's preview may look past the current cut. Worker validation
    // still checks both the stored plan and the active cycle.
    fn plan_modes(&self, source: &Value, paused_machine: Option<&str>) -> Result<Vec<&'static str>, SplitError> {
        if paused_machine.is_some_and(|id| id != self.assigned().apparatus_id) {
            return Ok(Vec::new());
        }
        let layout = self.layout(source)?.ok_or(SplitError::Forbidden)?;
        let candidate = json!({"width_mm":source["width_mm"]});
        Ok(self.choices(&candidate, &layout).unwrap_or_default().iter()
            .map(|cut| cut.mode.name()).collect())
    }

    fn validate_start(&self, source: &Value, input: &SplitStart) -> Result<guided::CutMode, SplitError> {
        if source["stock_id"] != input.stock_id || source["revision"] != input.expected_revision {
            return Err(SplitError::Conflict("Rulon o‘zgargan. Qayta skanerlang"));
        }
        let layout = self.layout(source)?.ok_or(SplitError::Forbidden)?;
        let cut = self.choices(source, &layout)?.into_iter()
            .find(|c| input.cut_mode.is_none_or(|mode| mode == c.mode)
                && input.guided_apparatus_id == c.apparatus_id)
            .ok_or(SplitError::Forbidden)?;
        quantity(source["length_m"].as_str().unwrap_or(""), false)?;
        Ok(cut.mode)
    }

    fn queue_item(&self, mut source: Value) -> Option<Value> {
        let width = source["width_mm"].as_str()?;
        quantity(source["length_m"].as_str()?, false).ok()?;
        let layout = self.layout(&source).ok()??;
        self.choices(&source, &layout).ok()?.into_iter().next()?;
        // A narrow job stays in the small queue until assigned to large
        // by the master or claimed there by scanning its physical QR.
        if self.stage == "large" && self.small_available && source["rezka_plan"].is_null()
            && source["started_at"].is_null()
            && layout.cut(width).ok()??.mode == guided::CutMode::Small {
            return None;
        }
        let row = source.as_object_mut()?;
        row.remove("guided_roll");
        row.remove("preparation_owner_ref");
        row.remove("cutting_orders");
        row.insert("lanes".into(), json!(layout.lanes));
        Some(source)
    }

    async fn queue(&self, tx: &mut Transaction<'_, Postgres>, worker: Option<&str>) -> Result<Vec<Value>, SplitError> {
        // Child rolls retain the master's receipt but have their own barcode and lanes.
        let rows: Vec<(Value, Option<Value>, Option<String>)> = sqlx::query_as(&format!(
            "SELECT {SOURCE_JSON} || jsonb_build_object('started_at',active.started_at,'paused',active.paused,'can_cancel_start',active.cancel_checkpoint IS NOT NULL,
                        'other_worker',active.worker_id <> $4),
                    CASE WHEN s.payload_json->'guided_roll' IS NULL
                          AND receipt.payload_json#>'{{order_assignment,guided_roll}}' IS NULL
                         THEN j.plan END,
                    CASE WHEN s.payload_json->'guided_roll' IS NULL
                          AND receipt.payload_json#>'{{order_assignment,guided_roll}}' IS NULL
                         THEN {LEGACY_FEED} END
             FROM mini_raw_material_stock s
             LEFT JOIN mini_preparation_split_starts active
               ON active.stock_id=s.id AND active.revision=extract(epoch FROM s.updated_at)::text
             JOIN mini_gscale_receipts receipt ON receipt.name=s.source_receipt_id
             LEFT JOIN mini_preparation_cutting_jobs j
               ON j.id::text=receipt.payload_json->>'cutting_job_id' AND j.submitted_by=$1
               AND receipt.barcode=s.barcode
               AND COALESCE(receipt.payload_json#>>'{{order_assignment,order_id}}','')=''
             {PACKED_ROLL}
             WHERE receipt.status='submitted' AND receipt.payload_json->>'actor_ref'=$1
               AND receipt.payload_json->>'actor_role'=$2
               AND (s.payload_json ? 'guided_roll' OR j.id IS NOT NULL
                    OR (receipt.barcode=s.barcode AND receipt.payload_json#>'{{order_assignment,guided_roll}}' IS NOT NULL))
               AND {SPLITTABLE} AND {SCOPE}
               AND (active.worker_id IS NULL OR (active.apparatus_id=$5 AND ($4::text IS NULL OR active.worker_id=$4 OR $6)))
               AND NOT EXISTS (SELECT 1 FROM mini_raw_material_assignments a
                               WHERE lower(a.barcode)=lower(s.barcode))
             ORDER BY active.started_at NULLS LAST,s.created_at,s.id",
        ))
        .bind(&self.master)
        .bind("tayyorlov_masteri")
        .bind("tayyorlov_masteri")
        .bind(worker)
        .bind(&self.assigned().apparatus_id)
        .bind(self.strict)
        .fetch_all(&mut **tx)
        .await?;
        let mut visible: Vec<_> = rows.into_iter().filter_map(|(mut source, plan, offset)| {
            if source["guided_roll"].is_null() {
                self.restore_layout(&mut source, serde_json::from_value(plan?).ok(), offset.as_deref()).ok()?;
            }
            self.queue_item(source)
        }).collect();
        self.order_queue(tx, &mut visible).await?;
        // Rank before hiding a colleague's active roll or filtering the worker window.
        for (index, row) in visible.iter_mut().enumerate() {
            if self.strict && index > 0 {
                row["queue_blocked"] = json!(true);
            }
        }
        visible.retain_mut(|row| row.as_object_mut().and_then(|obj| obj.remove("other_worker")) != Some(Value::Bool(true)));
        Ok(visible)
    }

    pub(crate) fn allows_cut(&self, cut: &guided::GuidedCut<'_>, input_width: i64) -> bool {
        let assigned = self.assigned();
        let small_limit = i64::from(self.setup.small.max_width_mm) * 1_000_000;
        cut.stage == self.stage
            && cut.apparatus_id == assigned.apparatus_id
            && input_width <= i64::from(assigned.max_width_mm) * 1_000_000
            && (cut.stage != "large"
                || cut.outputs.iter().all(|output| {
                    output.lanes.len() == 1
                        || quantity(&output.width_mm, false).is_ok_and(|width| width <= small_limit)
                }))
    }
}

fn preparation_scope_error(error: PreparationError) -> SplitError {
    match error {
        PreparationError::Forbidden => SplitError::Forbidden,
        _ => SplitError::StoreFailed,
    }
}

/// Selected order identities always come from the plan of this exact parent receipt.
fn validate_cut_orders(source: &Value, command: &SplitCreate) -> Result<(), SplitError> {
    for line in &command.outputs {
        let Some(id) = &line.order_id else { continue };
        let planned_width = source["cutting_orders"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|order| order["order_id"].as_str() == Some(id))
            .and_then(|order| order["width_mm"].as_f64())
            .and_then(crate::core::quantity::erp_quantity_to_units)
            .ok_or(SplitError::Invalid("Buyurtma asl rulon bichimiga kirmaydi"))?;
        if planned_width != quantity(&line.width_mm, false)?
            || line.length_m.as_deref().is_none_or(|m| m.trim().is_empty())
        {
            return Err(SplitError::Invalid(
                "Buyurtma eniga mos rulon va metraj kiriting",
            ));
        }
    }
    Ok(())
}

#[derive(Clone)]
pub struct PostgresRawMaterialSplitStore {
    pool: PgPool,
}
impl PostgresRawMaterialSplitStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    /// Preview common modes or atomically assign the selected master receipts.
    pub(crate) async fn rezka_plan(&self, master: &str, input: RezkaPlanRequest) -> Result<Value, SplitError> {
        let mut receipts = input.receipt_names;
        let by_stock = input.paused_stock_id.is_some();
        if let Some(stock) = input.paused_stock_id {
            if !receipts.is_empty() {
                return Err(SplitError::Invalid("Bitta qoldiq rulonni tanlang"));
            }
            receipts.push(stock);
        }
        if !(1..=100).contains(&receipts.len()) || receipts.iter().any(|r| r.trim().is_empty()) {
            return Err(SplitError::Invalid("1–100 ta rulon tanlang"));
        }
        receipts.sort();
        receipts.dedup();
        let mut tx = self.pool.begin().await?;
        let settings = locked_apparatus_settings(&mut tx, master).await.map_err(preparation_scope_error)?;
        let setup = configured_rezka(&settings).ok_or(SplitError::Invalid("Avval Rezka apparatlarini sozlang"))?;
        let scope = PreparationRezkaScope {
            strict: false,
            master: master.to_owned(), stage: "large".into(), diameter_enabled: false, name: String::new(), small_available: true, setup,
        };
        let mut options = vec!["halves", "direct", "small"];
        let machines = machines::machines(&settings, &scope.setup);
        let small_available = machines.iter().any(|m| m.active && m.stage == "small");
        let mut candidates: Vec<_> = machines.iter()
            .filter(|m| m.active).map(|m| (PreparationRezkaScope::for_machine(master, &scope.setup, m, small_available), options.clone())).collect();
        let mut pins = Vec::new();
        let mut revisions = std::collections::BTreeMap::new();
        let mut current = Vec::new();
        let mut stocks = Vec::new();
        let mut paused = Vec::new();
        let target = if by_stock { "s.id=$2" } else { "r.name=$2 AND r.barcode=s.barcode" };
        let lock = if input.mode.is_some() { "FOR UPDATE OF s" } else { "" };
        for receipt in receipts {
            let mut source: Value = sqlx::query_scalar(&format!(
                "SELECT {SOURCE_JSON} FROM mini_raw_material_stock s {PACKED_ROLL}
                 JOIN mini_gscale_receipts r ON r.name=s.source_receipt_id
                 WHERE {target} AND r.status='submitted' AND r.payload_json->>'actor_ref'=$1
                   AND r.payload_json->>'actor_role'=$3 AND {SCOPE} AND {SPLITTABLE}
                   AND NOT EXISTS (SELECT 1 FROM mini_raw_material_assignments a WHERE lower(a.barcode)=lower(s.barcode))
                 {lock}"))
                .bind(master).bind(&receipt).bind("tayyorlov_masteri")
                .fetch_optional(&mut *tx).await?
                .ok_or(SplitError::Conflict("Tanlangan rulon bo‘sh emas yoki sizga tegishli emas"))?;
            scope.resolve_source(&mut tx, &mut source).await?;
            let id = source["stock_id"].as_str().ok_or(SplitError::StoreFailed)?.to_owned();
            let revision = source["revision"].as_str().ok_or(SplitError::StoreFailed)?.to_owned();
            // Saving and resuming both lock the stock first. Check the cycle in a
            // separate statement so a concurrent resume is visible after waiting.
            let cycle: Option<(bool, String, String, Option<String>)> = sqlx::query_as(
                "SELECT paused,apparatus_id,revision,cut_mode FROM mini_preparation_split_starts WHERE stock_id=$1")
                .bind(&id).fetch_optional(&mut *tx).await?;
            let machine = match cycle {
                Some((true, machine, version, cut)) if version == revision => {
                    paused.push((id.clone(), revision.clone()));
                    current.push(cut.unwrap_or_else(|| "auto".into()));
                    pins.push(json!(machine));
                    Some(machine)
                }
                Some(_) => return Err(SplitError::Conflict("Ish boshlangan rulon kesimini o‘zgartirib bo‘lmaydi")),
                None if by_stock => return Err(SplitError::Conflict("Rulon pauzada emas")),
                None => {
                    pins.push(source["rezka_machine_id"].take());
                    current.push(source["rezka_plan"].as_str().unwrap_or("auto").to_owned());
                    None
                }
            };
            quantity(source["length_m"].as_str().unwrap_or(""), false)?;
            let mut available = Vec::new();
            for (candidate, common) in &mut candidates {
                let modes = candidate.plan_modes(&source, machine.as_deref())?;
                common.retain(|mode| modes.contains(mode));
                available.extend(modes);
            }
            if available.is_empty() {
                return Err(SplitError::Invalid("Tanlangan rulonga mos kesim yo‘q"));
            }
            options.retain(|mode| available.contains(mode));
            revisions.insert(receipt, revision);
            stocks.push(id);
        }
        if let Some(mode) = input.mode {
            if revisions != input.revisions {
                return Err(SplitError::Conflict("Rulon o‘zgargan. Tanlovni qayta oching"));
            }
            if mode != "auto" && !options.contains(&mode.as_str()) {
                return Err(SplitError::Invalid("Kesim barcha tanlangan rulonlarga mos emas"));
            }
            if !paused.is_empty() && input.apparatus_id.is_some() {
                return Err(SplitError::Invalid("Pauzadagi rulon apparatini o‘zgartirib bo‘lmaydi"));
            }
            if let Some(id) = &input.apparatus_id
                && !candidates.iter().any(|(c,modes)| &c.assigned().apparatus_id == id && modes.contains(&mode.as_str())) {
                return Err(SplitError::Invalid("Apparat barcha tanlangan rulonlarga mos emas"));
            }
            let updated: Vec<(String, String)> = sqlx::query_as(
                "UPDATE mini_raw_material_stock s SET updated_at=greatest(clock_timestamp(),s.updated_at + interval '1 microsecond'),
                 payload_json=(s.payload_json-'rezka_plan'-'rezka_machine_id') ||
                   jsonb_strip_nulls(jsonb_build_object('rezka_plan',NULLIF($2::text,'auto'),'rezka_machine_id',
                     CASE WHEN s.id=ANY($4) THEN s.payload_json->>'rezka_machine_id' ELSE $3::text END))
                 WHERE s.id=ANY($1) RETURNING s.id,extract(epoch FROM s.updated_at)::text")
                .bind(&stocks).bind(&mode).bind(input.apparatus_id)
                .bind(paused.iter().map(|(id,_)| id.as_str()).collect::<Vec<_>>())
                .fetch_all(&mut *tx).await?;
            if updated.len() != stocks.len() {
                return Err(SplitError::Conflict("Rulon o‘zgargan. Tanlovni qayta oching"));
            }
            for (stock, old_revision) in paused {
                let (_, revision) = updated.iter().find(|(id, _)| id == &stock).ok_or(SplitError::StoreFailed)?;
                let saved = sqlx::query(
                    "UPDATE mini_preparation_split_starts SET revision=$3,cut_mode=NULLIF($4::text,'auto')
                     WHERE stock_id=$1 AND revision=$2 AND paused")
                    .bind(stock).bind(old_revision).bind(revision).bind(&mode).execute(&mut *tx).await?;
                if saved.rows_affected() != 1 {
                    return Err(SplitError::Conflict("Rulon pauzada emas"));
                }
            }
            tx.commit().await?;
            return Ok(json!({"ok":true}));
        }
        let selected = current.first().filter(|mode| current.iter().all(|m| m == *mode));
        let machines: Vec<_> = candidates.iter().filter(|(_,modes)| !modes.is_empty())
            .map(|(c,modes)| json!({"apparatus_id":c.assigned().apparatus_id,"name":c.name,"stage":c.stage,"modes":modes})).collect();
        let pin = pins.first().filter(|id| pins.iter().all(|p| p == *id));
        Ok(json!({"paused":!paused.is_empty(),"mode":selected,"options":options,"revisions":revisions,"machines":machines,"apparatus_id":pin}))
    }

    pub async fn snapshot(&self, owner: &str) -> Result<Value, SplitError> {
        self.read_snapshot(owner, false, None, "").await
    }

    #[cfg(test)]
    pub(crate) async fn preparation_snapshot(&self, owner: &str) -> Result<Value, SplitError> {
        self.read_snapshot(owner, true, None, "").await
    }

    async fn warehouses(
        tx: &mut Transaction<'_, Postgres>,
        owner: &str,
        warehouse_role: &str,
    ) -> Result<Vec<String>, SplitError> {
        let mut warehouses: Vec<String> = sqlx::query_scalar(
            "SELECT w.name FROM mini_warehouses w
            JOIN mini_warehouse_assignments a ON lower(a.warehouse_name)=lower(w.name)
            WHERE a.assignment_kind='warehouse' AND a.principal_role=$2
            AND a.principal_ref=$1 AND NOT w.is_group ORDER BY w.name FOR SHARE OF a,w",
        )
        .bind(owner)
        .bind(warehouse_role)
        .fetch_all(&mut **tx)
        .await?;
        warehouses.dedup();
        Ok(warehouses)
    }

    pub(crate) async fn preparation_live_scope(&self, owner: &str) -> Result<String, SplitError> {
        let mut tx = self.pool.begin().await?;
        match WorkerScope::load(&mut tx, owner).await? {
            WorkerScope::Metalayzer(scope) => Ok(scope.live_key(owner)),
            WorkerScope::Rezka(scope) => {
                let warehouses = Self::warehouses(&mut tx, &scope.master, "tayyorlov_masteri").await?;
                Ok(scope.live_key(owner, &warehouses))
            }
        }
    }

    pub(crate) async fn read_snapshot(&self, owner: &str, preparation: bool, limit: Option<i64>, warehouse: &str) -> Result<Value, SplitError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ")
            .execute(&mut *tx)
            .await?;
        let scope = if preparation {
            match WorkerScope::load(&mut tx, owner).await? {
                WorkerScope::Rezka(scope) => Some(scope),
                WorkerScope::Metalayzer(scope) => {
                    let snapshot = scope.snapshot(&mut tx, owner, limit, warehouse).await?;
                    tx.commit().await?;
                    return Ok(snapshot);
                }
            }
        } else { None };
        let (warehouse_owner, warehouse_role) = warehouse_scope(owner, scope.as_ref());
        let warehouses = Self::warehouses(&mut tx, warehouse_owner, warehouse_role).await?;
        let owner_role = inventory_role_code(&if preparation {
            PrincipalRole::TayyorlovIshchisi
        } else {
            PrincipalRole::HomashyoRezkachi
        });
        let history: Vec<Value>=sqlx::query_scalar("SELECT response_json || jsonb_build_object('created_at',created_at)
            FROM mini_current_raw_material_splits WHERE owner_ref=$1 AND owner_role=$2
            AND ($3::bigint IS NULL OR NOT is_partial)
            AND ($4='' OR lower(response_json->>'warehouse')=lower($4))
            ORDER BY created_at DESC,id DESC LIMIT CASE WHEN $3 IS NULL THEN 100 ELSE NULLIF($3,0) END")
            .bind(owner).bind(owner_role).bind(limit).bind(warehouse).fetch_all(&mut *tx).await?;
        let issues: Vec<Value> = if preparation {
            Vec::new()
        } else {
            sqlx::query_scalar(
                "SELECT response_json FROM mini_raw_material_split_issues
                WHERE owner_ref=$1 ORDER BY created_at DESC,id DESC LIMIT 100",
            )
            .bind(owner)
            .fetch_all(&mut *tx)
            .await?
        };
        let mut snapshot = json!({"warehouses":warehouses,"history":history,"issues":issues});
        if let Some(scope) = scope {
            snapshot["scope"] = json!(scope.live_key(owner, &warehouses));
            snapshot["apparatus"] = json!(scope.stage);
            snapshot["sequence_topic"] = json!(sequence::topic(&scope.master, &scope.assigned().apparatus_id));
            snapshot["apparatus_name"] = json!(scope.name);
            snapshot["apparatus_id"] = json!(scope.assigned().apparatus_id);
            snapshot["queue"] = Value::Array(scope.queue(&mut tx, Some(owner)).await?);
        }
        tx.commit().await?;
        Ok(snapshot)
    }
    pub async fn source(&self, owner: &str, barcode: &str) -> Result<Value, SplitError> {
        self.read_source(owner, barcode, false, None).await.map(|(source, _)| source)
    }

    pub(crate) async fn preparation_source(&self, worker: &str, barcode: &str) -> Result<(Value, Option<PreparationRezkaScope>), SplitError> {
        self.read_source(worker, barcode, true, None).await
    }

    pub(crate) async fn start(&self, actor: &Principal, input: &SplitStart) -> Result<Value, SplitError> {
        if actor.role != PrincipalRole::TayyorlovIshchisi {
            return Err(SplitError::Forbidden);
        }
        let (source, _) = self.read_source(&actor.ref_, &input.source_barcode, true, Some(input)).await?;
        Ok(json!({"stock_id": source["stock_id"], "started_at": source["started_at"]}))
    }

    async fn read_source(&self, owner: &str, barcode: &str, preparation: bool, start: Option<&SplitStart>) -> Result<(Value, Option<PreparationRezkaScope>), SplitError> {
        let mut tx = self.pool.begin().await?;
        let scope = if preparation {
            match WorkerScope::load(&mut tx,owner).await? {
                WorkerScope::Rezka(s)=>{
                    if start.is_some(){corrections::lock_machine(&mut tx,&s.master,&s.assigned().apparatus_id).await?;}
                    Some(s)
                }
                WorkerScope::Metalayzer(s)=>{
                    let row=s.start(&mut tx,owner,start.ok_or(SplitError::Forbidden)?).await?;
                    tx.commit().await?;
                    return Ok((row,None));
                }
            }
        } else { None };
        let (warehouse_owner, warehouse_role) = warehouse_scope(owner, scope.as_ref());
        let lock = if start.is_some() { "FOR UPDATE OF s" } else { "" };
        let mut source: Value = sqlx::query_scalar(&format!(
            "SELECT {SOURCE_JSON} FROM mini_raw_material_stock s {PACKED_ROLL}
            WHERE lower(s.barcode)=lower($2) AND {SCOPE} AND {SPLITTABLE} {lock}"
        ))
        .bind(warehouse_owner)
        .bind(barcode.trim())
        .bind(warehouse_role)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(SplitError::Forbidden)?;
        if let Some(scope) = &scope {
            scope.resolve_source(&mut tx, &mut source).await?;
            source["diameter_enabled"] = json!(scope.diameter_enabled);
            if scope.strict && scope.queue(&mut tx, None).await?.first()
                .is_none_or(|head| head["stock_id"] != source["stock_id"]) {
                if start.is_some() {
                    return Err(SplitError::Conflict("Avval navbat boshidagi rulonni tugating"));
                }
                source["queue_blocked"] = json!(true);
            }
            let stock = source["stock_id"].as_str().ok_or(SplitError::StoreFailed)?;
            let revision = source["revision"].as_str().ok_or(SplitError::StoreFailed)?;
            if let Some(input) = start {
                let mode = scope.validate_start(&source, input)?.name();
                let assigned: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mini_raw_material_assignments
                    WHERE lower(barcode)=lower($1))")
                    .bind(barcode.trim()).fetch_one(&mut *tx).await?;
                if assigned {
                    return Err(SplitError::Conflict("Rulon buyurtmaga biriktirilgan"));
                }
                start_clock(&mut tx, owner, &scope.master, input, Some(mode)).await?;
            }
            let active: Option<(String, Value, bool, Option<String>,bool)> = sqlx::query_as(
                "SELECT worker_id,to_jsonb(started_at),paused,cut_mode,cancel_checkpoint IS NOT NULL FROM mini_preparation_split_starts
                 WHERE stock_id=$1 AND revision=$2")
                .bind(stock).bind(revision).fetch_optional(&mut *tx).await?;
            if let Some((worker, started_at, paused, mode,can_cancel)) = active {
                source["can_cancel_start"]=json!(can_cancel);
                if worker != owner {
                    return Err(SplitError::Conflict("Bu rulonni boshqa ishchi boshlagan"));
                }
                if start.is_some() && paused {
                    return Err(SplitError::Conflict("Ishni davom ettiring"));
                }
                source["active_cut"] = json!(mode);
                if let Some(input) = start {
                    scope.validate_start(&source, input)?;
                }
                source["paused"] = json!(paused);
                source["started_at"] = started_at;
            }

        }
        tx.commit().await?;
        Ok((source, scope))
    }
    pub async fn saved(&self, actor: &Principal, id: &str) -> Result<Value, SplitError> {
        sqlx::query_scalar(
            "SELECT response_json FROM mini_current_raw_material_splits
             WHERE owner_ref=$1 AND owner_role=$2 AND id=$3",
        )
        .bind(&actor.ref_)
        .bind(inventory_role_code(&actor.role))
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(SplitError::Forbidden)
    }
    pub async fn split(&self, actor: &Principal, input: SplitCreate) -> Result<Value, SplitError> {
        if !matches!(actor.role, PrincipalRole::HomashyoRezkachi | PrincipalRole::TayyorlovIshchisi) {
            return Err(SplitError::Forbidden);
        }
        if actor.role == PrincipalRole::TayyorlovIshchisi && input.issue_id.is_some() {
            return Err(SplitError::Forbidden);
        }
        if actor.role != PrincipalRole::TayyorlovIshchisi && input.detach {
            return Err(SplitError::Forbidden);
        }
        let owner_role = inventory_role_code(&actor.role);
        let request = json!(&input);
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET LOCAL lock_timeout='5s'")
            .execute(&mut *tx)
            .await?;
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
            .bind(format!(
                "raw-material-split:{}:{}",
                actor.ref_, input.request_id
            ))
            .execute(&mut *tx)
            .await?;
        if let Some(row)=sqlx::query("SELECT request_json,response_json FROM mini_raw_material_splits
            WHERE owner_ref=$1 AND owner_role=$2 AND request_id=$3")
            .bind(&actor.ref_).bind(owner_role).bind(&input.request_id).fetch_optional(&mut *tx).await? {
            if row.try_get::<Value,_>("request_json")? != request {
                return Err(SplitError::Conflict("So‘rov raqami boshqa operatsiyada ishlatilgan"));
            }
            return Ok(row.try_get("response_json")?);
        }
        let scope = if actor.role == PrincipalRole::TayyorlovIshchisi {
            Some(PreparationRezkaScope::load(&mut tx, &actor.ref_).await?)
        } else {
            None
        };
        let (warehouse_owner, warehouse_role) = warehouse_scope(&actor.ref_, scope.as_ref());
        // Legacy saved commands remain replayable, but every new operation must
        // carry measured gross/core weights and an explicitly entered waste.
        let issue: Option<(SplitIssueCreate, Value)> = if let Some(issue_id) = &input.issue_id {
            let row = sqlx::query("SELECT request_json,response_json FROM mini_raw_material_split_issues WHERE id=$1 AND owner_ref=$2")
                .bind(issue_id).bind(&actor.ref_).fetch_optional(&mut *tx).await?
                .ok_or(SplitError::Forbidden)?;
            Some((
                serde_json::from_value(row.try_get("request_json")?)
                    .map_err(|_| SplitError::StoreFailed)?,
                row.try_get("response_json")?,
            ))
        } else {
            None
        };
        let (source_kg, waste, quantities) = match &issue {
            Some((report, _)) => input.validate_recorded_issue(report)?,
            None => input.validate()?,
        };
        let output_kg = quantities.iter().map(|o| o.kg).sum::<i64>();
        let consumed_kg = if input.detach { output_kg } else { source_kg };
        let difference = consumed_kg as i128 - output_kg as i128 - waste as i128;
        input.validate_diameters(scope.as_ref().is_some_and(|s| s.diameter_enabled))?;
        let mut remainder = None;
        // Lock before testing availability so concurrent consumers see the latest committed state.
        let row = sqlx::query(&format!(
            "SELECT {SOURCE_JSON} AS source,s.id,s.warehouse,s.source_receipt_id,s.payload_json
            FROM mini_raw_material_stock s WHERE lower(s.barcode)=lower($1) FOR UPDATE OF s"
        ))
        .bind(input.source_barcode.trim())
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(SplitError::Forbidden)?;
        let mut source: Value = row.try_get("source")?;
        let parent: &str = row.try_get("id")?;
        let warehouse: &str = row.try_get("warehouse")?;
        let authorized: Option<String> = sqlx::query_scalar(
            "SELECT w.name FROM mini_warehouses w
            JOIN mini_warehouse_assignments a ON lower(a.warehouse_name)=lower(w.name)
            WHERE a.assignment_kind='warehouse' AND a.principal_role=$3
            AND a.principal_ref=$1 AND lower(w.name)=lower($2) AND NOT w.is_group FOR SHARE OF w,a",
        )
        .bind(warehouse_owner)
        .bind(warehouse)
        .bind(warehouse_role)
        .fetch_optional(&mut *tx)
        .await?;
        if authorized.is_none() {
            return Err(SplitError::Forbidden);
        }
        let (paddon_id, paddon_code): (Option<String>, Option<String>) = sqlx::query_as(&format!(
            "SELECT packed.id,packed.code FROM mini_raw_material_stock s {PACKED_ROLL}
             WHERE s.id=$1 AND {SPLITTABLE}"
        ))
        .bind(parent)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(SplitError::Conflict(
            "Rulon band, ko‘chirilmoqda yoki allaqachon ishlatilgan",
        ))?;
        let recovered_layout = if let Some(scope) = &scope {
            scope.resolve_source(&mut tx, &mut source).await?
        } else {
            false
        };
        // Assignment and stock consumers all lock the source stock first. Keep
        // the preparation commitment while replacing its physical roll.
        let assignment = sqlx::query("SELECT order_id,apparatus,canonical_apparatus_id,item_group,payload_json
            FROM mini_raw_material_assignments WHERE lower(barcode)=lower($1) FOR UPDATE")
            .bind(&input.source_barcode).fetch_optional(&mut *tx).await?;
        let layout = match &scope { Some(s) => s.layout(&source)?, None => guided_roll(&source)? };
        let guide = if let Some(layout) = &layout {
            let scope = scope.as_ref().ok_or(SplitError::Forbidden)?;
            let suggestion = scope.choices(&source, layout)?.into_iter().next()
                .ok_or(SplitError::Forbidden)?;
            if input.guided_apparatus_id.as_deref() != Some(suggestion.apparatus_id) {
                return Err(SplitError::Conflict("Tasdiqlangan kesimni mos apparatda qayta skanerlang"));
            }
            if issue.is_some() || (!input.detach && waste == 0 && quantity(&suggestion.trim_mm, true)? > 0) {
                return Err(SplitError::Invalid("Qirqimning haqiqiy vaznini kiriting va vazn hisobini tekshiring"));
            }
            let source_metres = quantity(source["length_m"].as_str().unwrap_or(""), false)?;
            if input.outputs.len() != suggestion.outputs.len() || !input.outputs.iter()
                .zip(&quantities)
                .zip(&suggestion.outputs)
                .all(|((input, actual), expected)| {
                    input.order_id.as_deref() == expected.order_id
                        && quantity(&expected.width_mm, false).ok() == Some(actual.width_mm)
                        && actual.length_m.is_some_and(|m| m <= source_metres)
                })
            {
                return Err(SplitError::Invalid("Chiqish rulonlari tasdiqlangan kesimga mos emas"));
            }
            if assignment.is_some() {
                return Err(SplitError::Conflict("Rulon buyurtmaga biriktirilgan. Avval biriktirishni tekshiring"));
            }
            remainder = input.remainder(source_kg, source_metres, &quantities)?;
            Some(suggestion)
        } else {
            if scope.is_some() || input.guided_apparatus_id.is_some() {
                return Err(SplitError::Conflict("Rulonda tasdiqlangan Rezka bichimi yo‘q"));
            }
            validate_cut_orders(&source, &input)?;
            None
        };
        if source["revision"].as_str() != Some(input.expected_revision.as_str()) {
            return Err(SplitError::Conflict(
                "Rulon ma’lumotlari o‘zgargan. Qayta skanerlang",
            ));
        }
        for (field, expected) in [
            ("kg", &input.expected_kg),
            ("width_mm", &input.expected_width_mm),
            ("micron", &input.expected_micron),
        ] {
            if quantity(source[field].as_str().unwrap_or(""), false)? != quantity(expected, false)?
            {
                return Err(SplitError::Conflict(
                    "Rulon ma’lumotlari o‘zgargan. Qayta skanerlang",
                ));
            }
        }
        // Closing the clock and consuming the roll succeed or roll back together.
        let timing: Option<Value> = if let Some(cut) = &guide {
            let timing = sqlx::query_scalar(
                "DELETE FROM mini_preparation_split_starts
                 WHERE stock_id=$1 AND revision=$2 AND worker_id=$3 AND apparatus_id=$4 AND NOT paused
                   AND (cut_mode IS NULL OR cut_mode=$5)
                 RETURNING jsonb_build_object('started_at',started_at,'finished_at',statement_timestamp(),
                     'duration_seconds',greatest(0,floor(extract(epoch FROM statement_timestamp()-started_at))::bigint))")
                .bind(parent).bind(&input.expected_revision).bind(&actor.ref_).bind(cut.apparatus_id).bind(cut.mode.name())
                .fetch_optional(&mut *tx).await?
                .ok_or(SplitError::Conflict("Avval ushbu rulonda ishni boshlang"))?;
            Some(timing)
        } else {
            None
        };
        let id = data_encoding::HEXLOWER.encode(&rand::random::<[u8; 16]>());
        if let (Some(paddon_id), Some(paddon_code)) =
            (paddon_id.as_deref(), paddon_code.as_deref())
        {
            issue_prepared_roll_for_split(
                &mut tx,
                actor,
                (paddon_id, paddon_code),
                &source,
                source_kg,
                &id,
            )
            .await
            .map_err(|error| match error {
                PreparationError::Conflict(message) => SplitError::Conflict(message),
                _ => SplitError::StoreFailed,
            })?;
        }
        let code = source["item_code"]
            .as_str()
            .ok_or(SplitError::StoreFailed)?;
        let name = source["item_name"]
            .as_str()
            .ok_or(SplitError::StoreFailed)?;
        let micron = source["micron"].as_str().ok_or(SplitError::StoreFailed)?;
        let receipt: String = row.try_get("source_receipt_id")?;
        let owner: Value=sqlx::query_scalar("SELECT jsonb_build_object('role',owner_role,'ref',owner_ref,'name',owner_display_name)
            FROM mini_raw_material_events WHERE lower(barcode)=lower($1) AND owner_ref<>'' ORDER BY id DESC LIMIT 1")
            .bind(&input.source_barcode).fetch_optional(&mut *tx).await?.unwrap_or(json!({}));
        let mut parent_update = json!({"raw_material_split_id":id});
        if recovered_layout {
            parent_update["guided_roll"] = source["guided_roll"].clone();
        }
        if let Some((kg, length)) = remainder {
            if let Some(layout) = &layout && layout.lanes.iter().any(|l| l.astatka.is_some()) {
                let feed = quantity(source["length_m"].as_str().ok_or(SplitError::StoreFailed)?, false)? - length;
                parent_update["guided_roll"] = json!(layout.clone().segment(feed, length)?);
            }
            let revision: String = sqlx::query_scalar(
                "UPDATE mini_raw_material_stock SET qty=$3::text::numeric,length_m=$4::text::numeric,
                 payload_json=payload_json || $2::jsonb || jsonb_build_object('length_m',$4::text,'net_qty',$3::text,
                    'gross_qty',trim_scale($3::text::numeric+coalesce(nullif(payload_json->>'tare_kg','')::numeric,0))::text),
                 updated_at=clock_timestamp() WHERE id=$1 RETURNING extract(epoch FROM updated_at)::text")
                .bind(parent).bind(parent_update).bind(decimal_text(kg)).bind(decimal_text(length))
                .fetch_one(&mut *tx).await?;
            sqlx::query("INSERT INTO mini_preparation_split_starts
                (stock_id,revision,worker_id,apparatus_id,paused,started_at,cut_mode)
                VALUES ($1,$2,$3,$4,true,$5::text::timestamptz,$6)")
                .bind(parent).bind(revision).bind(&actor.ref_).bind(&input.guided_apparatus_id)
                .bind(timing.as_ref().and_then(|v| v["started_at"].as_str()))
                .bind(guide.as_ref().map(|c| c.mode.name()))
                .execute(&mut *tx).await?;
        } else {
            sqlx::query("UPDATE mini_raw_material_stock SET qty=0,status='consumed',
                payload_json=payload_json || $2::jsonb,updated_at=now() WHERE id=$1")
                .bind(parent).bind(parent_update).execute(&mut *tx).await?;
        }
        let epcs = GscaleEpcGenerator::new();
        let mut outputs = Vec::new();
        for (index, (line, requested)) in quantities.iter().zip(&input.outputs).enumerate() {
            let kg = line.kg;
            let width = decimal_text(line.width_mm);
            let barcode = epcs.next_epc();
            let stock_id = format!("raw:{}", barcode.to_lowercase());
            let length_m = line.length_m.map(decimal_text);
            let mut output_map = serde_json::Map::new();
            output_map.insert("stock_id".into(), json!(stock_id));
            output_map.insert("barcode".into(), json!(barcode));
            output_map.insert("warehouse".into(), json!(warehouse));
            output_map.insert("item_code".into(), json!(code));
            output_map.insert("kg".into(), json!(decimal_text(kg)));
            output_map.insert("width_mm".into(), json!(width));
            output_map.insert("micron".into(), json!(micron));
            output_map.insert("gross_kg".into(), json!(decimal_text(line.gross_kg)));
            output_map.insert("bobina_kg".into(), json!(decimal_text(line.bobina_kg)));
            if let Some(ref lm) = length_m {
                output_map.insert("length_m".into(), json!(lm));
            }
            if let Some(order_id) = &requested.order_id {
                if assignment.as_ref().is_some_and(|a| a.get::<String,_>("order_id") != *order_id) {
                    return Err(SplitError::Conflict("Asl rulon boshqa buyurtmaga biriktirilgan"));
                }
                output_map.insert("order_id".into(), json!(order_id));
            }
            if let Some(mm) = &requested.diameter_mm {
                output_map.insert("diameter_mm".into(), json!(mm));
            }

            let mut payload = json!({"source":"raw_material_split","cutting_order_id":requested.order_id,"parent_stock_id":parent,"split_id":id,"initial_kg":decimal_text(kg),
                "gross_qty":decimal_text(line.gross_kg),"net_qty":decimal_text(kg),"tare_kg":decimal_text(line.bobina_kg),"tare_enabled":true,"length_m":length_m});
            if let Some(mm) = &requested.diameter_mm {
                payload["diameter_mm"] = json!(mm);
            }
            if let (Some(layout), Some(guide)) = (&layout, &guide) {
                let lanes = guide.outputs[index].lanes;
                let child = layout.child(lanes).segment(0, line.length_m.ok_or(SplitError::StoreFailed)?)?;
                output_map.insert("lanes".into(), json!(child.lanes));
                if let Some(actual) = child.actual_astatka() {
                    output_map.insert("astatka".into(), actual.clone());
                    payload["astatka"] = actual;
                }
                payload["guided_roll"] = json!(child);
                payload["source_cut_mode"] = json!(guide.mode);
                if lanes.len() > 1 {
                    payload["requires_rezka"] = json!(true);
                }
            }
            let output_name = split_output_name(name, &width, micron, output_map.get("lanes"));
            output_map.insert("item_name".into(), json!(output_name));
            sqlx::query("INSERT INTO mini_raw_material_stock
                (id,warehouse,item_code,item_name,barcode,qty,width_mm,micron,length_m,uom,status,source_receipt_id,payload_json)
                VALUES ($1,$2,$3,$4,$5,$6::text::numeric,$7::text::numeric,$8::text::numeric,$9::text::numeric,'kg','available',$10,$11)")
                .bind(&stock_id).bind(warehouse).bind(code).bind(&output_name).bind(&barcode)
                .bind(decimal_text(kg)).bind(&width).bind(micron).bind(length_m.as_deref()).bind(&receipt)
                .bind(payload)
                .execute(&mut *tx).await?;
            outputs.push(Value::Object(output_map));
        }
        if let Some(assignment) = &assignment {
            for output in &outputs {
                let mut payload: Value = assignment.try_get("payload_json")?;
                payload["barcode"] = output["barcode"].clone();
                payload["item_name"] = output["item_name"].clone();
                payload["parent_barcode"] = json!(input.source_barcode);
                payload["split_id"] = json!(id);
                sqlx::query("INSERT INTO mini_raw_material_assignments
                    (barcode,order_id,apparatus,canonical_apparatus_id,item_code,item_group,payload_json)
                    VALUES($1,$2,$3,$4,$5,$6,$7)")
                    .bind(output["barcode"].as_str())
                    .bind(assignment.try_get::<String,_>("order_id")?)
                    .bind(assignment.try_get::<String,_>("apparatus")?)
                    .bind(assignment.try_get::<String,_>("canonical_apparatus_id")?)
                    .bind(code).bind(assignment.try_get::<String,_>("item_group")?)
                    .bind(payload).execute(&mut *tx).await?;
            }
            sqlx::query("DELETE FROM mini_raw_material_assignments WHERE lower(barcode)=lower($1)")
                .bind(&input.source_barcode).execute(&mut *tx).await?;
        }
        let mut result = json!({"id":id,"warehouse":warehouse,"source":source,"source_kg":decimal_text(consumed_kg),
            "output_kg":decimal_text(output_kg),"waste_kg":decimal_text(waste),"outputs":outputs,
            "order_id":assignment.as_ref().map(|a| a.get::<String,_>("order_id")),
            "apparatus":guide.as_ref().map(|cut| cut.apparatus_id.to_owned())
                .or_else(|| assignment.as_ref().map(|a| a.get::<String,_>("canonical_apparatus_id"))),
            "issue_id":input.issue_id,"issue_note":issue.as_ref().map(|(_, saved)| &saved["note"]),
            "difference_kg":split_issue_decimal(difference),"source_paddon_code":paddon_code});
        if let Some((kg, length)) = remainder {
            result["remaining_kg"] = json!(decimal_text(kg));
            result["remaining_length_m"] = json!(decimal_text(length));
        }
        if let Some(cut) = &guide {
            result["cut_mode"] = json!(cut.mode);
            result["cut_positions_mm"] = json!(cut.cut_positions_mm);
            result["trim_mm"] = json!(cut.trim_mm);
            result["stage"] = json!(cut.stage);
        }
        if let Some(Value::Object(fields)) = timing {
            result.as_object_mut().ok_or(SplitError::StoreFailed)?.extend(fields);
        }
        sqlx::query("INSERT INTO mini_raw_material_splits
            (id,owner_ref,request_id,parent_stock_id,source_kg,output_kg,waste_kg,request_json,response_json,issue_id,difference_kg,owner_role,is_partial)
            VALUES($1,$2,$3,$4,$5::text::numeric,$6::text::numeric,$7::text::numeric,$8,$9,$10,$11::text::numeric,$12,$13)")
            .bind(&id).bind(&actor.ref_).bind(&input.request_id).bind(parent).bind(decimal_text(consumed_kg))
            .bind(decimal_text(output_kg)).bind(decimal_text(waste)).bind(request).bind(&result)
            .bind(&input.issue_id).bind(split_issue_decimal(difference)).bind(owner_role).bind(input.detach).execute(&mut *tx).await?;
        for (line, output) in quantities.iter().zip(outputs.iter()) {
            sqlx::query(
                "INSERT INTO mini_raw_material_split_outputs(split_id,stock_id,kg,width_mm,gross_kg,bobina_kg,length_m,diameter_mm)
                VALUES($1,$2,$3::text::numeric,$4::text::numeric,$5::text::numeric,$6::text::numeric,$7::text::numeric,$8::text::numeric)",
            )
            .bind(&id)
            .bind(output["stock_id"].as_str())
            .bind(output["kg"].as_str())
            .bind(output["width_mm"].as_str())
            .bind(output["gross_kg"].as_str())
            .bind(output["bobina_kg"].as_str())
            .bind(line.length_m.map(decimal_text))
            .bind(output["diameter_mm"].as_str())
            .execute(&mut *tx)
            .await?;
        }
        for (entry, consumed) in
            std::iter::once((&source, true)).chain(outputs.iter().map(|o| (o, false)))
        {
            let barcode = entry["barcode"].as_str().ok_or(SplitError::StoreFailed)?;
            let delta = if consumed {
                format!("-{}", decimal_text(consumed_kg))
            } else {
                entry["kg"].as_str().unwrap().to_string()
            };
            let order_id = entry.get("order_id").unwrap_or(&result["order_id"]).as_str();
            sqlx::query("INSERT INTO mini_raw_material_events
                (event_id,idempotency_key,event_type,warehouse,barcode,item_code,item_name,qty_delta,
                stock_status_before,stock_status_after,actor_role,actor_ref,actor_display_name,
                owner_role,owner_ref,owner_display_name,source_type,source_id,source_line_ref,correlation_id,payload_json)
                VALUES($1,$1,$2,$3,$4,$5,$6,$7::text::numeric,$8,$9,$10,$11,$12,
                $13,$14,$15,'raw_material_split',$16,$4,$16,$17)")
                .bind(format!("raw-split:{id}:{barcode}"))
                .bind(if consumed {"split_consumed"} else {"split_produced"})
                .bind(warehouse).bind(barcode).bind(code).bind(entry["item_name"].as_str()).bind(delta)
                .bind(if consumed {Some("available")} else {None}).bind(if consumed && !input.detach {"consumed"} else {"available"})
                .bind(inventory_role_code(&actor.role)).bind(&actor.ref_).bind(&actor.display_name)
                .bind(owner["role"].as_str().unwrap_or("")).bind(owner["ref"].as_str().unwrap_or(""))
                .bind(owner["name"].as_str().unwrap_or("")).bind(&id)
                .bind(json!({"split_id":id,"parent_stock_id":parent,"waste_kg":decimal_text(waste),
                    "source_paddon_code":result["source_paddon_code"],"partial":input.detach,
                    "order_id":order_id,"apparatus":result["apparatus"],"astatka":entry["astatka"],
                    "issue_id":input.issue_id,"difference_kg":split_issue_decimal(difference),
                    "gross_qty":entry["gross_kg"],"net_qty":entry["kg"],"tare_kg":entry["bobina_kg"],
                    "width_mm":entry["width_mm"],"micron":entry["micron"]}))
                .execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(result)
    }

    pub async fn report_issue(
        &self,
        actor: &Principal,
        input: SplitIssueCreate,
    ) -> Result<Value, SplitError> {
        if actor.role != crate::core::auth::models::PrincipalRole::HomashyoRezkachi {
            return Err(SplitError::Forbidden);
        }
        let balance = input.validate()?;
        let command = &input.command;
        let request = json!(&input);
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET LOCAL lock_timeout='5s'")
            .execute(&mut *tx)
            .await?;
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
            .bind(format!(
                "raw-split-issue:{}:{}",
                actor.ref_, command.request_id
            ))
            .execute(&mut *tx)
            .await?;
        if let Some(row) = sqlx::query("SELECT request_json,response_json FROM mini_raw_material_split_issues WHERE owner_ref=$1 AND request_id=$2")
            .bind(&actor.ref_).bind(&command.request_id).fetch_optional(&mut *tx).await? {
            if row.try_get::<Value,_>("request_json")? != request {
                return Err(SplitError::Conflict("So‘rov raqami boshqa muammoga ishlatilgan"));
            }
            return Ok(row.try_get("response_json")?);
        }
        let source: Value = sqlx::query_scalar(&format!(
            "SELECT {SOURCE_JSON} FROM mini_raw_material_stock s {PACKED_ROLL}
            WHERE lower(s.barcode)=lower($2) AND {SCOPE} AND {SPLITTABLE} FOR SHARE OF s"
        ))
        .bind(&actor.ref_)
        .bind(command.source_barcode.trim())
        .bind("homashyo_rezkachi")
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(SplitError::Forbidden)?;
        if guided_roll(&source)?.is_some() || command.guided_apparatus_id.is_some() {
            return Err(SplitError::Invalid("Rezka bichimi uchun vaznlar teng bo‘lishi kerak"));
        }
        validate_cut_orders(&source, command)?;
        if source["revision"].as_str() != Some(command.expected_revision.as_str()) {
            return Err(SplitError::Conflict(
                "Rulon ma’lumotlari o‘zgargan. Qayta skanerlang",
            ));
        }
        for (field, expected) in [
            ("kg", &command.expected_kg),
            ("width_mm", &command.expected_width_mm),
            ("micron", &command.expected_micron),
        ] {
            if quantity(source[field].as_str().unwrap_or(""), false)? != quantity(expected, false)?
            {
                return Err(SplitError::Conflict(
                    "Asl rulon ma’lumotlari mos kelmadi. Qayta skanerlang",
                ));
            }
        }
        let id = format!("raw-issue:{:032x}", rand::random::<u128>());
        let created_at: String = sqlx::query_scalar("SELECT to_jsonb(now()) #>> '{}'")
            .fetch_one(&mut *tx)
            .await?;
        let result = json!({"id":id,"request_id":command.request_id,"source":source,"outputs":command.outputs,
            "source_kg":decimal_text(balance.source),"output_kg":split_issue_decimal(balance.output),
            "entered_waste_kg":command.waste_kg,"waste_kg":balance.waste.map(decimal_text),
            "difference_kg":balance.difference.map(split_issue_decimal),"kind":balance.kind,
            "note":input.note.trim(),"actor_ref":actor.ref_,"actor_name":actor.display_name,"created_at":created_at});
        sqlx::query("INSERT INTO mini_raw_material_split_issues
            (id,owner_ref,request_id,parent_stock_id,source_kg,output_kg,waste_kg,difference_kg,note,request_json,response_json)
            VALUES($1,$2,$3,$4,$5::text::numeric,$6::text::numeric,$7::text::numeric,$8::text::numeric,$9,$10,$11)")
            .bind(&id).bind(&actor.ref_).bind(&command.request_id).bind(source["stock_id"].as_str().ok_or(SplitError::StoreFailed)?)
            .bind(decimal_text(balance.source)).bind(split_issue_decimal(balance.output))
            .bind(balance.waste.map(decimal_text)).bind(balance.difference.map(split_issue_decimal))
            .bind(input.note.trim()).bind(request).bind(&result).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(result)
    }
}

fn warehouse_scope<'a>(owner: &'a str, scope: Option<&'a PreparationRezkaScope>) -> (&'a str, &'static str) {
    match scope {
        Some(scope) => (&scope.master, "tayyorlov_masteri"),
        None => (owner, "homashyo_rezkachi"),
    }
}

#[cfg(test)]
mod preparation_rezka_tests {
    use super::*;

    #[test]
    fn worker_queue_and_rezka_preserve_interleaved_lane_positions() {
        let settings = json!({"rezka_apparatus_enabled":true,"rezka_setup":{
            "large":{"max_width_mm":2500},"small":{"max_width_mm":1600}
        }});
        let setup = configured_rezka(&settings).unwrap();
        let machines = machines::machines(&settings, &setup);
        let large = PreparationRezkaScope::for_machine("m", &setup, &machines[0], true);
        let mut source = json!({"width_mm":"2400","length_m":"5000","stock_id":"s","revision":"1"});
        let plan = serde_json::from_value(json!({
            "material_id":"film","material_name":"Film","micron":20,
            "parent_metres":5000,"width_mm":2400,"extra_width_mm":0,
            "orders":[{"order_id":"zakaz-a","code":"A","title":"A","lanes":2,"width_mm":750,"metres":9000},
                      {"order_id":"zakaz-b","code":"B","title":"B","lanes":1,"width_mm":900,"metres":5000}],
            "variants":[{"order_id":"zakaz-a","lanes":1,"lane_index":1,"width_mm":750,"metres_per_lane":1000}],
            "lane_order":["zakaz-a","zakaz-b","zakaz-a"]
        })).unwrap();
        large.restore_layout(&mut source, Some(plan), None).unwrap();
        let row = large.queue_item(source.clone()).unwrap();
        let lanes = row["lanes"].as_array().unwrap();
        assert_eq!(lanes.iter().map(|l| l["code"].as_str().unwrap()).collect::<Vec<_>>(), ["A","B","A"]);
        assert!(lanes[0]["astatka"].is_null());
        assert_eq!(lanes[2]["astatka"]["metres"], "1000.000000");
        let roll = large.layout(&source).unwrap().unwrap();
        let cut = roll.cut("2400").unwrap().unwrap();
        assert_eq!(cut.cut_positions_mm, ["750.000000", "1650.000000"]);
        assert_eq!(cut.outputs[1].order_id, Some("zakaz-b"));
    }

    #[test]
    fn astatka_follows_the_physical_feed_and_posts_only_on_finished_lanes() {
        let settings = json!({"rezka_apparatus_enabled":true,"rezka_setup":{
            "large":{"max_width_mm":2500},"small":{"max_width_mm":1600}
        }});
        let setup = configured_rezka(&settings).unwrap();
        let machines = machines::machines(&settings,&setup);
        let large = PreparationRezkaScope::for_machine("m",&setup,&machines[0],true);
        let small = PreparationRezkaScope::for_machine("m",&setup,&machines[1],true);
        let mut source = json!({"width_mm":"2400","length_m":"10000","stock_id":"s","revision":"1"});
        let plan = serde_json::from_value(json!({
            "material_id":"film","material_name":"Film","micron":20,
            "parent_metres":10000,"width_mm":2400,"extra_width_mm":0,
            "orders":[{"order_id":"zakaz-a","code":"A","title":"Asal","lanes":2,"width_mm":600,"metres":10000},
                      {"order_id":"zakaz-b","code":"B","title":"Oymomo","lanes":2,"width_mm":600,"metres":20000}],
            "variants":[{"order_id":"zakaz-a","lanes":2,"width_mm":600,"metres_per_lane":5000}]
        })).unwrap();
        large.restore_layout(&mut source, Some(plan), None).unwrap();
        let queued = large.queue_item(source.clone()).unwrap();
        assert_eq!(queued["lanes"][0]["astatka"]["metres"],"5000.000000");
        assert!(small.queue_item(source.clone()).is_none());
        let root = large.layout(&source).unwrap().unwrap();
        let m = 1_000_000;
        let before = root.clone().segment(0,4000*m).unwrap();
        assert!(before.lanes[0].astatka.is_none());
        let rest = root.segment(4000*m,6000*m).unwrap();
        let halves = rest.cut("2400").unwrap().unwrap();
        let left = rest.child(halves.outputs[0].lanes).segment(0,3000*m).unwrap();
        assert!(left.actual_astatka().is_none());
        let child = json!({"width_mm":"1200","length_m":"3000","guided_roll":left});
        let row = small.queue_item(child).unwrap();
        assert_eq!(row["lanes"][0]["astatka"]["after_m"],"1000.000000");
        let cut = left.cut("1200").unwrap().unwrap();
        let first = left.child(cut.outputs[0].lanes).segment(0,2500*m).unwrap();
        assert_eq!(first.actual_astatka().unwrap(),json!({
            "code":"A","order_id":"zakaz-a","metres":"1500.000000"
        }));
        let last = rest.segment(3000*m,3000*m).unwrap();
        let direct = last.direct("2400").unwrap().unwrap();
        for (i,o) in direct.outputs.iter().enumerate() {
            let output = last.child(o.lanes);
            if i < 2 {
                assert_eq!(output.actual_astatka().unwrap()["metres"], "3000.000000");
            } else {
                assert!(output.actual_astatka().is_none());
            }
        }
    }

    #[test]
    fn same_stage_machines_share_matching_rolls_but_respect_width_and_pin() {
        let settings = json!({"rezka_apparatus_enabled":true,"rezka_setup":{
            "large":{"max_width_mm":2500},"small":{"max_width_mm":1600}
        }});
        let setup = configured_rezka(&settings).unwrap();
        let mut small = machines::machines(&settings,&setup).remove(1);
        let first = PreparationRezkaScope::for_machine("m",&setup,&small,true);
        small.apparatus_id = "second".into();
        small.max_width_mm = 1200;
        let second = PreparationRezkaScope::for_machine("m",&setup,&small,true);
        let mut source = json!({"width_mm":"1200","length_m":"600","stock_id":"s","revision":"1",
            "guided_roll":{"setup":setup,"max_trim_mm":"100",
            "lanes":[{"width_mm":"600","order_id":"1","code":"A"},{"width_mm":"600","order_id":"2","code":"B"}]}});
        assert_ne!(first.live_key("w",&[]),second.live_key("w",&[]));
        assert!(first.queue_item(source.clone()).is_some());
        assert!(second.queue_item(source.clone()).is_some());
        source["width_mm"]=json!("1300");
        assert!(first.queue_item(source.clone()).is_some());
        assert!(second.queue_item(source.clone()).is_none());
        source["width_mm"]=json!("1200");
        let large = machines::machines(&settings, &setup).remove(0);
        assert!(PreparationRezkaScope::for_machine("m",&setup,&large,true).queue_item(source.clone()).is_none());
        assert!(PreparationRezkaScope::for_machine("m",&setup,&large,false).queue_item(source.clone()).is_some());
        source["rezka_machine_id"]=json!("second");
        assert!(first.queue_item(source.clone()).is_none());
        let start = SplitStart {stock_id:"s".into(),source_barcode:"b".into(),expected_revision:"1".into(),resume:false,
            guided_apparatus_id:"second".into(),cut_mode:Some(guided::CutMode::Small)};
        assert!(first.validate_start(&source,&start).is_err());
        assert!(second.validate_start(&source,&start).is_ok());
    }

    #[test]
    fn preparation_rezka_mix_preserves_five_frames_and_locks_the_plan() {
        let mut scope = PreparationRezkaScope {
            strict: false,
            master: "master".into(),
            stage: "large".into(),
            diameter_enabled: false, name: String::new(), small_available: true,
            setup: configured_rezka(&json!({"rezka_apparatus_enabled":true,"rezka_setup":{
                "large":{"max_width_mm":2500},"small":{"max_width_mm":1600}
            }})).unwrap(),
        };
        let mut source = json!({"width_mm":"2000","length_m":"600","stock_id":"stock","revision":"1",
            "guided_roll":{"setup":scope.setup,"max_trim_mm":"0",
            "lanes":(0..5).map(|i| json!({"width_mm":"400","order_id":i.to_string(),"code":"A"})).collect::<Vec<_>>()}});
        let layout = guided_roll(&source).unwrap().unwrap();
        let cuts = scope.choices(&source, &layout).unwrap();
        assert_eq!(cuts.len(), 2);
        assert_eq!(cuts[0].outputs.iter().map(|o| o.lanes.len()).collect::<Vec<_>>(), [2,3]);
        assert_eq!(cuts[1].outputs.iter().map(|o| o.order_id.unwrap()).collect::<Vec<_>>(), ["0","1","2","3","4"]);
        let mut start = SplitStart {
            cut_mode: Some(guided::CutMode::Direct), resume: false,
            stock_id:"stock".into(),source_barcode:"qr".into(),expected_revision:"1".into(),
            guided_apparatus_id:scope.setup.large.apparatus_id.clone(),
        };
        scope.validate_start(&source, &start).unwrap();
        source["rezka_plan"] = json!("halves");
        assert!(scope.validate_start(&source, &start).is_err());
        let machine = scope.assigned().apparatus_id.clone();
        let mut remainder = source.clone();
        remainder["active_cut"] = json!("halves");
        assert_eq!(scope.plan_modes(&remainder, Some(&machine)).unwrap(), ["halves", "direct"]);
        assert!(scope.plan_modes(&remainder, Some("another")).unwrap().is_empty());
        assert_eq!(scope.choices(&remainder, &layout).unwrap().len(), 1);
        remainder["active_cut"] = json!("direct");
        remainder["rezka_plan"] = json!("direct");
        remainder["revision"] = json!("2");
        let mut resume = start.clone();
        resume.resume = true;
        assert!(scope.validate_start(&remainder, &resume).is_err());
        resume.expected_revision = "2".into();
        assert_eq!(scope.validate_start(&remainder, &resume).unwrap(), guided::CutMode::Direct);
        resume.cut_mode = Some(guided::CutMode::Halves);
        assert!(scope.validate_start(&remainder, &resume).is_err());
        source["rezka_plan"] = Value::Null;
        source["active_cut"] = json!("direct");
        start.cut_mode = Some(guided::CutMode::Halves);
        assert!(scope.validate_start(&source, &start).is_err());
        let mut child = json!({"guided_roll":layout.child(cuts[0].outputs[1].lanes),"width_mm":"1200","length_m":"600"});
        let layout = guided_roll(&child).unwrap().unwrap();
        assert_eq!(scope.choices(&child,&layout).unwrap()[0].outputs.len(), 3);
        assert!(scope.queue_item(child.clone()).is_none());
        child["rezka_plan"] = json!("direct");
        assert!(scope.queue_item(child.clone()).is_some());
        scope.stage = "small".into();
        assert!(scope.queue_item(child.clone()).is_none());
        child["rezka_plan"] = json!("small");
        assert!(scope.queue_item(child.clone()).is_some());
        scope.stage = "large".into();
        assert!(scope.choices(&child,&layout).unwrap().is_empty());
        let finished = json!({"width_mm":"400","length_m":"600"});
        assert!(scope.choices(&finished, &layout.child(&layout.lanes[..1])).unwrap().is_empty());
    }

    #[test]
    fn dedicated_preparation_rezka_checks_assigned_stage_and_current_width() {
        use guided::RezkaSetup;

        let settings = json!({
            "rezka_apparatus_enabled": true,
            "rezka_setup": {
                "large": {"apparatus_id": "apparatus:default:asset-010", "max_width_mm": 2500},
                "small": {"apparatus_id": "apparatus:default:asset-011", "max_width_mm": 1600}
            }
        });
        let lanes: Vec<_> = [600, 700, 400, 800].into_iter().enumerate().map(|(i, width)| {
            json!({"order_id": i.to_string(), "code": i.to_string(), "width_mm": width.to_string()})
        }).collect();
        let roll = guided_roll(&json!({"guided_roll": {
            "setup": settings["rezka_setup"], "lanes": lanes, "max_trim_mm": "0"
        }})).unwrap().unwrap();
        let mut scope = PreparationRezkaScope {
            strict: false,
            master: "master".into(),
            stage: "small".into(),
            diameter_enabled: false, name: String::new(), small_available: true,
            setup: configured_rezka(&settings).unwrap(),
        };
        let source = json!({"guided_roll": roll, "width_mm": "2500", "length_m": "600"});
        let mut source = source;
        source["stock_id"] = json!("stock");
        source["revision"] = json!("1");
        let mut start = SplitStart {
            cut_mode: None,
            resume: false,
            stock_id: "stock".into(),
            expected_revision: "1".into(),
            source_barcode: "parent".into(),
            guided_apparatus_id: RezkaSetup::LARGE_APPARATUS_ID.into(),
        };
        assert!(matches!(scope.validate_start(&source, &start), Err(SplitError::Forbidden)));
        assert!(scope.queue_item(source.clone()).is_none());
        scope.stage = "large".into();
        scope.validate_start(&source, &start).unwrap();
        start.expected_revision = "stale".into();
        assert!(matches!(scope.validate_start(&source, &start), Err(SplitError::Conflict(_))));
        assert!(scope.queue_item(source).is_some());
        scope.stage = "small".into();
        let intermediate = json!({"guided_roll": roll.child(&roll.lanes[..2]), "width_mm": "1300", "length_m": "600"});
        assert!(scope.queue_item(intermediate).is_some());
        let finished = json!({"guided_roll": roll.child(&roll.lanes[..1]), "width_mm": "600", "length_m": "600"});
        assert!(scope.queue_item(finished).is_none());
        let large_cut = roll.cut("2500").unwrap().unwrap();
        let child = roll.child(&roll.lanes[..2]);
        let small_cut = child.cut("1300").unwrap().unwrap();
        assert_eq!(large_cut.apparatus_id, RezkaSetup::LARGE_APPARATUS_ID);
        assert_eq!(small_cut.apparatus_id, RezkaSetup::SMALL_APPARATUS_ID);
        assert!(!scope.allows_cut(&large_cut, 2_500_000_000));
        assert!(scope.allows_cut(&small_cut, 1_300_000_000));
        let mut factory_cut = child.cut("1300").unwrap().unwrap();
        factory_cut.apparatus_id = "apparatus:default:asset-011";
        assert!(!scope.allows_cut(&factory_cut, 1_300_000_000));

        scope.stage = "large".into();
        assert!(scope.allows_cut(&large_cut, 2_500_000_000));
        scope.setup.large.max_width_mm = 2400;
        assert!(!scope.allows_cut(&large_cut, 2_500_000_000));
        scope.setup.large.max_width_mm = 2500;
        scope.setup.small.max_width_mm = 1200;
        assert!(!scope.allows_cut(&large_cut, 2_500_000_000));
        scope.stage = "small".into();
        assert!(!scope.allows_cut(&small_cut, 1_300_000_000));
    }
}

async fn start_clock(tx:&mut Transaction<'_,Postgres>,owner:&str,master:&str,input:&SplitStart,
    mode:Option<&str>)->Result<(),SplitError>{
    let stock=&input.stock_id;
    let revision=&input.expected_revision;
    if input.resume {
        // Retrying a resume on the same revision preserves the new clock.
        let updated = sqlx::query("UPDATE mini_preparation_split_starts
            SET cancel_checkpoint=CASE WHEN paused THEN NULL ELSE cancel_checkpoint END,started_at=CASE WHEN paused THEN clock_timestamp() ELSE started_at END,paused=false,cut_mode=$5
            WHERE stock_id=$1 AND revision=$2 AND worker_id=$3 AND apparatus_id=$4
                AND (cut_mode IS NULL OR cut_mode=$5)")
            .bind(stock).bind(revision).bind(owner).bind(&input.guided_apparatus_id).bind(mode)
            .execute(&mut **tx).await?;
        if updated.rows_affected() != 1 {
            return Err(SplitError::Conflict("Davom ettiriladigan ish topilmadi"));
        }
    } else {
        let inserted=sqlx::query("INSERT INTO mini_preparation_split_starts AS active
            (stock_id,revision,worker_id,apparatus_id,cut_mode) VALUES($1,$2,$3,$4,$5)
            ON CONFLICT(stock_id) DO UPDATE SET cancel_checkpoint=NULL,revision=excluded.revision,paused=false,cut_mode=excluded.cut_mode,
            worker_id=excluded.worker_id,apparatus_id=excluded.apparatus_id,started_at=excluded.started_at
            WHERE active.revision<>excluded.revision")
            .bind(stock).bind(revision).bind(owner).bind(&input.guided_apparatus_id).bind(mode)
            .execute(&mut **tx).await?;

        if inserted.rows_affected()==1 {
            corrections::capture_roll_start(tx,stock,owner,master).await?;
        }
    }
    Ok(())
}
