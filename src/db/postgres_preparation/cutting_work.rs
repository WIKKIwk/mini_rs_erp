use super::PostgresPreparationStore;
use crate::core::preparation::{
    PreparationError,
    cutting_work::{
        CuttingAction, CuttingCandidate, CuttingCommand, CuttingPlan, CuttingPlanRequest,
    },
};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{Postgres, Transaction, types::Json};
use std::collections::BTreeMap;

const JOB_FIELDS: &str = "j.id, j.status, j.worker_id, j.revision, j.plan,
    EXTRACT(EPOCH FROM j.submitted_at)::bigint AS submitted_at,
    EXTRACT(EPOCH FROM j.started_at)::bigint AS started_at,
    EXTRACT(EPOCH FROM j.completed_at)::bigint AS completed_at,
    COALESCE((SELECT sum((e.command->>'remainder_m')::double precision)
        FROM mini_preparation_cutting_events e WHERE e.job_id=j.id AND e.action='remainder'), 0)
        AS reported_remainder_m,
    (SELECT e.command FROM mini_preparation_cutting_events e
        WHERE e.job_id=j.id AND e.action='complete') AS completion";

const QUEUE_ORDER: &str = "(j.status = 'pending' AND j.plan->>'preparation_formula' IS NULL),
    (j.status = 'pending'), j.id";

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
    completion: Option<Json<CuttingCommand>>,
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
        let catalog =
            Self::order_list_catalog_tx(&mut tx, master, "", true, Some(&request.material_id))
                .await?;
        let material_name: String = sqlx::query_scalar(
            "SELECT material_name FROM mini_preparation_material_responsibilities
             WHERE principal_role='tayyorlov_masteri' AND principal_ref=$1 AND material_id=$2 FOR SHARE",
        ).bind(master).bind(&request.material_id).fetch_optional(&mut *tx).await?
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
        .fetch_one(&mut *tx)
        .await?;
        let mut plan = request.resolve(material_name, &candidates, &settings)?;
        plan.preparation_formula =
            Some(cutting_formula_snapshot(&mut tx, master, &plan.material_id, variant).await?);

        let id = if let Some(id) = legacy_job {
            sqlx::query(
                "UPDATE mini_preparation_cutting_jobs SET request_json=$2, plan=$3 WHERE id=$1",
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

    pub(crate) async fn cutting_queue(
        &self,
        worker: &str,
    ) -> Result<Vec<CuttingJob>, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = worker_team(&mut tx, worker).await?;
        let jobs = sqlx::query_as(&format!(
            "SELECT {JOB_FIELDS} FROM mini_preparation_cutting_jobs j
             WHERE j.team_id=$1 AND j.status <> 'completed' ORDER BY {QUEUE_ORDER}"
        ))
        .bind(team)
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
            "SELECT {JOB_FIELDS} FROM mini_preparation_cutting_jobs j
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

    pub(crate) async fn apply_cutting_command(
        &self,
        worker: &str,
        id: i64,
        command: CuttingCommand,
    ) -> Result<CuttingJob, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = worker_team(&mut tx, worker).await?;
        lock_team_queue(&mut tx, team).await?;
        let job = read_job(&mut tx, team, id).await?;
        if job
            .worker_id
            .as_deref()
            .is_some_and(|owner| owner != worker)
        {
            return Err(PreparationError::Forbidden);
        }
        command.validate(&job.plan)?;
        let payload = serde_json::to_value(&command).expect("validated cutting command");
        if let Some((last_worker, previous)) = sqlx::query_as::<_, (String, Value)>(
            "SELECT worker_id, command FROM mini_preparation_cutting_events WHERE job_id=$1 AND request_id=$2",
        ).bind(id).bind(&command.request_id).fetch_optional(&mut *tx).await? {
            if last_worker != worker || previous != payload {
                return Err(changed());
            }
            tx.commit().await?;
            return Ok(job);
        }
        if job.revision != command.revision {
            return Err(changed());
        }
        let next = command.action.next(&job.status).ok_or_else(changed)?;
        let produces_rolls = matches!(command.action, CuttingAction::Start | CuttingAction::Resume)
            || (command.action == CuttingAction::Complete && !command.rolls.is_empty());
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
        let revision = job.revision + 1;
        sqlx::query(
            "UPDATE mini_preparation_cutting_jobs SET status=$2, revision=$3,
                worker_id=COALESCE(worker_id, $4), started_at=COALESCE(started_at, clock_timestamp()),
                completed_at=CASE WHEN $2='completed' THEN clock_timestamp() ELSE NULL END
             WHERE id=$1",
        ).bind(id).bind(next).bind(revision).bind(worker).execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO mini_preparation_cutting_events (job_id, revision, request_id, worker_id, action, command)
             VALUES ($1, $2, $3, $4, $5, $6)",
        ).bind(id).bind(revision).bind(&command.request_id).bind(worker).bind(command.action.as_str())
            .bind(payload).execute(&mut *tx).await?;
        let job = read_job(&mut tx, team, id).await?;
        tx.commit().await?;
        Ok(job)
    }
}

async fn worker_team(
    tx: &mut Transaction<'_, Postgres>,
    worker: &str,
) -> Result<i64, PreparationError> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM mini_workers WHERE id=$1 AND active AND preparation_only FOR SHARE",
    )
    .bind(worker)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(PreparationError::Forbidden)?;
    sqlx::query_scalar(
        "SELECT m.team_id FROM mini_preparation_team_memberships m
         JOIN mini_preparation_worker_credentials c ON c.worker_id=m.worker_id
         WHERE m.worker_id=$1 AND m.ended_at IS NULL
           AND c.credential_hash IS NOT NULL
         FOR SHARE OF m, c",
    )
    .bind(worker)
    .fetch_optional(&mut **tx)
    .await?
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

async fn read_job(
    tx: &mut Transaction<'_, Postgres>,
    team: i64,
    id: i64,
) -> Result<CuttingJob, PreparationError> {
    sqlx::query_as(&format!(
        "SELECT {JOB_FIELDS} FROM mini_preparation_cutting_jobs j WHERE j.team_id=$1 AND j.id=$2"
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
