use super::{PostgresPreparationStore, RULON_GROUPS_SQL};
use crate::core::auth::models::Principal;
use crate::core::gscale::{
    epc::GscaleEpcGenerator,
    models::{CreateMaterialReceiptDraftInput, MaterialReceiptPrintRequest},
    ports::EpcSource,
};
use crate::core::quantity::positive_erp_quantity;
use crate::db::postgres_gscale_receipt::{cutting_receipt_label, post_cutting_receipt};
use crate::core::preparation::{
    PreparationError,
    cutting_work::{
        CuttingAction, CuttingCandidate, CuttingCommand, CuttingPlan,
        CuttingPlanRequest,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{Postgres, Transaction, types::Json};
use std::collections::BTreeMap;

const JOB_FIELDS: &str = "j.id, j.status, j.worker_id, j.revision, j.plan,
    EXTRACT(EPOCH FROM j.submitted_at)::bigint AS submitted_at,
    EXTRACT(EPOCH FROM j.started_at)::bigint AS started_at,
    EXTRACT(EPOCH FROM j.completed_at)::bigint AS completed_at,
    COALESCE((SELECT sum((e.command->>'remainder_m')::double precision)
        FROM mini_preparation_cutting_events e WHERE e.job_id=j.id AND e.action='remainder'), 0)
        AS reported_remainder_m,
    outputs.detached_rolls,
    (j.status = 'paused' AND COALESCE((
        SELECT e.action = 'pause' AND e.command->>'action' = 'detach_roll'
        FROM mini_preparation_cutting_events e
        WHERE e.job_id=j.id AND e.action IN ('start', 'pause', 'resume')
        ORDER BY e.revision DESC LIMIT 1
    ), false)) AS roll_detached,
    (SELECT (e.command || jsonb_build_object(
        'rolls', outputs.detached_rolls || COALESCE(e.command->'recorded_rolls', e.command->'rolls'))) - 'recorded_rolls'
        FROM mini_preparation_cutting_events e
        WHERE e.job_id=j.id AND e.action='complete') AS completion";

const JOB_TABLE: &str = "mini_preparation_cutting_jobs j
    CROSS JOIN LATERAL (
        SELECT COALESCE(jsonb_agg(roll.value ORDER BY e.revision, roll.ordinality), '[]'::jsonb)
            AS detached_rolls
        FROM mini_preparation_cutting_events e
        CROSS JOIN LATERAL jsonb_array_elements(COALESCE(e.command->'recorded_rolls', e.command->'rolls'))
            WITH ORDINALITY AS roll(value, ordinality)
        WHERE e.job_id=j.id AND e.action='pause' AND e.command->>'action'='detach_roll'
    ) outputs";

const QUEUE_ORDER: &str = "(j.status = 'pending' AND j.plan->>'preparation_formula' IS NULL),
    (j.status = 'pending'), j.queue_position NULLS LAST, j.id";

#[derive(Serialize, sqlx::FromRow)]
pub(crate) struct CuttingJob {
    pub id: i64,
    status: String,
    worker_id: Option<String>,
    revision: i64,
    plan: Json<CuttingPlan>,
    submitted_at: i64,
    started_at: Option<i64>,
    completed_at: Option<i64>,
    reported_remainder_m: f64,
    detached_rolls: Json<Vec<Value>>,
    roll_detached: bool,
    completion: Option<Json<Value>>,
}

pub(crate) struct AppliedCuttingCommand {
    pub job: CuttingJob,
    pub receipt_scope: Option<(String, String)>,
    pub label_barcode: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct CuttingWorkMap {
    jobs: Vec<CuttingJob>,
    sequence_version: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingSequenceMove {
    pub sequence_version: String,
    pub job_id: i64,
    pub before_id: Option<i64>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingPlanEdit {
    pub revision: i64,
    pub plan: CuttingPlanRequest,
}

#[derive(Serialize)]
pub(crate) struct CompletedCuttingPage {
    jobs: Vec<CuttingJob>,
    next_before_id: Option<i64>,
}

fn sequence_version(team: i64, ids: &[i64]) -> String {
    let mut hash = Sha256::new();
    hash.update(team.to_be_bytes());
    for id in ids {
        hash.update(id.to_be_bytes());
    }
    format!("{:x}", hash.finalize())
}

impl CuttingWorkMap {
    fn new(team: i64, jobs: Vec<CuttingJob>) -> Self {
        let sequence_version = sequence_version(team, &Self::movable_ids(&jobs));
        Self { jobs, sequence_version }
    }

    fn movable_ids(jobs: &[CuttingJob]) -> Vec<i64> {
        jobs.iter()
            .filter(|job| job.status == "pending" && job.plan.preparation_formula.is_some())
            .map(|job| job.id)
            .collect()
    }
}

async fn cutting_formula_snapshot(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
    material: &str,
    variant: &str,
) -> Result<Value, PreparationError> {
    let (name, code, product): (String, String, String) = sqlx::query_as(
        "SELECT name, formula_code, product_code FROM mini_preparation_formula_variants
         WHERE id=$1 AND owner_ref=$2 AND lower(material_id)=lower($3)
           AND catalog_source_id IS NULL",
    )
    .bind(variant)
    .bind(master)
    .bind(material)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(PreparationError::Invalid(
        "Bu xomashyo uchun shnek formulasi topilmadi",
    ))?;
    let formulas = super::formula_revisions::catalog_recipe(tx, variant).await?;
    let additives = super::formula_revisions::catalog_additives(tx, variant).await?;
    let snapshot = json!({
        "schema_version": 1,
        "variant_id": variant,
        "variant_name": name,
        "variant_code": code,
        "product_code": product,
        "material_id": material,
        "formulas": formulas,
        "additives": additives
    });
    super::formula_print_snapshot::validate_print_recipe(&snapshot)?;
    Ok(snapshot)
}

async fn resolve_cutting_plan(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
    request: &CuttingPlanRequest,
) -> Result<CuttingPlan, PreparationError> {
    let catalog =
        PostgresPreparationStore::order_list_catalog_tx(tx, master, "", true, Some(&request.material_id))
            .await?;
    let material_name: String = sqlx::query_scalar(
        "SELECT material_name FROM mini_preparation_material_responsibilities
         WHERE principal_role='tayyorlov_masteri' AND principal_ref=$1 AND material_id=$2 FOR SHARE",
    ).bind(master).bind(&request.material_id).fetch_optional(&mut **tx).await?
        .ok_or(PreparationError::Forbidden)?;
    let candidates = catalog
        .candidates
        .into_iter()
        .filter(|candidate| candidate.allowed && candidate.microns.contains(&request.micron))
        .filter_map(|candidate| {
            let map = candidate.map;
            let code = if map.order_number.is_empty() {
                map.code
            } else {
                map.order_number
            };
            Some((
                map.id,
                CuttingCandidate {
                    code,
                    title: map.title,
                    width_mm: map.width_mm?,
                    metres: map.base_length?,
                },
            ))
        })
        .collect::<BTreeMap<_, _>>();
    let settings: Value = sqlx::query_scalar(
        "SELECT settings_json FROM mini_preparation_apparatus_settings WHERE owner_ref=$1",
    )
    .bind(master)
    .fetch_one(&mut **tx)
    .await?;
    let mut plan = request.resolve(material_name, &candidates, &settings)?;
    if let Some(warehouse) = request.warehouse.as_deref() {
        plan.warehouse = Some(cutting_warehouse(tx, master, Some(warehouse)).await?);
        cutting_receipt_item(tx, &plan).await?;
    }
    Ok(plan)
}

const CUTTING_WAREHOUSE_SCOPE: &str = "FROM mini_warehouses w
    WHERE NOT w.is_group AND NOT w.is_waste
      AND EXISTS (
          SELECT 1 FROM mini_warehouse_assignments a
          WHERE a.assignment_kind='warehouse' AND a.principal_role='tayyorlov_masteri'
            AND a.principal_ref=$1 AND lower(a.warehouse_name)=lower(w.name)
      )";

#[derive(Serialize, sqlx::FromRow)]
struct CuttingWarehouse {
    id: String,
    name: String,
}

#[derive(Serialize)]
pub(crate) struct CuttingQueue {
    jobs: Vec<CuttingJob>,
    warehouses: Vec<CuttingWarehouse>,
}

async fn cutting_warehouse(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
    selected: Option<&str>,
) -> Result<String, PreparationError> {
    let warehouses: Vec<String> = sqlx::query_scalar(&format!(
        "SELECT w.name {CUTTING_WAREHOUSE_SCOPE}
         AND ($2::text IS NULL OR lower(w.name)=lower($2))
         ORDER BY w.name LIMIT 2 FOR SHARE OF w",
    ))
    .bind(master)
    .bind(selected.map(str::trim))
    .fetch_all(&mut **tx)
    .await?;
    match warehouses.as_slice() {
        [warehouse] => Ok(warehouse.clone()),
        _ if selected.is_some() => Err(PreparationError::Invalid(
            "Tanlangan ombor tayyorlov masteriga biriktirilmagan",
        )),
        _ => Err(PreparationError::Invalid(
            "Bichim uchun tayyor rulon omborini tanlang",
        )),
    }
}

async fn cutting_receipt_item(
    tx: &mut Transaction<'_, Postgres>,
    plan: &CuttingPlan,
) -> Result<(String, String), PreparationError> {
    let items: Vec<(String, String)> = sqlx::query_as(&format!(
        "WITH RECURSIVE {RULON_GROUPS_SQL}
         SELECT i.code, i.name FROM mini_items i
         WHERE lower(btrim(i.item_group)) IN (SELECT lower(btrim(name)) FROM rulon_groups)
           AND (lower(btrim(i.code)) IN (lower(btrim($1)), lower(btrim($2)))
                OR lower(btrim(i.name)) IN (lower(btrim($1)), lower(btrim($2))))
         ORDER BY (lower(btrim(i.code)) = lower(btrim($1))) DESC, i.code
         LIMIT 2 FOR SHARE OF i",
    ))
    .bind(&plan.material_id)
    .bind(&plan.material_name)
    .fetch_all(&mut **tx)
    .await?;
    match items.as_slice() {
        [(code, name)] => Ok((code.clone(), name.clone())),
        [(code, name), _] if code.trim().eq_ignore_ascii_case(plan.material_id.trim()) => {
            Ok((code.clone(), name.clone()))
        }
        [] => Err(PreparationError::Invalid("Bichim xomashyosi Rulon katalogida topilmadi")),
        _ => Err(PreparationError::Invalid("Bichim xomashyosiga bir nechta Rulon kodi mos keldi")),
    }
}

async fn post_cutting_rolls(
    tx: &mut Transaction<'_, Postgres>,
    job: &CuttingJob,
    command: &CuttingCommand,
    worker: &Principal,
    team: i64,
) -> Result<(String, String, Vec<Value>), PreparationError> {
    let master = cutting_team_master(tx, team).await?;
    let plan = &job.plan.0;
    let warehouse = if let Some(id) = command.warehouse_id.as_deref() {
        sqlx::query_scalar(&format!(
            "SELECT w.name {CUTTING_WAREHOUSE_SCOPE} AND w.id=$2 FOR SHARE OF w",
        ))
        .bind(&master)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(PreparationError::Forbidden)?
    } else {
        cutting_warehouse(tx, &master, plan.warehouse.as_deref()).await?
    };
    let (item_code, item_name) = cutting_receipt_item(tx, plan).await?;
    let epcs = GscaleEpcGenerator::new();
    let mut recorded = Vec::with_capacity(command.rolls.len());
    for roll in &command.rolls {
        let width = roll
            .width_mm
            .and_then(positive_erp_quantity)
            .ok_or(PreparationError::Invalid("Keng rulon eni noto‘g‘ri"))?;
        let kg = roll.kg.and_then(positive_erp_quantity).ok_or(PreparationError::Invalid("Sof kg noto‘g‘ri"))?;
        let metres = positive_erp_quantity(roll.metres).ok_or(PreparationError::Invalid("Metraj noto‘g‘ri"))?;
        let mut assignment = json!({"preparation_formula": plan.preparation_formula});
        if let Some(id) = &roll.order_id {
            let order = plan.orders.iter().find(|order| &order.order_id == id)
                .ok_or(PreparationError::Invalid("Buyurtma bu bichimga kirmaydi"))?;
            if positive_erp_quantity(order.dimensions.width_mm) != Some(width) {
                return Err(PreparationError::Invalid("Rulon eni tanlangan buyurtmaga mos emas"));
            }
            assignment["order_id"] = json!(id);
        } else if let Some(mut layout) = plan.guided_roll.clone() {
            layout.setup.use_preparation_apparatus();
            assignment["guided_roll"] = json!(layout);
        }
        let barcode = epcs.next_epc();
        let input = CreateMaterialReceiptDraftInput {
            order_assignment: Some(assignment),
            item_code: item_code.clone(),
            item_name: item_name.clone(),
            warehouse: warehouse.clone(),
            qty: kg,
            barcode: barcode.clone(),
            width_mm: Some(width),
            micron: Some(f64::from(plan.micron)),
            length_m: Some(metres),
            actor_role: "tayyorlov_masteri".into(),
            actor_ref: master.clone(),
            actor_display_name: String::new(),
        };
        post_cutting_receipt(tx, input, job.id, worker).await.map_err(|error| {
            tracing::error!(%error, job_id=job.id, "could not post preparation cutting receipt");
            PreparationError::StoreFailed
        })?;
        recorded.push(json!({
            "width_mm": width,
            "metres": metres, "kg": kg, "barcode": barcode, "order_id": roll.order_id,
        }));
    }
    Ok((master, warehouse, recorded))
}

fn require_pending_edit(job: &CuttingJob) -> Result<(), PreparationError> {
    if job.status == "pending" {
        Ok(())
    } else {
        Err(PreparationError::Conflict("Bichim boshlangan. Rejani tahrirlab bo‘lmaydi."))
    }
}

impl PostgresPreparationStore {
    pub(crate) async fn submit_cutting_job(
        &self,
        master: &str,
        request: CuttingPlanRequest,
    ) -> Result<CuttingJob, PreparationError> {
        request.validate()?;
        let variant = request
            .formula_variant_id
            .as_deref()
            .ok_or(PreparationError::Invalid("Shnek formulasini tanlang"))?;
        let payload = serde_json::to_value(&request).expect("validated cutting submission");
        let mut tx = self.formula_write_transaction(master).await?;
        super::workers::require_worker_settings(&mut tx, master).await?;
        let team = super::workers::lock_master_team(&mut tx, master).await?;
        lock_team_queue(&mut tx, team).await?;
        let legacy_job = if let Some((id, previous)) = sqlx::query_as::<_, (i64, Value)>(
            "SELECT id, request_json FROM mini_preparation_cutting_jobs
             WHERE team_id=$1 AND submitted_by=$2 AND request_id=$3",
        )
        .bind(team)
        .bind(master)
        .bind(&request.request_id)
        .fetch_optional(&mut *tx)
        .await?
        {
            let job = read_job(&mut tx, team, id).await?;
            if previous == payload {
                tx.commit().await?;
                return Ok(job);
            }
            // A master can resubmit the same pending cut with its first formula.
            let mut legacy_request = request.clone();
            legacy_request.formula_variant_id = None;
            if job.status != "pending"
                || job.plan.preparation_formula.is_some()
                || previous != serde_json::to_value(&legacy_request).expect("validated legacy cut")
            {
                return Err(changed());
            }
            Some(id)
        } else {
            None
        };
        let mut plan = resolve_cutting_plan(&mut tx, master, &request).await?;
        plan.preparation_formula =
            Some(cutting_formula_snapshot(&mut tx, master, &plan.material_id, variant).await?);

        let id = if let Some(id) = legacy_job {
            sqlx::query(
                "UPDATE mini_preparation_cutting_jobs SET request_json=$2, plan=$3,
                 revision=revision+1 WHERE id=$1",
            )
            .bind(id)
            .bind(payload)
            .bind(Json(plan))
            .execute(&mut *tx)
            .await?;
            id
        } else {
            sqlx::query_scalar(
                "INSERT INTO mini_preparation_cutting_jobs(team_id, submitted_by, request_id, request_json, plan)
                 VALUES ($1, $2, $3, $4, $5) RETURNING id",
            ).bind(team).bind(master).bind(&request.request_id).bind(payload).bind(Json(plan))
                .fetch_one(&mut *tx).await?
        };
        let job = read_job(&mut tx, team, id).await?;
        tx.commit().await?;
        Ok(job)
    }

    pub(crate) async fn cutting_edit_source(
        &self,
        master: &str,
        id: i64,
    ) -> Result<CuttingJob, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = super::workers::lock_master_team(&mut tx, master).await?;
        let job = read_job(&mut tx, team, id).await?;
        require_pending_edit(&job)?;
        tx.commit().await?;
        Ok(job)
    }

    pub(crate) async fn edit_cutting_plan(
        &self,
        master: &str,
        id: i64,
        edit: CuttingPlanEdit,
    ) -> Result<CuttingJob, PreparationError> {
        edit.plan.validate()?;
        let request = serde_json::to_value(&edit).expect("validated cutting edit");
        let mut tx = self.formula_write_transaction(master).await?;
        super::workers::require_worker_settings(&mut tx, master).await?;
        let team = super::workers::lock_master_team(&mut tx, master).await?;
        lock_team_queue(&mut tx, team).await?;
        let job = read_job(&mut tx, team, id).await?;
        if let Some((author, previous)) = sqlx::query_as::<_, (String, Value)>(
            "SELECT master_ref, request_json FROM mini_preparation_cutting_plan_edits
             WHERE job_id=$1 AND request_id=$2",
        )
        .bind(id)
        .bind(&edit.plan.request_id)
        .fetch_optional(&mut *tx)
        .await?
        {
            if author != master || previous != request {
                return Err(changed());
            }
            tx.commit().await?;
            return Ok(job);
        }
        require_pending_edit(&job)?;
        if job.revision != edit.revision {
            return Err(PreparationError::Conflict("Bichim yangilangan. Tahrirlashni qayta oching."));
        }
        if job.plan.guided_roll.is_some() && edit.plan.lane_order.is_empty() {
            return Err(PreparationError::Invalid("Mavjud Rezka kadr tartibini tasdiqlang"));
        }
        let mut plan = resolve_cutting_plan(&mut tx, master, &edit.plan).await?;
        plan.preparation_formula = match edit.plan.formula_variant_id.as_deref() {
            Some(variant) => Some(cutting_formula_snapshot(&mut tx, master, &plan.material_id, variant).await?),
            None if plan.material_id == job.plan.material_id => job.plan.preparation_formula.clone(),
            None => None,
        };
        if plan.preparation_formula.is_none() {
            return Err(PreparationError::Invalid("Shnek formulasini tanlang"));
        }
        if plan.warehouse.is_none() {
            plan.warehouse.clone_from(&job.plan.warehouse);
        }
        let previous_plan = serde_json::to_value(&job.plan.0).expect("saved cutting plan");
        let next_plan = serde_json::to_value(&plan).expect("validated cutting plan");
        if previous_plan == next_plan {
            tx.commit().await?;
            return Ok(job);
        }
        let revision = job.revision + 1;
        sqlx::query("UPDATE mini_preparation_cutting_jobs SET plan=$2, revision=$3 WHERE id=$1")
            .bind(id).bind(&next_plan).bind(revision)
            .execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO mini_preparation_cutting_plan_edits
                (job_id, revision, master_ref, request_id, request_json, before_plan, after_plan)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(id).bind(revision).bind(master).bind(&edit.plan.request_id)
        .bind(request).bind(previous_plan).bind(next_plan)
        .execute(&mut *tx).await?;
        let job = read_job(&mut tx, team, id).await?;
        tx.commit().await?;
        Ok(job)
    }

    pub(crate) async fn set_legacy_cutting_warehouse(
        &self,
        master: &str,
        id: i64,
        revision: i64,
        selected: &str,
    ) -> Result<CuttingJob, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = super::workers::lock_master_team(&mut tx, master).await?;
        lock_team_queue(&mut tx, team).await?;
        let job = read_job(&mut tx, team, id).await?;
        let warehouse = cutting_warehouse(&mut tx, master, Some(selected)).await?;
        if job.plan.warehouse.as_deref() == Some(&warehouse) {
            return Ok(job);
        }
        if job.revision != revision || job.status == "completed" || job.plan.warehouse.is_some() {
            return Err(changed());
        }
        cutting_receipt_item(&mut tx, &job.plan).await?;
        let mut plan = job.plan.0.clone();
        plan.warehouse = Some(warehouse);
        let next_revision = revision + 1;
        sqlx::query("UPDATE mini_preparation_cutting_jobs SET plan=$2,revision=$3 WHERE id=$1")
            .bind(id).bind(Json(&plan)).bind(next_revision).execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO mini_preparation_cutting_plan_edits
                (job_id,revision,master_ref,request_id,request_json,before_plan,after_plan)
             VALUES ($1,$2,$3,'legacy-warehouse',$4,$5,$6)",
        )
        .bind(id)
        .bind(next_revision)
        .bind(master)
        .bind(json!({"revision":revision,"warehouse":plan.warehouse}))
        .bind(&job.plan)
        .bind(Json(&plan))
        .execute(&mut *tx)
        .await?;
        let job = read_job(&mut tx, team, id).await?;
        tx.commit().await?;
        Ok(job)
    }

    pub(crate) async fn cutting_queue(&self, worker: &str) -> Result<CuttingQueue, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = worker_team(&mut tx, worker).await?;
        let master = cutting_team_master(&mut tx, team).await?;
        let warehouses = sqlx::query_as(&format!(
            "SELECT w.id,w.name {CUTTING_WAREHOUSE_SCOPE} ORDER BY lower(w.name),w.id",
        ))
        .bind(master)
        .fetch_all(&mut *tx)
        .await?;
        let jobs = read_queue(&mut tx, team).await?;
        tx.commit().await?;
        Ok(CuttingQueue { jobs, warehouses })
    }

    pub(crate) async fn cutting_work_map(
        &self,
        master: &str,
    ) -> Result<CuttingWorkMap, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = super::workers::lock_master_team(&mut tx, master).await?;
        let jobs = read_queue(&mut tx, team).await?;
        tx.commit().await?;
        Ok(CuttingWorkMap::new(team, jobs))
    }

    pub(crate) async fn move_cutting_sequence(
        &self,
        master: &str,
        command: CuttingSequenceMove,
    ) -> Result<CuttingWorkMap, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = super::workers::lock_master_team(&mut tx, master).await?;
        lock_team_queue(&mut tx, team).await?;
        let jobs = read_queue(&mut tx, team).await?;
        let mut ids = CuttingWorkMap::movable_ids(&jobs);
        if sequence_version(team, &ids) != command.sequence_version {
            return Err(PreparationError::Conflict("Bichim navbati o‘zgardi. Qayta urinib ko‘ring."));
        }
        let from = ids.iter().position(|id| *id == command.job_id)
            .ok_or(PreparationError::Invalid("Bu bichimning o‘rnini o‘zgartirib bo‘lmaydi."))?;
        if command.before_id == Some(command.job_id) {
            return Err(PreparationError::Invalid("Bichim o‘zidan oldinga ko‘chmaydi."));
        }
        ids.remove(from);
        let to = match command.before_id {
            Some(before) => ids.iter().position(|id| *id == before)
                .ok_or(PreparationError::Invalid("Navbatdagi bichim topilmadi."))?,
            None => ids.len(),
        };
        ids.insert(to, command.job_id);
        if from == to {
            tx.commit().await?;
            return Ok(CuttingWorkMap::new(team, jobs));
        }
        sqlx::query(
            "UPDATE mini_preparation_cutting_jobs j SET queue_position = ordered.position
             FROM unnest($2::bigint[]) WITH ORDINALITY AS ordered(id, position)
             WHERE j.team_id = $1 AND j.id = ordered.id",
        )
        .bind(team)
        .bind(&ids)
        .execute(&mut *tx)
        .await?;
        let jobs = read_queue(&mut tx, team).await?;
        tx.commit().await?;
        Ok(CuttingWorkMap::new(team, jobs))
    }

    pub(crate) async fn completed_cutting_work(
        &self,
        master: &str,
        before_id: Option<i64>,
        search: &str,
    ) -> Result<CompletedCuttingPage, PreparationError> {
        const PAGE_SIZE: usize = 30;
        let mut tx = self.pool.begin().await?;
        let team = super::workers::lock_master_team(&mut tx, master).await?;
        let mut jobs: Vec<CuttingJob> = sqlx::query_as(&format!(
            "SELECT {JOB_FIELDS} FROM {JOB_TABLE}
             WHERE j.team_id = $1 AND j.status = 'completed'
               AND ($2::bigint IS NULL OR (j.completed_at, j.id) < (
                   SELECT completed_at, id FROM mini_preparation_cutting_jobs
                   WHERE team_id = $1 AND id = $2 AND status = 'completed'
               ))
               AND ($3 = '' OR strpos(lower(concat_ws(' ', j.id, j.plan->>'material_name',
                   j.plan->>'micron', j.plan->>'width_mm', j.plan->>'parent_metres',
                   j.plan->'preparation_formula'->>'variant_name')), lower($3)) > 0
                   OR EXISTS (SELECT 1 FROM jsonb_array_elements(j.plan->'orders') AS orders(item)
                       WHERE strpos(lower(concat_ws(' ', item->>'code', item->>'title')), lower($3)) > 0))
             ORDER BY j.completed_at DESC, j.id DESC LIMIT $4",
        ))
        .bind(team)
        .bind(before_id)
        .bind(search)
        .bind((PAGE_SIZE + 1) as i64)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let next_before_id = if jobs.len() > PAGE_SIZE {
            jobs.truncate(PAGE_SIZE);
            jobs.last().map(|job| job.id)
        } else {
            None
        };
        Ok(CompletedCuttingPage { jobs, next_before_id })
    }

    pub(crate) async fn cutting_history(
        &self,
        worker: &str,
        search: &str,
        limit: Option<i64>,
    ) -> Result<Vec<CuttingJob>, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = worker_team(&mut tx, worker).await?;
        let jobs = sqlx::query_as(&format!(
            "SELECT {JOB_FIELDS} FROM {JOB_TABLE}
             LEFT JOIN LATERAL (
                 SELECT e.created_at FROM mini_preparation_cutting_events e
                 WHERE e.job_id = j.id AND e.action IN ('pause', 'complete')
                 ORDER BY e.revision DESC LIMIT 1
             ) history ON true
             WHERE j.team_id = $1 AND (
                 j.status = 'completed' OR (j.status IN ('in_progress', 'paused')
                     AND history.created_at IS NOT NULL)
             )
             AND ($2 = '' OR strpos(lower(concat_ws(' ', j.id, j.plan->>'material_name',
                 j.plan->>'micron', j.plan->>'width_mm')), lower($2)) > 0
                 OR EXISTS (SELECT 1 FROM jsonb_array_elements(j.plan->'orders') AS orders(item)
                     WHERE strpos(lower(concat_ws(' ', item->>'code', item->>'title')), lower($2)) > 0))
             ORDER BY COALESCE(j.completed_at, history.created_at) DESC, j.id DESC LIMIT $3",
        ))
        .bind(team)
        .bind(search)
        .bind(limit)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(jobs)
    }

    pub(crate) async fn cutting_daily(
        &self,
        worker: &str,
        day: chrono::NaiveDate,
    ) -> Result<Vec<CuttingJob>, PreparationError> {
        let jobs = sqlx::query_as(&format!(
            "SELECT {JOB_FIELDS} FROM {JOB_TABLE}
             WHERE j.worker_id=$1 AND j.status='completed'
               AND j.completed_at >= ($2::text::date::timestamp AT TIME ZONE 'Asia/Tashkent')
               AND j.completed_at < (($2::text::date + 1)::timestamp AT TIME ZONE 'Asia/Tashkent')
             ORDER BY j.completed_at DESC, j.id DESC"
        ))
        .bind(worker)
        .bind(day.to_string())
        .fetch_all(&self.pool)
        .await?;
        Ok(jobs)
    }

    pub(crate) async fn daily_cutting_remainders(
        &self,
        worker: &str,
        day: chrono::NaiveDate,
    ) -> Result<Vec<Value>, PreparationError> {
        Ok(sqlx::query_scalar(
            "SELECT jsonb_build_object(
                'reference', 'Rulon #' || e.job_id,
                'detail', j.plan->>'material_name',
                'reason', CASE e.action
                    WHEN 'complete' THEN 'Yakuniy astatka'
                    ELSE 'Astatka topshirish' END,
                'quantity', (e.command->>'remainder_m')::numeric,
                'recorded_at', floor(EXTRACT(EPOCH FROM e.created_at))::bigint)
             FROM mini_preparation_cutting_events e
             JOIN mini_preparation_cutting_jobs j ON j.id=e.job_id
             WHERE e.worker_id=$1 AND e.action IN ('remainder', 'complete')
               AND (e.command->>'remainder_m')::numeric > 0
               AND e.created_at >= ($2::text::date::timestamp AT TIME ZONE 'Asia/Tashkent')
               AND e.created_at < (($2::text::date + 1)::timestamp AT TIME ZONE 'Asia/Tashkent')
             ORDER BY e.created_at DESC, e.job_id DESC, e.revision DESC",
        )
        .bind(worker)
        .bind(day.to_string())
        .fetch_all(&self.pool)
        .await?)
    }

    pub(crate) async fn apply_cutting_command(
        &self,
        worker: &Principal,
        id: i64,
        command: CuttingCommand,
    ) -> Result<AppliedCuttingCommand, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let worker_ref = worker.ref_.as_str();
        let team = worker_team(&mut tx, worker_ref).await?;
        lock_team_queue(&mut tx, team).await?;
        let job = read_job(&mut tx, team, id).await?;
        if job
            .worker_id
            .as_deref()
            .is_some_and(|owner| owner != worker_ref)
        {
            return Err(PreparationError::Forbidden);
        }
        let mut payload = serde_json::to_value(&command).expect("decoded cutting command");
        if let Some((last_worker, previous, label_barcode)) =
            sqlx::query_as::<_, (String, Value, Option<String>)>(
            "SELECT worker_id, command - 'recorded_rolls',
                    command #>> '{recorded_rolls,0,barcode}'
             FROM mini_preparation_cutting_events WHERE job_id=$1 AND request_id=$2",
        ).bind(id).bind(&command.request_id).fetch_optional(&mut *tx).await? {
            if last_worker != worker_ref || previous != payload {
                return Err(changed());
            }
            tx.commit().await?;
            return Ok(AppliedCuttingCommand {
                job,
                receipt_scope: None,
                label_barcode,
            });
        }
        command.validate(!job.detached_rolls.is_empty())?;
        if job.revision != command.revision {
            return Err(changed());
        }
        if job.roll_detached && (command.action == CuttingAction::DetachRoll || !command.rolls.is_empty()) {
            return Err(PreparationError::Conflict(
                "Rulonlar yechilgan. Yangi rulonlarni yozish uchun ishni davom ettiring.",
            ));
        }
        let next = command.action.next(&job.status).ok_or_else(changed)?;
        let produces_rolls = matches!(command.action, CuttingAction::Start | CuttingAction::Resume)
            || !command.rolls.is_empty();
        if job.plan.preparation_formula.is_none() && produces_rolls {
            return Err(PreparationError::Conflict(
                "Shnek formulasi biriktirilmagan.",
            ));
        }
        if command.action == CuttingAction::Start {
            let head: Option<i64> = sqlx::query_scalar(&format!(
                "SELECT j.id FROM mini_preparation_cutting_jobs j
                 WHERE j.team_id=$1 AND j.status <> 'completed' ORDER BY {QUEUE_ORDER} LIMIT 1"
            ))
            .bind(team)
            .fetch_optional(&mut *tx)
            .await?;
            if head != Some(id) {
                return Err(PreparationError::Conflict(
                    "Avval navbat boshidagi bichimni tugating.",
                ));
            }
        }
        let (receipt_scope, label_barcode) = if command.rolls.is_empty() {
            (None, None)
        } else {
            let (master, warehouse, recorded) =
                post_cutting_rolls(&mut tx, &job, &command, worker, team).await?;
            let label_barcode = recorded
                .first()
                .and_then(|roll| roll["barcode"].as_str())
                .map(str::to_owned);
            payload["recorded_rolls"] = json!(recorded);
            (Some((master, warehouse)), label_barcode)
        };
        let revision = job.revision + 1;
        sqlx::query(
            "UPDATE mini_preparation_cutting_jobs SET status=$2, revision=$3,
                worker_id=COALESCE(worker_id, $4), started_at=COALESCE(started_at, clock_timestamp()),
                completed_at=CASE WHEN $2='completed' THEN clock_timestamp() ELSE NULL END
             WHERE id=$1",
        ).bind(id).bind(next).bind(revision).bind(worker_ref).execute(&mut *tx).await?;
        // Detaching pauses the job. Keep the existing event category and record
        // the exact operation and rolls in its command.
        let event_action = match command.action {
            CuttingAction::DetachRoll => CuttingAction::Pause,
            action => action,
        };
        sqlx::query(
            "INSERT INTO mini_preparation_cutting_events (job_id, revision, request_id, worker_id, action, command)
             VALUES ($1, $2, $3, $4, $5, $6)",
        ).bind(id).bind(revision).bind(&command.request_id).bind(worker_ref).bind(event_action.as_str())
            .bind(payload).execute(&mut *tx).await?;
        let job = read_job(&mut tx, team, id).await?;
        tx.commit().await?;
        Ok(AppliedCuttingCommand {
            job,
            receipt_scope,
            label_barcode,
        })
    }

    pub(crate) async fn cutting_roll_label(
        &self,
        job: i64,
        worker: &str,
        barcode: &str,
    ) -> Result<MaterialReceiptPrintRequest, PreparationError> {
        cutting_receipt_label(&self.pool, job, worker, barcode)
            .await?
            .ok_or(PreparationError::Forbidden)
    }
}

async fn worker_team(
    tx: &mut Transaction<'_, Postgres>,
    worker: &str,
) -> Result<i64, PreparationError> {
    let (team, apparatus) = super::workers::lock_worker_membership(tx, worker).await?;
    if apparatus.as_deref() != Some("preparation") {
        return Err(PreparationError::Forbidden);
    }
    Ok(team)
}

pub(crate) async fn cutting_team_master(
    tx: &mut Transaction<'_, Postgres>,
    team: i64,
) -> Result<String, PreparationError> {
    sqlx::query_scalar::<_, Option<String>>(
        "SELECT master_ref FROM mini_preparation_teams WHERE id=$1 FOR SHARE",
    )
    .bind(team)
    .fetch_optional(&mut **tx)
    .await?
    .flatten()
    .ok_or(PreparationError::Forbidden)
}

async fn lock_team_queue(
    tx: &mut Transaction<'_, Postgres>,
    team: i64,
) -> Result<(), PreparationError> {
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('preparation-cutting:' || $1::text, 0))",
    )
    .bind(team.to_string())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn read_queue(
    tx: &mut Transaction<'_, Postgres>,
    team: i64,
) -> Result<Vec<CuttingJob>, PreparationError> {
    let jobs = sqlx::query_as(&format!(
        "SELECT {JOB_FIELDS} FROM {JOB_TABLE}
         WHERE j.team_id=$1 AND j.status <> 'completed' ORDER BY {QUEUE_ORDER}"
    ))
    .bind(team)
    .fetch_all(&mut **tx)
    .await?;
    Ok(jobs)
}

async fn read_job(
    tx: &mut Transaction<'_, Postgres>,
    team: i64,
    id: i64,
) -> Result<CuttingJob, PreparationError> {
    sqlx::query_as(&format!(
        "SELECT {JOB_FIELDS} FROM {JOB_TABLE} WHERE j.team_id=$1 AND j.id=$2"
    ))
    .bind(team)
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(PreparationError::Forbidden)
}

fn changed() -> PreparationError {
    PreparationError::Conflict("Bichim holati o‘zgargan. Navbatni yangilang.")
}
