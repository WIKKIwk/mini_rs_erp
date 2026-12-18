//! Storage adapters for the worker Start checkpoint and reactivation protocol.
//! Preview and commit run the same locked read. No client quantities are accepted.
use super::*;
use crate::core::production_map::{
    CancelStartControl, ReactivationPreview, ReactivationTarget,
    cancel_start::{checked_control, checkpoint_token},
    queue_state::ApparatusQueueOrderState,
    reactivation::check_reactivation_state,
};
use crate::db::postgres_preparation::cutting_work::correct_main_work;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Correction {
    pub apparatus: String,
    pub order_id: String,
    pub batch_id: String,
    pub action: String,
    pub target: Option<ReactivationTarget>,
}

pub(crate) fn blocked(reason: &'static str) -> SplitError {
    SplitError::Conflict(reason)
}

impl Correction {
    pub fn cancel(&self) -> bool {
        self.action == "cancel_start"
    }

    fn valid(&self) -> bool {
        [&self.apparatus, &self.order_id, &self.batch_id]
            .iter()
            .all(|id| !id.trim().is_empty() && id.len() <= 512 && !id.starts_with("training-"))
            && matches!(self.action.as_str(), "cancel_start" | "reopen")
            && self.target.as_ref().is_none_or(|t| {
                t.token.len() == 64
                    && t.apparatus == self.apparatus
                    && t.order_id == self.order_id
                    && t.batch_id == self.batch_id
                    && t.stage_node_id == self.action
            })
    }

    pub fn verify(
        &self,
        worker: &str,
        session: &str,
        resources: &Value,
        checkpoint: Option<Value>,
    ) -> Result<ReactivationTarget, SplitError> {
        if self.cancel() {
            let control: CancelStartControl =
                serde_json::from_value(checkpoint.ok_or(blocked("unsupported_history"))?)
                    .map_err(|_| blocked("unsupported_history"))?;
            checked_control(control, true, worker, session, &checkpoint_token(resources))
                .ok_or(blocked("stale_target"))?;
        }
        let current = ReactivationTarget {
            apparatus: self.apparatus.clone(),
            order_id: self.order_id.clone(),
            batch_id: self.batch_id.clone(),
            stage_node_id: self.action.clone(),
            session_id: session.into(),
            token: checkpoint_token(&(
                &self.action,
                worker,
                session,
                &self.apparatus,
                &self.order_id,
                &self.batch_id,
                resources,
            )),
        };
        if let Some(expected) = &self.target {
            current.checked(expected).map_err(blocked)?;
        }
        Ok(current)
    }
}

pub(crate) fn checkpoint(worker: &str, session: &str, resources: &Value) -> Value {
    json!(CancelStartControl {
        worker_ref: worker.into(),
        session_id: session.into(),
        previous_state: ApparatusQueueOrderState::Pending,
        token: checkpoint_token(resources)
    })
}

pub(crate) async fn order_guard(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[String],
) -> Result<Value, SplitError> {
    let mut snapshot = Vec::new();
    let mut ordered = ids.to_vec();
    ordered.sort();
    ordered.dedup();
    for id in ordered {
        if id.starts_with("training-") || id.trim().is_empty() {
            return Err(blocked("unsupported_history"));
        }
        let (status, map): (String, Value) = sqlx::query_as(
            "SELECT lifecycle_status,map_json FROM mini_production_maps WHERE id=$1 FOR SHARE",
        )
        .bind(&id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(blocked("stale_target"))?;
        let control = sqlx::query_as(
            "SELECT state,early_close FROM mini_order_control_states WHERE order_id=$1 FOR SHARE",
        )
        .bind(&id)
        .fetch_optional(&mut **tx)
        .await?;
        check_reactivation_state(&status, control, false).map_err(blocked)?;
        snapshot.push((id, status, checkpoint_token(&map)));
    }
    Ok(json!(snapshot))
}

impl PostgresRawMaterialSplitStore {
    pub(crate) async fn correct_work(
        &self,
        actor: &Principal,
        cmd: Correction,
    ) -> Result<Value, SplitError> {
        if actor.role != PrincipalRole::TayyorlovIshchisi || !cmd.valid() {
            return Err(SplitError::Forbidden);
        }
        let worker = &actor.ref_;
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET LOCAL lock_timeout='5s'")
            .execute(&mut *tx)
            .await?;
        let (team, stage, _) = lock_worker_membership(&mut tx, worker)
            .await
            .map_err(preparation_scope_error)?;
        let master = cutting_team_master(&mut tx, team)
            .await
            .map_err(preparation_scope_error)?;
        let scope = if stage.as_deref() == Some("preparation") {
            if cmd.apparatus != "preparation" {
                return Err(SplitError::Forbidden);
            }
            None
        } else {
            let scope = WorkerScope::load(&mut tx, worker).await?;
            let assigned = match &scope {
                WorkerScope::Rezka(s) => &s.assigned().apparatus_id,
                WorkerScope::Metalayzer(s) => &s.machine.apparatus_id,
            };
            if assigned != &cmd.apparatus {
                return Err(SplitError::Forbidden);
            }
            Some(scope)
        };
        if let Some(t) = &cmd.target {
            sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
                .bind(format!("preparation-correction:{}", t.token))
                .execute(&mut *tx)
                .await?;
            if let Some((owner, saved)) = sqlx::query_as::<_, (String, Value)>(
                "SELECT worker_id,target FROM mini_preparation_work_corrections WHERE token=$1",
            )
            .bind(&t.token)
            .fetch_optional(&mut *tx)
            .await?
            {
                if owner != *worker || saved != json!(t) {
                    return Err(SplitError::Forbidden);
                }
                return Ok(json!({"applied":true,"master":master}));
            }
        }
        let split = matches!(scope, Some(WorkerScope::Rezka(_))) && !cmd.cancel();
        let result = match scope {
            None => correct_main_work(&mut tx, team, &master, worker, &cmd).await,
            Some(scope) => correct_roll(&mut tx, scope, worker, &cmd).await,
        };
        if cmd.target.is_none() {
            let preview = match result {
                Ok(t) => ReactivationPreview::from_target(Ok(t)),
                Err(SplitError::Conflict(reason)) => ReactivationPreview::denied(reason),
                Err(e) => return Err(e),
            };
            tx.rollback().await?;
            return Ok(json!(preview));
        }
        let target = result?;
        sqlx::query("INSERT INTO mini_preparation_work_corrections(token,worker_id,target,split_id) VALUES($1,$2,$3,$4)")
            .bind(&target.token).bind(worker).bind(json!(target)).bind(split.then_some(&cmd.batch_id))
            .execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(json!({"applied":true,"master":master}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preparation_cancel_requires_exact_start_owner_revision_and_untouched_resources() {
        let mut cmd = Correction {
            apparatus: "main".into(),
            order_id: "1".into(),
            batch_id: "3".into(),
            action: "cancel_start".into(),
            target: None,
        };
        let resources = json!({"metres":100});
        let saved = Some(checkpoint("a", "start", &resources));
        cmd.target = Some(cmd.verify("a", "start", &resources, saved.clone()).unwrap());
        assert!(cmd.valid());
        assert!(cmd.verify("a", "start", &resources, saved.clone()).is_ok());
        assert!(cmd.verify("b", "start", &resources, saved.clone()).is_err());
        assert!(
            cmd.verify("a", "resume", &resources, saved.clone())
                .is_err()
        );
        assert!(
            cmd.verify("a", "start", &json!({"metres":99}), saved.clone())
                .is_err()
        );
        assert!(cmd.verify("a", "start", &resources, None).is_err());
        cmd.batch_id = "4".into();
        assert!(!cmd.valid());
    }
    #[test]
    fn preparation_reopen_checks_occurrence_actor_and_material_again() {
        let mut cmd = Correction {
            apparatus: "small".into(),
            order_id: "raw:1".into(),
            batch_id: "split1".into(),
            action: "reopen".into(),
            target: None,
        };
        cmd.target = Some(cmd.verify("a", "s", &json!([1, 2]), None).unwrap());
        assert!(cmd.verify("a", "s", &json!([1, 2]), None).is_ok());
        assert!(cmd.verify("a", "next", &json!([1, 2]), None).is_err());
        assert!(cmd.verify("b", "s", &json!([1, 2]), None).is_err());
        assert!(cmd.verify("a", "s", &json!([1]), None).is_err());
        assert!(check_reactivation_state("closed", None, false).is_err());
        assert!(check_reactivation_state("active", None, true).is_err());
    }
}

async fn roll_witness(
    tx: &mut Transaction<'_, Postgres>,
    stock: &str,
    worker: &str,
    master: &str,
) -> Result<Value, SplitError> {
    Ok(sqlx::query_scalar("SELECT jsonb_build_array(to_jsonb(s),to_jsonb(a)-'cancel_checkpoint',
        (SELECT settings_json FROM mini_preparation_apparatus_settings WHERE owner_ref=$3),
        (SELECT to_jsonb(m) FROM mini_preparation_team_memberships m WHERE worker_id=$2 AND ended_at IS NULL),
        (SELECT max(id) FROM mini_raw_material_events WHERE barcode_key=lower(s.barcode)),
        (SELECT jsonb_agg(to_jsonb(p) ORDER BY p.physical_location_id) FROM mini_inventory_placements p
          WHERE p.asset_kind='raw_material' AND lower(p.asset_ref)=lower(s.id)))
        FROM mini_raw_material_stock s LEFT JOIN mini_preparation_split_starts a ON a.stock_id=s.id
        WHERE s.id=$1").bind(stock).bind(worker).bind(master).fetch_one(&mut **tx).await?)
}

pub(super) async fn capture_roll_start(
    tx: &mut Transaction<'_, Postgres>,
    stock: &str,
    worker: &str,
    master: &str,
) -> Result<(), SplitError> {
    let resources = roll_witness(tx, stock, worker, master).await?;
    let session = resources[1]["started_at"]
        .as_str()
        .ok_or(SplitError::StoreFailed)?;
    sqlx::query("UPDATE mini_preparation_split_starts SET cancel_checkpoint=$2 WHERE stock_id=$1")
        .bind(stock)
        .bind(checkpoint(worker, session, &resources))
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn correct_roll(
    tx: &mut Transaction<'_, Postgres>,
    scope: WorkerScope,
    worker: &str,
    cmd: &Correction,
) -> Result<ReactivationTarget, SplitError> {
    let master = match &scope {
        WorkerScope::Rezka(s) => &s.master,
        WorkerScope::Metalayzer(s) => &s.master,
    };
    lock_machine(tx, master, &cmd.apparatus).await?;
    let id = &cmd.order_id;
    let (revision,stock,receipt):(String,Value,Option<Value>)=sqlx::query_as(&format!(
        "SELECT extract(epoch FROM s.updated_at)::text,to_jsonb(s),r.payload_json
         FROM mini_raw_material_stock s LEFT JOIN mini_gscale_receipts r ON r.name=s.source_receipt_id AND r.status='submitted'
         WHERE s.id=$2 AND {SCOPE} AND s.reserved_order_id='' AND coalesce(s.payload_json->>'inventory_transfer_id','')=''
         AND NOT EXISTS (SELECT 1 FROM mini_raw_material_assignments WHERE lower(barcode)=lower(s.barcode))
         FOR UPDATE OF s")).bind(master).bind(id).bind("tayyorlov_masteri")
        .fetch_optional(&mut **tx).await?.ok_or(blocked("source_not_free"))?;
    let receipt = receipt.unwrap_or_default();
    if matches!(scope, WorkerScope::Rezka(_))
        && (receipt["actor_ref"] != *master || receipt["actor_role"] != "tayyorlov_masteri")
    {
        return Err(SplitError::Forbidden);
    }
    let layout = stock["payload_json"]
        .get("guided_roll")
        .unwrap_or(&receipt["order_assignment"]["guided_roll"]);
    let mut ids = layout["lanes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v["order_id"].as_str().map(String::from))
        .collect::<Vec<_>>();
    if let Some(order) = receipt["order_assignment"]["order_id"]
        .as_str()
        .filter(|s| !s.is_empty())
    {
        ids.push(order.into());
    }
    if let Some(job) = receipt["cutting_job_id"]
        .as_i64()
        .or_else(|| receipt["cutting_job_id"].as_str()?.parse().ok())
    {
        let orders: Vec<String> = sqlx::query_scalar(
            "SELECT o->>'order_id' FROM mini_preparation_cutting_jobs j,
            jsonb_array_elements(j.plan->'orders') o WHERE j.id=$1 AND j.submitted_by=$2",
        )
        .bind(job)
        .bind(master)
        .fetch_all(&mut **tx)
        .await?;
        ids.extend(orders);
    }
    let orders = order_guard(tx, &ids).await?;
    let resources = roll_witness(tx, id, worker, master).await?;
    if cmd.cancel() {
        let active = &resources[1];
        if active["worker_id"] != *worker
            || active["apparatus_id"] != cmd.apparatus
            || active["paused"] != false
            || active["revision"] != revision
            || revision != cmd.batch_id
        {
            return Err(blocked("stale_target"));
        }
        let control:Option<Value>=sqlx::query_scalar("SELECT cancel_checkpoint FROM mini_preparation_split_starts WHERE stock_id=$1 FOR UPDATE")
            .bind(id).fetch_one(&mut **tx).await?;
        let target = cmd.verify(
            worker,
            active["started_at"]
                .as_str()
                .ok_or(blocked("stale_target"))?,
            &resources,
            control,
        )?;
        if cmd.target.is_some() {
            sqlx::query("DELETE FROM mini_preparation_split_starts WHERE stock_id=$1")
                .bind(id)
                .execute(&mut **tx)
                .await?;
            // Invalidate delayed finish and start requests too, including a second start by the same worker.
            sqlx::query(
                "UPDATE mini_raw_material_stock SET updated_at=clock_timestamp() WHERE id=$1",
            )
            .bind(id)
            .execute(&mut **tx)
            .await?;
        }
        return Ok(target);
    }
    let busy=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mini_preparation_split_starts a
        JOIN mini_raw_material_stock s ON s.id=a.stock_id AND a.revision=extract(epoch FROM s.updated_at)::text
        WHERE a.stock_id=$1 OR (a.apparatus_id=$2 AND NOT a.paused AND EXISTS(
           SELECT 1 FROM mini_preparation_team_memberships m JOIN mini_preparation_teams t ON t.id=m.team_id
           WHERE m.worker_id=a.worker_id AND m.ended_at IS NULL AND t.master_ref=$3)))")
        .bind(id).bind(&cmd.apparatus).bind(master).fetch_one(&mut **tx).await?;
    check_reactivation_state("active", None, busy).map_err(blocked)?;
    let (mode, selected, session) = match scope {
        WorkerScope::Metalayzer(_) => {
            let marked = &stock["payload_json"]["preparation_metalayzer"];
            if revision != cmd.batch_id
                || stock["status"] != "available"
                || stock["is_metalayzer"] != true
                || marked["worker"] != *worker
                || marked["machine"] != cmd.apparatus
                || marked["master"] != *master
                || marked["revision"] != revision
                || marked["last_event"] != resources[4]
            {
                return Err(blocked("source_not_free"));
            }
            (None, marked.clone(), revision)
        }
        WorkerScope::Rezka(ref scope) => {
            let result = validate_final(tx, cmd, &stock, worker).await?;
            let mut source = result["source"].clone();
            source["active_cut"] = result["cut_mode"].clone();
            let layout = scope
                .layout(&source)?
                .ok_or(blocked("unsupported_history"))?;
            let cut = scope
                .choices(&source, &layout)?
                .into_iter()
                .find(|c| c.mode.name() == result["cut_mode"])
                .ok_or(blocked("resource_unavailable"))?;
            (Some(cut.mode.name()), result, cmd.batch_id.clone())
        }
    };
    let target = cmd.verify(
        worker,
        &session,
        &json!([resources, orders, selected]),
        None,
    )?;
    if cmd.target.is_some() {
        if mode.is_some() {
            restore_final(tx, cmd, worker, master).await?;
        } else {
            sqlx::query("UPDATE mini_raw_material_stock SET is_metalayzer=false,
                payload_json=payload_json-'preparation_metalayzer', updated_at=clock_timestamp() WHERE id=$1")
                .bind(id).execute(&mut **tx).await?;
        }
        sqlx::query("INSERT INTO mini_preparation_split_starts(stock_id,revision,worker_id,apparatus_id,paused,cut_mode)
            SELECT id,extract(epoch FROM updated_at)::text,$2,$3,true,$4 FROM mini_raw_material_stock WHERE id=$1")
            .bind(id).bind(worker).bind(&cmd.apparatus).bind(mode).execute(&mut **tx).await?;
    }
    Ok(target)
}

pub(super) async fn lock_machine(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
    machine: &str,
) -> Result<(), SplitError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(format!("prep-machine:{master}:{machine}"))
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn validate_final(
    tx: &mut Transaction<'_, Postgres>,
    cmd: &Correction,
    stock: &Value,
    worker: &str,
) -> Result<Value, SplitError> {
    let result:Value=sqlx::query_scalar("SELECT s.response_json FROM mini_raw_material_splits s
        JOIN mini_split_final_claims c ON c.split_id=s.id AND c.parent_stock_id=s.parent_stock_id
        WHERE s.parent_stock_id=$1 AND s.id=$2 AND s.owner_role='tayyorlov_ishchisi' AND s.owner_ref=$3
        AND s.response_json->>'apparatus'=$4 AND NOT s.is_partial AND s.issue_id IS NULL
        AND s.source_kg=s.output_kg+s.waste_kg FOR UPDATE OF c")
        .bind(&cmd.order_id).bind(&cmd.batch_id).bind(worker).bind(&cmd.apparatus)
        .fetch_optional(&mut **tx).await?.ok_or(blocked("stale_target"))?;
    if stock["status"] != "consumed"
        || stock["payload_json"]["raw_material_split_id"] != cmd.batch_id
        || result["source"]["warehouse"] != stock["warehouse"]
        || result["source"]["barcode"] != stock["barcode"]
        || result["source"]["length_m"].as_str().is_none()
        || result["source_paddon_code"].is_string()
    {
        return Err(blocked("unsupported_history"));
    }
    // A single downstream use invalidates the entire correction. Lock every
    // original output before testing its ledger, including intermediate rolls.
    let outputs = result["outputs"]
        .as_array()
        .filter(|v| !v.is_empty())
        .ok_or(blocked("unsupported_history"))?;
    let locked:Vec<String>=sqlx::query_scalar("SELECT s.id FROM mini_raw_material_split_outputs o
        JOIN mini_raw_material_stock s ON s.id=o.stock_id WHERE o.split_id=$1 AND s.status='available'
        AND s.qty=o.kg AND s.length_m=o.length_m AND s.width_mm=o.width_mm AND s.reserved_order_id=''
        AND NOT s.is_metalayzer AND s.warehouse=$2 AND s.payload_json->>'split_id'=$1
        AND s.updated_at=s.created_at ORDER BY s.id FOR UPDATE OF s")
        .bind(&cmd.batch_id).bind(stock["warehouse"].as_str()).fetch_all(&mut **tx).await?;
    if locked.len() != outputs.len()
        || outputs
            .iter()
            .any(|o| !locked.iter().any(|id| o["stock_id"] == *id))
    {
        return Err(blocked("source_not_free"));
    }
    let used:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mini_raw_material_stock s WHERE s.id=ANY($1)
        AND (EXISTS(SELECT 1 FROM mini_preparation_split_starts WHERE stock_id=s.id)
          OR EXISTS(SELECT 1 FROM mini_raw_material_assignments WHERE lower(barcode)=lower(s.barcode))
          OR EXISTS(SELECT 1 FROM mini_inventory_placements WHERE asset_kind='raw_material' AND lower(asset_ref)=lower(s.id))
          OR EXISTS(SELECT 1 FROM mini_raw_material_paddon_units WHERE stock_id=s.id)
          OR EXISTS(SELECT 1 FROM mini_raw_material_events WHERE barcode_key=lower(s.barcode)
              AND (event_type<>'split_produced' OR source_id<>$2))))")
        .bind(&locked).bind(&cmd.batch_id).fetch_one(&mut **tx).await?;
    if used {
        return Err(blocked("source_not_free"));
    }
    Ok(result)
}

async fn restore_final(
    tx: &mut Transaction<'_, Postgres>,
    cmd: &Correction,
    worker: &str,
    master: &str,
) -> Result<(), SplitError> {
    let id = &cmd.batch_id;
    sqlx::query("DELETE FROM mini_split_final_claims WHERE split_id=$1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "UPDATE mini_raw_material_stock s SET status='deleted',updated_at=clock_timestamp()
        FROM mini_raw_material_split_outputs o WHERE o.split_id=$1 AND s.id=o.stock_id",
    )
    .bind(id)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "UPDATE mini_raw_material_stock s SET qty=f.source_kg,status='available',
        payload_json=s.payload_json-'raw_material_split_id',updated_at=clock_timestamp()
        FROM mini_raw_material_splits f WHERE f.id=$1 AND s.id=f.parent_stock_id",
    )
    .bind(id)
    .execute(&mut **tx)
    .await?;
    sqlx::query("INSERT INTO mini_raw_material_events(event_id,idempotency_key,event_type,warehouse,barcode,item_code,
        item_name,qty_delta,stock_status_before,stock_status_after,actor_role,actor_ref,owner_role,owner_ref,
        source_type,source_id,source_line_ref,correlation_id,payload_json)
        SELECT 'reopen:'||event_id,'reopen:'||event_id,
            CASE WHEN event_type='split_produced' THEN 'stock_deleted' ELSE 'adjustment_increase' END,
            warehouse,barcode,item_code,item_name,-qty_delta,stock_status_after,
            CASE WHEN event_type='split_produced' THEN 'deleted' ELSE 'available' END,
            'tayyorlov_ishchisi',$2,'tayyorlov_masteri',$3,
            CASE WHEN event_type='split_produced' THEN 'stock_delete' ELSE 'system' END,
            $1,barcode,$1,jsonb_build_object('reversed_event_id',event_id,'reason_code','premature_split_completion')
        FROM mini_raw_material_events WHERE source_type='raw_material_split' AND source_id=$1")
        .bind(id).bind(worker).bind(master).execute(&mut **tx).await?;
    Ok(())
}
