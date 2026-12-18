use super::*;
use crate::core::{production_map::ReactivationTarget, raw_material_split::SplitError};
use crate::db::postgres_raw_material_split::corrections::{
    Correction, blocked, checkpoint, order_guard,
};

async fn main_witness(tx: &mut Transaction<'_, Postgres>, id: i64) -> Result<Value, sqlx::Error> {
    sqlx::query_scalar("SELECT jsonb_build_array(to_jsonb(j)-'cancel_checkpoint',
        (SELECT settings_json FROM mini_preparation_apparatus_settings WHERE owner_ref=j.submitted_by),
        (SELECT to_jsonb(m) FROM mini_preparation_team_memberships m WHERE worker_id=j.worker_id AND ended_at IS NULL),
        (SELECT jsonb_agg(jsonb_build_array(p.id,p.lifecycle_status,p.map_json) ORDER BY p.id)
         FROM mini_production_maps p JOIN jsonb_array_elements(j.plan->'orders') o ON p.id=o->>'order_id'),
        (SELECT jsonb_agg(warehouse_name ORDER BY warehouse_name) FROM mini_warehouse_assignments
         WHERE principal_ref=j.submitted_by AND principal_role='tayyorlov_masteri'))
        FROM mini_preparation_cutting_jobs j WHERE j.id=$1")
        .bind(id).fetch_one(&mut **tx).await
}

pub(super) async fn capture_start(
    tx: &mut Transaction<'_, Postgres>,
    id: i64,
    revision: i64,
    worker: &str,
) -> Result<(), PreparationError> {
    let control = checkpoint(
        worker,
        &format!("{id}:{revision}"),
        &main_witness(tx, id).await?,
    );
    sqlx::query("UPDATE mini_preparation_cutting_jobs SET cancel_checkpoint=$2 WHERE id=$1")
        .bind(id)
        .bind(control)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn correct_main_work(
    tx: &mut Transaction<'_, Postgres>,
    team: i64,
    master: &str,
    worker: &str,
    cmd: &Correction,
) -> Result<ReactivationTarget, SplitError> {
    let id = cmd
        .order_id
        .parse::<i64>()
        .map_err(|_| SplitError::Forbidden)?;
    lock_team_queue(tx, team)
        .await
        .map_err(|_| SplitError::StoreFailed)?;
    let (version, control, action): (i64, Option<Value>, String) = sqlx::query_as(
        "SELECT j.revision,j.cancel_checkpoint,e.action FROM mini_preparation_cutting_jobs j
         JOIN mini_preparation_cutting_events e ON e.job_id=j.id AND e.revision=j.revision
         WHERE j.team_id=$1 AND j.id=$2 AND j.submitted_by=$3 AND j.worker_id=e.worker_id
         AND j.control_state='active' FOR UPDATE OF j",
    )
    .bind(team)
    .bind(id)
    .bind(master)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(blocked("stale_target"))?;
    let job = read_job(tx, team, id)
        .await
        .map_err(|_| SplitError::Forbidden)?;
    if version.to_string() != cmd.batch_id
        || job.plan.preparation_formula.is_none()
        || (if cmd.cancel() {
            action != "start"
                || job.status != "in_progress"
                || job.worker_id.as_deref() != Some(worker)
                || !job.detached_rolls.is_empty()
                || job.reported_remainder_m != 0.
        } else {
            action != "complete" || job.status != "completed" || job.completion.is_none()
        })
    {
        return Err(blocked("stale_target"));
    }
    let ids = job
        .plan
        .orders
        .iter()
        .map(|o| o.order_id.clone())
        .collect::<Vec<_>>();
    order_guard(tx, &ids).await?;
    let mut resources = main_witness(tx, id).await?;
    if !cmd.cancel() {
        let busy = read_queue(tx, team)
            .await
            .map_err(|_| SplitError::StoreFailed)?
            .iter()
            .any(CuttingJob::occupies_machine);
        crate::core::production_map::reactivation::check_reactivation_state("active", None, busy)
            .map_err(blocked)?;
        let rolls = job
            .completion
            .as_ref()
            .and_then(|c| c["rolls"].as_array())
            .filter(|v| !v.is_empty())
            .ok_or(blocked("unsupported_history"))?;
        let mut stock = Vec::new();
        for roll in rolls {
            let barcode = roll["barcode"]
                .as_str()
                .ok_or(blocked("unsupported_history"))?;
            let row:Value=sqlx::query_scalar("SELECT to_jsonb(s) FROM mini_raw_material_stock s
                JOIN mini_gscale_receipts r ON s.source_receipt_id=r.name AND r.barcode=s.barcode
                WHERE s.barcode=$1 AND s.status='available' AND s.qty=r.qty AND s.length_m=r.length_m
                AND s.reserved_order_id='' AND r.status='submitted' AND NOT s.is_metalayzer
                AND r.payload_json->>'cutting_job_id'=$2 AND r.payload_json->>'actor_ref'=$3
                AND coalesce(s.payload_json->>'inventory_transfer_id','')=''
                AND NOT EXISTS(SELECT 1 FROM mini_raw_material_assignments WHERE lower(barcode)=lower(s.barcode))
                AND NOT EXISTS(SELECT 1 FROM mini_preparation_split_starts WHERE stock_id=s.id)
                AND NOT EXISTS(SELECT 1 FROM mini_raw_material_events WHERE barcode_key=lower(s.barcode)
                    AND event_type<>'receipt_posted')
                AND EXISTS(SELECT 1 FROM mini_warehouse_assignments WHERE principal_role='tayyorlov_masteri'
                    AND principal_ref=$3 AND lower(warehouse_name)=lower(s.warehouse) AND assignment_kind='warehouse')
                FOR UPDATE OF s")
                .bind(barcode).bind(&cmd.order_id).bind(master).fetch_optional(&mut **tx).await?
                .ok_or(blocked("source_not_free"))?;
            stock.push(row);
        }
        resources = json!([resources, stock]);
    }
    let session = format!("{id}:{version}");
    let target = cmd.verify(worker, &session, &resources, control)?;
    if cmd.target.is_some() {
        sqlx::query("UPDATE mini_preparation_cutting_jobs SET status=CASE WHEN $2 THEN 'pending' ELSE 'paused' END,
             worker_id=CASE WHEN $2 THEN NULL ELSE $3 END,started_at=CASE WHEN $2 THEN NULL ELSE started_at END,
             completed_at=NULL,revision=revision+1,roll_detached=NOT $2,cancel_checkpoint=NULL WHERE id=$1")
            .bind(id).bind(cmd.cancel()).bind(worker).execute(&mut **tx).await?;
        sqlx::query("INSERT INTO mini_preparation_cutting_events(job_id,revision,request_id,worker_id,action,command)
             VALUES ($1,$2,$3,$4,'pause',$5)")
            .bind(id).bind(version+1).bind(format!("correction:{}",target.token)).bind(worker)
            .bind(json!({"action":cmd.action,"source_session_id":session,"rolls":[]})).execute(&mut **tx).await?;
    }
    Ok(target)
}
