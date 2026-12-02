use super::*;
use crate::core::calculate_orders::CalculateOrderTemplate;
use crate::core::formula::{ScannedRollSpec, match_scanned_roll};
use crate::db::postgres_calculate_material::PostgresCalculateMaterialStore;
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Transaction};

#[derive(Deserialize)]
pub struct Scope {
    pub order_id: String,
    pub apparatus: String,
    pub stage_node_id: String,
    #[serde(default)]
    pub history: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mark {
    pub session_id: String,
    pub layer: i32,
    pub expected_revision: i32,
    pub counter_mm: i64,
    pub barcode: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Roll {
    layer: i32,
    stock_id: String,
    barcode: String,
    material: String,
    micron: i32,
}

#[derive(Serialize, sqlx::FromRow)]
pub(crate) struct Reading {
    stage_node_id: String,
    session_id: String,
    layer: i32,
    revision: i32,
    counter_mm: i64,
    used_mm: Option<i64>,
    barcode: Option<String>,
    material: Option<String>,
    micron: Option<i32>,
    actor_ref: String,
    actor_name: String,
}

#[derive(Serialize)]
pub(crate) struct Journal {
    session_id: Option<String>,
    can_mount: bool,
    can_close: bool,
    rolls: Vec<Roll>,
    readings: Vec<Reading>,
}

fn db_error(error: sqlx::Error) -> ProductionMapError {
    tracing::error!(%error, "layer roll reading failed");
    ProductionMapError::StoreFailed
}

async fn rolls_tx(
    tx: &mut Transaction<'_, Postgres>,
    scope: &Scope,
) -> Result<Vec<Roll>, ProductionMapError> {
    let template: Option<serde_json::Value> = sqlx::query_scalar(
        "SELECT calculation_json FROM mini_orders WHERE id=$1 AND calculation_json IS NOT NULL",
    )
    .bind(&scope.order_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(db_error)?;
    let Some(template) = template else {
        return Ok(Vec::new());
    };
    let layers = serde_json::from_value::<CalculateOrderTemplate>(template)
        .map_err(|_| ProductionMapError::StoreFailed)?
        .effective_layers();
    if !layers.iter().any(|layer| layer.has_alternatives()) {
        return Ok(Vec::new());
    }
    let stocks: Vec<(String,String,String,String,Option<f64>,bool)> = sqlx::query_as(
        "SELECT s.id,s.barcode,coalesce(nullif(trim(s.item_code),''),a.item_code,''),
                coalesce(nullif(trim(s.item_name),''),a.payload_json->>'item_name',''),s.micron::float8,
                coalesce(m.execution_profile_json->>'operation'='print',false)
         FROM mini_raw_material_assignments a JOIN mini_raw_material_stock s ON lower(s.barcode)=lower(a.barcode)
         JOIN mini_apparatus m ON m.id=a.canonical_apparatus_id
         WHERE a.order_id=$1 AND a.canonical_apparatus_id=$2 AND s.status='in_use' AND s.reserved_order_id=$1
         ORDER BY s.barcode"
    ).bind(&scope.order_id).bind(&scope.apparatus).fetch_all(&mut **tx).await.map_err(db_error)?;
    if stocks.is_empty() {
        return Ok(Vec::new());
    }
    let catalog = PostgresCalculateMaterialStore::list_on(tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    Ok(stocks
        .into_iter()
        .filter_map(|(stock_id, barcode, item_code, item_name, micron, print)| {
            let (index, spec) = match_scanned_roll(
                &layers,
                &ScannedRollSpec {
                    item_code,
                    item_name,
                    micron,
                },
                &catalog,
                print,
            )?;
            Some(Roll {
                layer: i32::try_from(index + 1).ok()?,
                stock_id,
                barcode,
                material: if spec.material.is_empty() {
                    spec.material_id
                } else {
                    spec.material
                },
                micron: i32::try_from(spec.micron).ok()?,
            })
        })
        .collect())
}

async fn journal_tx(
    tx: &mut Transaction<'_, Postgres>,
    scope: &Scope,
    actor: &QueueActionActor,
) -> Result<Journal, ProductionMapError> {
    let stage = if !scope.history && scope.stage_node_id.is_empty() {
        sqlx::query_scalar::<_,String>("SELECT stage_node_id FROM mini_order_run_sessions WHERE order_id=$1 AND canonical_apparatus_id=$2 ORDER BY started_at DESC,session_id DESC LIMIT 1")
            .bind(&scope.order_id).bind(&scope.apparatus).fetch_optional(&mut **tx).await.map_err(db_error)?.unwrap_or_default()
    } else {
        scope.stage_node_id.clone()
    };
    let current: Option<(String,String,String,bool)> = sqlx::query_as(
        "SELECT s.session_id,s.status,s.worker_ref,
            q.state='in_progress' AND NOT EXISTS(SELECT 1 FROM mini_order_control_states c
              WHERE c.order_id=s.order_id AND (c.state<>'active' OR c.early_close IS NOT NULL))
            AND NOT EXISTS(SELECT 1 FROM mini_stage_order_controls c WHERE c.order_id=s.order_id
              AND c.stage_node_id=s.stage_node_id AND c.canonical_apparatus_id=s.canonical_apparatus_id
              AND (c.record_json->>'state'<>'active' OR coalesce(c.record_json->'early_close','null')<>'null'))
         FROM mini_order_run_sessions s JOIN mini_queue_states q USING(order_id,canonical_apparatus_id)
         WHERE s.order_id=$1 AND s.canonical_apparatus_id=$2 AND s.stage_node_id=$3
           AND s.status IN ('active','paused','roll_detached','frozen')
         ORDER BY s.started_at DESC,s.session_id DESC LIMIT 1"
    ).bind(&scope.order_id).bind(&scope.apparatus).bind(&stage)
    .fetch_optional(&mut **tx).await.map_err(db_error)?;
    // An assigned replacement can enter the final observed counter after a handoff.
    let can_close =
        !scope.history && current.is_some() && actor.role == "aparatchi" && !actor.ref_.is_empty();
    let can_mount = can_close
        && current
            .as_ref()
            .is_some_and(|(_, status, worker, allowed)| {
                status == "active" && worker == &actor.ref_ && *allowed
            });
    let readings = sqlx::query_as(
        "SELECT s.stage_node_id,r.session_id,r.layer,r.revision,r.counter_mm,r.barcode,r.material,r.micron,r.actor_ref,r.actor_name,
            CASE WHEN r.barcode IS NOT NULL THEN lead(r.counter_mm) OVER
                (PARTITION BY r.session_id,r.layer ORDER BY r.revision)-r.counter_mm END AS used_mm
         FROM mini_layer_roll_readings r JOIN mini_order_run_sessions s USING(session_id)
         WHERE s.order_id=$1 AND s.canonical_apparatus_id=$2 AND (s.stage_node_id=$3 OR $4)
         ORDER BY s.started_at,r.session_id,r.layer,r.revision"
    ).bind(&scope.order_id).bind(&scope.apparatus).bind(&stage).bind(scope.history)
    .fetch_all(&mut **tx).await.map_err(db_error)?;
    let rolls = if can_mount {
        rolls_tx(tx, scope).await?
    } else {
        vec![]
    };
    Ok(Journal {
        session_id: current.map(|c| c.0),
        can_mount,
        can_close,
        rolls,
        readings,
    })
}

impl PostgresProductionMapStore {
    pub(crate) async fn layer_roll_journal(
        &self,
        scope: &Scope,
        actor: &QueueActionActor,
        mark: Option<&Mark>,
    ) -> Result<Journal, ProductionMapError> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        if mark.is_some() {
            lock_order_and_apparatuses_tx(&mut tx, &scope.order_id, &[&scope.apparatus]).await?;
        } else {
            sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
        }
        let mut journal = journal_tx(&mut tx, scope, actor).await?;
        if let Some(mark) = mark {
            let stale = ProductionMapError::ProgressBatchCorrectionConflict;
            if mark.layer < 1
                || mark.expected_revision < 0
                || !(0..=9_000_000_000_000).contains(&mark.counter_mm)
            {
                return Err(ProductionMapError::ProgressInputInvalid);
            }
            let revision = mark
                .expected_revision
                .checked_add(1)
                .ok_or(ProductionMapError::ProgressInputInvalid)?;
            let mut entries = journal
                .readings
                .iter()
                .filter(|r| r.layer == mark.layer && r.session_id == mark.session_id);
            // The same observation after a lost response is safe even after another switch.
            if let Some(entry) = entries.clone().find(|r| r.revision == revision) {
                if entry.counter_mm == mark.counter_mm
                    && entry.barcode == mark.barcode
                    && entry.actor_ref == actor.ref_
                {
                    return Ok(journal);
                }
                return Err(stale);
            }
            if journal.session_id.as_ref() != Some(&mark.session_id) || !journal.can_close {
                return Err(stale);
            }
            let last = entries.next_back();
            if last.map_or(0, |r| r.revision) != mark.expected_revision {
                return Err(stale);
            }
            let mounted = last.and_then(|r| r.barcode.as_ref());
            if mounted == mark.barcode.as_ref()
                || (mounted.is_some() && last.is_some_and(|r| mark.counter_mm < r.counter_mm))
            {
                return Err(ProductionMapError::ProgressInputInvalid);
            }
            let next = match &mark.barcode {
                Some(barcode) if journal.can_mount => Some(
                    journal
                        .rolls
                        .iter()
                        .find(|r| r.layer == mark.layer && &r.barcode == barcode)
                        .ok_or(ProductionMapError::RawMaterialStockUnavailable)?,
                ),
                Some(_) => return Err(stale),
                None => None,
            };
            sqlx::query("INSERT INTO mini_layer_roll_readings(session_id,layer,revision,counter_mm,barcode,stock_id,material,micron,actor_ref,actor_name)
                VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)")
                .bind(&mark.session_id).bind(mark.layer).bind(revision).bind(mark.counter_mm)
                .bind(&mark.barcode).bind(next.map(|r|&r.stock_id)).bind(next.map(|r|&r.material))
                .bind(next.map(|r|r.micron)).bind(&actor.ref_).bind(&actor.display_name).execute(&mut *tx).await.map_err(db_error)?;
            journal = journal_tx(&mut tx, scope, actor).await?;
        }
        tx.commit().await.map_err(db_error)?;
        Ok(journal)
    }
}
