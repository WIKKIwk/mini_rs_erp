use super::{PostgresPreparationStore, RULON_GROUPS_SQL};
use crate::core::auth::models::Principal;
use crate::core::production_map::ApparatusQueuePolicy;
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

mod corrections;
pub(crate) use corrections::correct_main_work;

// Only for legacy receipts without a saved physical layout. Event order is
// stable even if workers scan the detached rolls in a different order.
pub(crate) const LEGACY_FEED: &str = "CASE WHEN jsonb_array_length(j.plan->'variants')>0 THEN (
    SELECT prior_m::text FROM (
        SELECT roll->>'barcode' AS barcode,
            sum((roll->>'metres')::numeric) OVER (ORDER BY e.revision, n ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING) AS prior_m
        FROM mini_preparation_cutting_events e
        CROSS JOIN LATERAL jsonb_array_elements(e.command->'recorded_rolls') WITH ORDINALITY AS recorded(roll,n)
        WHERE e.job_id=j.id AND roll->>'order_id' IS NULL
    ) measured WHERE measured.barcode=s.barcode
) END";

const JOB_FIELDS: &str = "j.id, j.status, j.worker_id, j.revision, j.plan,
    j.cancel_checkpoint IS NOT NULL AND j.status='in_progress' AND j.control_state='active'
        AND (j.cancel_checkpoint->>'session_id')=j.id::text || ':' || j.revision::text AS can_cancel_start,
    EXTRACT(EPOCH FROM j.submitted_at)::bigint AS submitted_at,
    EXTRACT(EPOCH FROM j.started_at)::bigint AS started_at,
    EXTRACT(EPOCH FROM j.completed_at)::bigint AS completed_at,
    COALESCE((SELECT sum((e.command->>'remainder_m')::double precision)
        FROM mini_preparation_cutting_events e WHERE e.job_id=j.id AND (e.action='remainder' OR (e.action='complete' AND e.revision<j.revision))), 0)
        AS reported_remainder_m,
    COALESCE((SELECT jsonb_object_agg(t.order_id,t.metres) FROM (
        SELECT e.command->>'remainder_order_id' AS order_id,
            sum((e.command->>'remainder_m')::numeric) AS metres
        FROM mini_preparation_cutting_events e WHERE e.job_id=j.id AND e.action IN ('remainder','complete')
          AND e.command->>'remainder_order_id' IS NOT NULL GROUP BY 1
    ) t), '{}'::jsonb) AS order_remainders,
    outputs.detached_rolls,
    j.roll_detached, j.control_state, j.control_note,
    CASE WHEN j.control_state = 'early_closed' THEN
        jsonb_build_object('rolls', outputs.detached_rolls, 'note', j.control_note, 'remainder_m', 0)
    ELSE (SELECT (e.command || jsonb_build_object(
        'rolls', outputs.detached_rolls || COALESCE(e.command->'recorded_rolls', e.command->'rolls'))) - 'recorded_rolls'
        FROM mini_preparation_cutting_events e
        WHERE e.job_id=j.id AND e.action='complete' AND e.revision=j.revision AND j.status='completed') END AS completion";

const JOB_TABLE: &str = "mini_preparation_cutting_jobs j
    CROSS JOIN LATERAL (
        SELECT COALESCE(jsonb_agg(roll.value ORDER BY e.revision, roll.ordinality), '[]'::jsonb)
            AS detached_rolls
        FROM mini_preparation_cutting_events e
        CROSS JOIN LATERAL jsonb_array_elements(COALESCE(e.command->'recorded_rolls', e.command->'rolls'))
            WITH ORDINALITY AS roll(value, ordinality)
        WHERE e.job_id=j.id AND ((e.action='pause' AND e.command->>'action'='detach_roll')
            OR (e.action='complete' AND e.revision<j.revision))
    ) outputs";

const QUEUE_ORDER: &str = "CASE
    WHEN j.status = 'in_progress' OR j.control_state IN ('freeze_requested','early_close_requested') THEN 0
    WHEN j.control_state = 'active' AND j.plan->>'preparation_formula' IS NOT NULL THEN 1
    ELSE 2 END, j.queue_position NULLS LAST, j.id";

#[derive(Serialize, sqlx::FromRow)]
pub(crate) struct CuttingJob {
    #[sqlx(skip)]
    #[serde(skip_serializing_if = "Option::is_none")]
    queue_allowed: Option<bool>,
    pub id: i64,
    status: String,
    can_cancel_start: bool,
    worker_id: Option<String>,
    pub(crate) revision: i64,
    plan: Json<CuttingPlan>,
    submitted_at: i64,
    started_at: Option<i64>,
    completed_at: Option<i64>,
    reported_remainder_m: f64,
    order_remainders: Json<BTreeMap<String, f64>>,
    detached_rolls: Json<Vec<Value>>,
    roll_detached: bool,
    control_state: String,
    control_note: String,
    completion: Option<Json<Value>>,
}

pub(crate) struct CuttingDaily {
    pub(crate) apparatus: Option<String>,
    pub(crate) jobs: Vec<CuttingJob>,
    pub(crate) splits: Vec<Value>,
}

pub(crate) struct AppliedCuttingCommand {
    pub job: CuttingJob,
    pub receipt_scope: Option<(String, String)>,
    pub label_barcode: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct CuttingWorkMap {
    pub(crate) jobs: Vec<CuttingJob>,
    pub(crate) sequence_version: String,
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

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingSeriyoEdit {
    revision: i64,
    from: String,
    to: String,
}

#[derive(Serialize)]
pub(crate) struct CompletedCuttingPage {
    jobs: Vec<CuttingJob>,
    next_before_id: Option<i64>,
}

fn sequence_version(team: i64, jobs: &[CuttingJob]) -> String {
    let mut hash = Sha256::new();
    hash.update(team.to_be_bytes());
    for job in jobs.iter().filter(|job| job.is_movable() || job.blocks_sequence()) {
        hash.update(job.id.to_be_bytes());
        hash.update([u8::from(job.blocks_sequence())]);
    }
    format!("{:x}", hash.finalize())
}

impl CuttingWorkMap {
    fn new(team: i64, jobs: Vec<CuttingJob>) -> Self {
        let sequence_version = sequence_version(team, &jobs);
        Self { jobs, sequence_version }
    }

}

async fn main_queue_policy(tx: &mut Transaction<'_, Postgres>, master: &str)
    -> Result<ApparatusQueuePolicy, PreparationError> {
    let settings: Option<Value> = sqlx::query_scalar(
        "SELECT settings_json FROM mini_preparation_apparatus_settings WHERE owner_ref=$1 FOR SHARE")
        .bind(master).fetch_optional(&mut **tx).await?;
    Ok(crate::core::preparation::queue_policy(&settings.unwrap_or_default(), "preparation"))
}

fn allowed_opening(policy: ApparatusQueuePolicy, occupied: Option<i64>, first: Option<i64>, id: i64) -> bool {
    match occupied {
        Some(current) => current == id,
        None => policy == ApparatusQueuePolicy::FreePick || first == Some(id),
    }
}

fn apply_queue_policy(jobs: &mut [CuttingJob], policy: ApparatusQueuePolicy) {
    let occupied = jobs.iter().find(|job| job.occupies_machine()).map(|job| job.id);
    let first = jobs.iter().find(|job| job.is_movable()).map(|job| job.id);
    for job in jobs {
        job.queue_allowed = Some(job.is_movable() && allowed_opening(policy, occupied, first, job.id));
    }
}

#[cfg(test)]
#[test]
fn main_queue_policy_free_pick_never_bypasses_occupied_machine() {
    use ApparatusQueuePolicy::*;
    assert!(allowed_opening(FreePick, None, Some(1), 2));
    assert!(!allowed_opening(StrictSequence, None, Some(1), 2));
    for policy in [FreePick, StrictSequence] {
        assert!(!allowed_opening(policy, Some(1), Some(2), 2));
        assert!(allowed_opening(policy, Some(1), Some(2), 1));
    }
}

impl CuttingJob {
    fn is_movable(&self) -> bool {
        self.control_state == "active"
            && matches!(self.status.as_str(), "pending" | "paused")
            && self.plan.preparation_formula.is_some()
    }

    fn blocks_sequence(&self) -> bool {
        self.status == "in_progress"
            || matches!(self.control_state.as_str(), "freeze_requested" | "early_close_requested")
    }

    fn occupies_machine(&self) -> bool {
        self.status == "in_progress" || (self.status == "paused" && !self.roll_detached)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CuttingControl {
    revision: i64,
    action: CuttingControlAction,
    #[serde(default)]
    reason: String,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum CuttingControlAction {
    Freeze,
    CancelFreeze,
    Unfreeze,
    CloseEarly,
    Cancel,
}

async fn cutting_formula_snapshot(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
    material: &str,
    variant: &str,
) -> Result<Value, PreparationError> {
    let (name, code, product): (String, String, String) = sqlx::query_as(
        "SELECT name, formula_code, product_code FROM mini_preparation_formula_variants
         WHERE id=$1 AND owner_ref=$2 AND catalog_source_id IS NULL AND archived_at IS NULL
           AND (lower(material_id)=lower($3) OR lower($3)=ANY(additional_material_ids))",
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
    previous_layout: Option<&crate::core::raw_material_split::guided::GuidedRoll>,
    excluding: Option<i64>,
) -> Result<CuttingPlan, PreparationError> {
    let settings = super::workers::locked_apparatus_settings(tx, master).await?;
    if request.mixed_materials && settings["cpp_apparatus_enabled"] != true {
        return Err(PreparationError::Invalid("Barchasi tabida bichish uchun CPP apparatni yoqing"));
    }
    let material = (!request.mixed_materials).then_some(request.material_id.as_str());
    let ids = request.orders.iter().map(|o| o.order_id.as_str()).collect::<Vec<_>>();
    super::cut_acknowledgements::lock_orders(tx, &ids).await?;
    let catalog = PostgresPreparationStore::order_list_catalog_tx(
        tx, master, "", true, material, true, Some(super::orders::Planning { excluding, only_ids: None, marked: false }),
    ).await?;
    let material_name: String = sqlx::query_scalar(
        "SELECT material_name FROM mini_preparation_material_responsibilities
         WHERE ($3::text IS NULL OR section_id=$3) AND principal_role='tayyorlov_masteri' AND principal_ref=$1 AND material_id=$2 FOR SHARE",
    ).bind(master).bind(&request.material_id)
        .bind(crate::db::postgres_preparation::sections::current_section()).fetch_optional(&mut **tx).await?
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
                    metres: *candidate.progress.remaining.get(&request.micron)?,
                },
            ))
        })
        .collect::<BTreeMap<_, _>>();
    let mut plan = request.resolve(material_name, &candidates, &settings, previous_layout)?;
    if let Some(warehouse) = request.warehouse.as_deref() {
        plan.warehouse = Some(cutting_warehouse(tx, master, Some(warehouse)).await?);
        cutting_receipt_item(tx, &plan).await?;
    }
    Ok(plan)
}

pub(super) const CUTTING_WAREHOUSE_SCOPE: &str = "FROM mini_warehouses w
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

pub(super) async fn cutting_warehouse(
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
    roll_item(tx, &plan.material_id, &plan.material_name).await
}

pub(super) async fn roll_item(
    tx: &mut Transaction<'_, Postgres>,
    material_id: &str,
    material_name: &str,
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
    .bind(material_id)
    .bind(material_name)
    .fetch_all(&mut **tx)
    .await?;
    match items.as_slice() {
        [(code, name)] => Ok((code.clone(), name.clone())),
        [(code, name), _] if code.trim().eq_ignore_ascii_case(material_id.trim()) => {
            Ok((code.clone(), name.clone()))
        }
        [] => Err(PreparationError::Invalid("Bichim xomashyosi Rulon katalogida topilmadi")),
        _ => Err(PreparationError::Invalid("Bichim xomashyosiga bir nechta Rulon kodi mos keldi")),
    }
}

// Wide rolls advance every lane. Direct receipts belong to an order, so
// share them across its unfinished lanes without consuming another order.
fn advance_lanes(targets: &mut BTreeMap<String, Vec<i64>>, order: Option<&str>, mut metres: i64) {
    if let Some(id) = order {
        let Some(lanes) = targets.get_mut(id) else { return };
        while metres > 0 {
            let count = lanes.iter().filter(|m| **m > 0).count() as i64;
            if count == 0 { break; }
            let share = metres / count;
            let extra = metres % count;
            for (i, left) in lanes.iter_mut().filter(|m| **m > 0).enumerate() {
                let take = (*left).min(share + i64::from((i as i64) < extra));
                *left -= take;
                metres -= take;
            }
        }
    } else {
        for left in targets.values_mut().flatten() {
            *left = (*left - metres).max(0);
        }
    }
}

#[test]
fn uneven_lane_receipts_keep_individual_limits_after_mixed_detachments() {
    let mut targets = BTreeMap::from([("a".into(), vec![5000, 3167, 3167, 3166])]);
    advance_lanes(&mut targets, None, 3100);
    advance_lanes(&mut targets, Some("a"), 300);
    assert_eq!(targets["a"], [1800, 0, 0, 0]);
    advance_lanes(&mut targets, None, 500);
    assert_eq!(targets["a"], [1300, 0, 0, 0]);
}

// Keep the measured web intact. These lane amounts describe its contents,
// not additional receipts or finished output from the downstream split.
fn manual_roll_tails(
    plan: &CuttingPlan,
    feed: i64,
    length: i64,
    direct: &BTreeMap<String, i64>,
    targets: &BTreeMap<String, Vec<i64>>,
) -> Result<Vec<Value>, PreparationError> {
    use crate::core::raw_material_split::guided::LaneOverrun;
    let mut tails = Vec::new();
    for variant in &plan.variants {
        let Some(id) = &variant.order_id else { continue };
        let order = plan.orders.iter().find(|o| &o.order_id == id)
            .ok_or(PreparationError::StoreFailed)?;
        let remaining = if let Some(i) = variant.lane_index {
            *targets.get(id).and_then(|lanes| lanes.get(i as usize))
                .ok_or(PreparationError::StoreFailed)?
        } else {
            let start = crate::core::quantity::erp_quantity_to_units(
                plan.parent_metres - variant.metres_per_lane,
            ).ok_or(PreparationError::StoreFailed)?;
            let issued = direct.get(id).copied().unwrap_or(0) / i64::from(variant.lanes);
            start.saturating_sub(feed).saturating_sub(issued).max(0)
        };
        if let Some(tail) = LaneOverrun::segment(remaining, 0, length) {
            tails.push(json!({
                "order_id": id, "code": order.code, "lane_index": variant.lane_index,
                "lanes": variant.lanes, "metres": tail.metres, "after_m": tail.after_m,
            }));
        }
    }
    Ok(tails)
}

#[test]
fn manual_roll_tails_use_the_actual_feed_of_each_roll() {
    let plan: CuttingPlan = serde_json::from_value(json!({
        "manual_cut":true,"material_id":"film","material_name":"Film","micron":12,
        "parent_metres":20000,"width_mm":2400,"extra_width_mm":0,"roll_limit_m":5000,
        "orders":[{"order_id":"zakaz-a","code":"A","title":"Film A","lanes":1,"width_mm":1200,"metres":14000},
                  {"order_id":"zakaz-b","code":"B","title":"Film B","lanes":1,"width_mm":1200,"metres":20000}],
        "variants":[{"order_id":"zakaz-a","lanes":1,"width_mm":1200,"metres_per_lane":6000}]
    })).unwrap();
    let m = 1_000_000;
    let roll = |offset: i64, length: i64| manual_roll_tails(&plan, offset*m, length*m,
        &BTreeMap::new(), &BTreeMap::new()).unwrap();
    assert!(roll(0, 5000).is_empty());
    assert!(roll(5000, 5000).is_empty());
    let third = roll(10000, 5000);
    assert_eq!(third.len(), 1);
    assert_eq!(third[0]["order_id"], "zakaz-a");
    assert_eq!(third[0]["after_m"], "4000.000000");
    assert_eq!(third[0]["metres"], "1000.000000");
    assert_eq!(roll(15000, 5000)[0]["metres"], "5000.000000");
    assert!(roll(9000, 5000).is_empty());
    assert_eq!(roll(9500, 5000)[0]["metres"], "500.000000");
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
    // Earlier detachments (including a reopened completion) have already used
    // the first metres of every lane. The individual QR starts at this offset.
    let units = |m| crate::core::quantity::erp_quantity_to_units(m)
        .ok_or(PreparationError::Invalid("Rulon metraji noto‘g‘ri"));
    let mut feed = 0_i64;
    let mut direct = BTreeMap::<String, i64>::new();
    let mut targets = BTreeMap::new();
    for order in &plan.orders {
        for variant in plan.variants.iter().filter(|v| v.order_id.as_ref() == Some(&order.order_id)) {
            if let Some(index) = variant.lane_index {
                let parent = units(plan.parent_metres)?;
                let lengths = targets.entry(order.order_id.clone())
                    .or_insert_with(|| vec![parent; order.dimensions.lanes as usize]);
                lengths[index as usize] = units(plan.parent_metres - variant.metres_per_lane)?;
            }
        }
    }
    for saved in &job.detached_rolls.0 {
        let Some(m) = saved["metres"].as_f64() else { continue };
        advance_lanes(&mut targets, saved["order_id"].as_str(), units(m)?);
        let used = match saved["order_id"].as_str() {
            Some(id) => direct.entry(id.into()).or_default(),
            None => &mut feed,
        };
        *used = used.saturating_add(units(m)?);
    }
    for roll in &command.rolls {
        let width = roll
            .width_mm
            .and_then(positive_erp_quantity)
            .ok_or(PreparationError::Invalid("Keng rulon eni noto‘g‘ri"))?;
        let kg = roll.kg.and_then(positive_erp_quantity).ok_or(PreparationError::Invalid("Sof kg noto‘g‘ri"))?;
        let metres = positive_erp_quantity(roll.metres).ok_or(PreparationError::Invalid("Metraj noto‘g‘ri"))?;
        let length = units(metres)?;
        let mut assignment = json!({"preparation_formula": plan.preparation_formula});
        if let Some(id) = &roll.order_id {
            let order = plan.orders.iter().find(|order| &order.order_id == id)
                .ok_or(PreparationError::Invalid("Buyurtma bu bichimga kirmaydi"))?;
            if positive_erp_quantity(order.dimensions.width_mm) != Some(width) {
                return Err(PreparationError::Invalid("Rulon eni tanlangan buyurtmaga mos emas"));
            }
            assignment["order_id"] = json!(id);
            if plan.variants.iter().any(|v| v.order_id.as_ref() == Some(id)) {
                let issued = direct.entry(id.clone()).or_default();
                let covered = if let Some(lanes) = targets.get(id) {
                    units(order.dimensions.metres)? - lanes.iter().sum::<i64>()
                } else {
                    feed.saturating_mul(i64::from(order.dimensions.lanes)).saturating_add(*issued)
                };
                if let Some(tail) = crate::core::raw_material_split::guided::LaneOverrun::segment(
                    units(order.dimensions.metres)?, covered, length,
                ) {
                    assignment["astatka"] = json!({"order_id":id,"code":order.code,"metres":tail.metres});
                }
                *issued = issued.saturating_add(length);
            }
        } else if let Some(mut layout) = plan.guided_roll.clone() {
            layout.setup.use_preparation_apparatus();
            // Direct order rolls use that order's allocation, not the feed of
            // unrelated parallel lanes. Share the deduction over its frames.
            let has_overrun = layout.lanes.iter().any(|lane| lane.astatka.is_some());
            if has_overrun && !direct.is_empty() {
                for order in &plan.orders {
                    let Some(issued) = direct.get(&order.order_id) else { continue };
                    let count = i64::from(order.dimensions.lanes);
                    let remaining = (units(order.dimensions.metres)? - issued).max(0);
                    for (i, lane) in layout.lanes.iter_mut().filter(|l| l.order_id == order.order_id).enumerate() {
                        if let Some(lanes) = targets.get(&order.order_id) {
                            lane.astatka = crate::core::raw_material_split::guided::LaneOverrun::segment(
                                feed.saturating_add(lanes[i]), 0, feed.saturating_add(length),
                            );
                            continue;
                        }
                        if let Some(tail) = &mut lane.astatka {
                            let share = remaining / count + i64::from((i as i64) < remaining % count);
                            tail.after_m = crate::core::preparation::decimal_text(share);
                        }
                    }
                }
            }
            let physical = layout.segment(feed, length)
                .map_err(|_| PreparationError::Invalid("Rulon astatka metraji noto‘g‘ri"))?;
            if has_overrun {
                physical.cut(&crate::core::preparation::decimal_text(units(width)?)).map_err(|_| {
                    PreparationError::Invalid("Rulon eni Rezka sxemasiga mos emas")
                })?;
            }
            assignment["guided_roll"] = json!(physical);
        }
        if roll.order_id.is_none() && (plan.manual_cut || plan.guided_roll.is_some()) {
            if plan.manual_cut {
                assignment["lane_astatka"] = json!(manual_roll_tails(plan, feed, length, &direct, &targets)?);
            }
            feed = feed.saturating_add(length);
        }
        advance_lanes(&mut targets, roll.order_id.as_deref(), length);
        let actual_astatka = assignment.get("astatka").cloned();
        let lane_astatka = assignment.get("lane_astatka").cloned();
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
        let mut actual = json!({
            "width_mm": width,
            "metres": metres, "kg": kg, "barcode": barcode, "order_id": roll.order_id,
        });
        if let Some(tail) = actual_astatka {
            actual["astatka"] = tail;
        }
        if let Some(tails) = lane_astatka {
            actual["lane_astatka"] = tails;
        }
        recorded.push(actual);
    }
    Ok((master, warehouse, recorded))
}

fn replace_seriyo(lines: &mut [Value], from: &str, to: &str, name: &str) -> bool {
    let mut replaced = false;
    for line in lines {
        if line["item_code"].as_str().is_some_and(|code| code.eq_ignore_ascii_case(from)) {
            line["item_code"] = json!(to);
            line["name"] = json!(name);
            replaced = true;
        }
    }
    replaced
}

async fn save_cutting_plan(
    tx: &mut Transaction<'_, Postgres>,
    job: &CuttingJob,
    master: &str,
    request_id: &str,
    request: &Value,
    before: Value,
    after: Value,
) -> Result<(), PreparationError> {
    let revision = job.revision + 1;
    sqlx::query("UPDATE mini_preparation_cutting_jobs SET plan=$2,revision=$3 WHERE id=$1")
        .bind(job.id).bind(&after).bind(revision).execute(&mut **tx).await?;
    sqlx::query(
        "INSERT INTO mini_preparation_cutting_plan_edits
            (job_id,revision,master_ref,request_id,request_json,before_plan,after_plan)
         VALUES ($1,$2,$3,$4,$5,$6,$7)",
    ).bind(job.id).bind(revision).bind(master).bind(request_id).bind(request)
        .bind(before).bind(after).execute(&mut **tx).await?;
    Ok(())
}

fn require_pending_edit(job: &CuttingJob) -> Result<(), PreparationError> {
    if job.status == "pending" && job.control_state == "active" {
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
        let mut plan = resolve_cutting_plan(&mut tx, master, &request, None, legacy_job).await?;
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
        if job.plan.mixed_materials != edit.plan.mixed_materials
            || job.plan.manual_cut != edit.plan.manual_cut
        {
            return Err(changed());
        }
        let mut plan = resolve_cutting_plan(&mut tx, master, &edit.plan, job.plan.guided_roll.as_ref(), Some(id)).await?;
        if job.plan.guided_roll.is_some() && plan.guided_roll.is_none() {
            return Err(PreparationError::Invalid("Mavjud Rezka sxemasi kamida ikkita mos kadr talab qiladi"));
        }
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
        save_cutting_plan(&mut tx, &job, master, &edit.plan.request_id, &request,
            previous_plan, next_plan).await?;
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
        Ok(self.worker_window(worker, None).await?.1)
    }

    pub(crate) async fn worker_window(
        &self, worker: &str, history: Option<(&str, Option<i64>)>,
    ) -> Result<(i64, CuttingQueue, Vec<CuttingJob>), PreparationError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ").execute(&mut *tx).await?;
        let team = worker_team(&mut tx, worker).await?;
        let master = cutting_team_master(&mut tx, team).await?;
        let warehouses = sqlx::query_as(&format!(
            "SELECT w.id,w.name {CUTTING_WAREHOUSE_SCOPE} ORDER BY lower(w.name),w.id",
        ))
        .bind(&master)
        .fetch_all(&mut *tx)
        .await?;
        let mut jobs = read_queue(&mut tx, team).await?;
        apply_queue_policy(&mut jobs, main_queue_policy(&mut tx, &master).await?);
        let completed = match history {
            Some((search, limit)) => read_history(&mut tx, team, search, limit).await?,
            None => Vec::new(),
        };
        tx.commit().await?;
        Ok((team, CuttingQueue { jobs, warehouses }, completed))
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

    pub(crate) async fn cutting_live_team(
        &self,
        actor: &str,
        worker: bool,
    ) -> Result<i64, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = if worker {
            worker_team(&mut tx, actor).await?
        } else {
            super::workers::lock_master_team(&mut tx, actor).await?
        };
        tx.commit().await?;
        Ok(team)
    }

    pub(crate) async fn cutting_live_map(&self, team: i64) -> Result<CuttingWorkMap, PreparationError> {
        let mut tx = self.pool.begin().await?;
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
        if sequence_version(team, &jobs) != command.sequence_version {
            return Err(PreparationError::Conflict("Bichim navbati o‘zgardi. Qayta urinib ko‘ring."));
        }
        let moved = command.job_id.to_string();
        if !jobs.iter().any(|job| job.id == command.job_id && job.is_movable()) {
            return Err(PreparationError::Invalid("Bu bichimning o‘rnini o‘zgartirib bo‘lmaydi."));
        }
        if command.before_id.is_some_and(|id| id == command.job_id ||
            !jobs.iter().any(|job| job.id == id && job.is_movable())) {
            return Err(PreparationError::Invalid("Navbatdagi bichim topilmadi."));
        }
        let current = jobs.iter()
            .filter(|job| job.is_movable() || job.blocks_sequence())
            .map(|job| job.id.to_string()).collect::<Vec<_>>();
        let barriers = jobs.iter().filter(|job| job.blocks_sequence())
            .map(|job| (job.id.to_string(), "in_progress".into())).collect();
        let mut requested = current.clone();
        requested.retain(|id| *id != moved);
        let before = command.before_id.map(|id| id.to_string());
        let to = before.as_ref().and_then(|id| requested.iter().position(|row| row == id))
            .unwrap_or(requested.len());
        requested.insert(to, moved.clone());
        let saved = crate::core::production_map::nearest_allowed_sequence(
            &current, &requested, &moved, &barriers, &Default::default(),
        ).map_err(|_| PreparationError::Conflict("Ishdagi bichimdan oldinga surib bo‘lmaydi."))?;
        if saved == current {
            tx.commit().await?;
            return Ok(CuttingWorkMap::new(team, jobs));
        }
        // Carry the running row's priority through to its later pause as well.
        let ids_by_key = jobs.iter().map(|job| (job.id.to_string(), job.id)).collect::<BTreeMap<_, _>>();
        let ids = saved.iter().map(|id| ids_by_key[id]).collect::<Vec<_>>();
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

    pub(crate) async fn replace_cutting_seriyo(
        &self,
        master: &str,
        id: i64,
        edit: CuttingSeriyoEdit,
    ) -> Result<CuttingJob, PreparationError> {
        let mut tx = self.formula_write_transaction(master).await?;
        super::workers::require_worker_settings(&mut tx, master).await?;
        let team = super::workers::lock_master_team(&mut tx, master).await?;
        lock_team_queue(&mut tx, team).await?;
        let job = read_job(&mut tx, team, id).await?;
        require_pending_edit(&job)?;
        if job.revision != edit.revision {
            return Err(changed());
        }
        let from = edit.from.trim();
        let to = edit.to.trim();
        if from.is_empty() || to.is_empty() || from.eq_ignore_ascii_case(to) {
            return Err(PreparationError::Invalid("Boshqa seriyoni tanlang."));
        }
        let name = super::material_name(&mut tx, master, to).await?;
        let mut plan = job.plan.0.clone();
        let snapshot = plan.preparation_formula.as_mut()
            .ok_or(PreparationError::Invalid("Shnek formulasi biriktirilmagan."))?;
        let mut replaced = false;
        if let Some(formulas) = snapshot.get_mut("formulas").and_then(Value::as_array_mut) {
            for formula in formulas {
                if let Some(lines) = formula.get_mut("lines").and_then(Value::as_array_mut) {
                    replaced |= replace_seriyo(lines, from, to, &name);
                }
            }
        }
        if let Some(additives) = snapshot.get_mut("additives").and_then(Value::as_array_mut) {
            replaced |= replace_seriyo(additives, from, to, &name);
        }
        if !replaced {
            return Err(PreparationError::Invalid("Tanlangan seriyo rulon retseptida topilmadi."));
        }
        super::formula_print_snapshot::validate_print_recipe(snapshot)?;
        let (previous, next) = (serde_json::to_value(&job.plan.0).expect("saved cutting plan"),
            serde_json::to_value(&plan).expect("validated cutting plan"));
        let revision = job.revision + 1;
        save_cutting_plan(&mut tx, &job, master, &format!("seriyo-{revision}"), &json!(edit), previous, next).await?;
        let result = read_job(&mut tx, team, id).await?;
        tx.commit().await?;
        Ok(result)
    }

    pub(crate) async fn control_cutting_job(
        &self,
        master: &str,
        id: i64,
        command: CuttingControl,
    ) -> Result<CuttingJob, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let team = super::workers::lock_master_team(&mut tx, master).await?;
        lock_team_queue(&mut tx, team).await?;
        let job = read_job(&mut tx, team, id).await?;
        if job.revision != command.revision || job.status == "completed" {
            return Err(changed());
        }

        let reason = if matches!(command.action, CuttingControlAction::CloseEarly) {
            command.reason.trim()
        } else {
            ""
        };
        if matches!(command.action, CuttingControlAction::Freeze | CuttingControlAction::CloseEarly)
            && job.occupies_machine() && job.plan.preparation_formula.is_none()
        {
            return Err(PreparationError::Conflict(
                "Formulasiz bichimni ishchi yakunlashi kerak.",
            ));
        }
        let next = match command.action {
            CuttingControlAction::Freeze if job.control_state == "active" => {
                if job.occupies_machine() { "freeze_requested" } else { "frozen" }
            }
            CuttingControlAction::CancelFreeze if job.control_state == "freeze_requested" => "active",
            CuttingControlAction::Unfreeze if job.control_state == "frozen" => "active",
            CuttingControlAction::CloseEarly if job.control_state == "active" && job.status != "pending" => {
                if reason.is_empty() || reason.chars().count() > 2000 {
                    return Err(PreparationError::Invalid("Erta yopish sababini kiriting (1–2000 belgi)."));
                }
                if job.occupies_machine() { "early_close_requested" } else { "early_closed" }
            }
            CuttingControlAction::Cancel if job.control_state == "active" && job.status == "pending" => "cancelled",
            _ => return Err(changed()),
        };

        let revision = job.revision + 1;
        sqlx::query(
            "UPDATE mini_preparation_cutting_jobs SET control_state=$2, control_note=$3, revision=$4,
                status=CASE WHEN $2='early_closed' THEN 'completed' ELSE status END,
                completed_at=CASE WHEN $2='early_closed' THEN clock_timestamp() ELSE completed_at END
             WHERE id=$1",
        ).bind(id).bind(next).bind(reason).bind(revision).execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO mini_preparation_cutting_events (job_id,revision,request_id,action,command)
             VALUES ($1,$2,$3,'master_control',$4)",
        ).bind(id).bind(revision)
            .bind(format!("master-control-{revision}"))
            .bind(json!({"master_ref":master,"action":command.action,"state":next,"reason":reason}))
            .execute(&mut *tx).await?;
        let result = read_job(&mut tx, team, id).await?;
        tx.commit().await?;
        Ok(result)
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
        let jobs = read_history(&mut tx, team, search, limit).await?;
        tx.commit().await?;
        Ok(jobs)
    }

    pub(crate) async fn cutting_daily(
        &self,
        worker: &str,
        day: chrono::NaiveDate,
    ) -> Result<CuttingDaily, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let (team, apparatus, binding) = super::workers::lock_worker_membership(&mut tx, worker).await?;
        if let Some(stage @ ("large" | "small")) = apparatus.as_deref() {
            let master = cutting_team_master(&mut tx, team).await?;
            let settings = super::workers::locked_apparatus_settings(&mut tx, &master).await?;
            let setup = super::workers::configured_rezka(&settings)
                .ok_or(PreparationError::Forbidden)?;
            let machine = if stage == "large" { setup.large } else { setup.small };
            // The workspace snapshot is limited to recent operations. Read the entire day.
            let splits = sqlx::query_scalar(
                "SELECT response_json || jsonb_build_object('created_at', created_at)
                 FROM mini_current_raw_material_splits
                 WHERE owner_role='tayyorlov_ishchisi' AND owner_ref=$1
                   AND created_at >= ($2::text::date::timestamp AT TIME ZONE 'Asia/Tashkent')
                   AND created_at < (($2::text::date + 1)::timestamp AT TIME ZONE 'Asia/Tashkent')
                   AND response_json->>'apparatus'=$3
                 ORDER BY created_at DESC, id DESC",
            )
            .bind(worker)
            .bind(day.to_string())
            .bind(binding.unwrap_or(machine.apparatus_id))
            .fetch_all(&mut *tx)
            .await?;
            tx.commit().await?;
            return Ok(CuttingDaily { apparatus, jobs: Vec::new(), splits });
        }
        let jobs = sqlx::query_as(&format!(
            "SELECT {JOB_FIELDS} FROM {JOB_TABLE}
             WHERE j.worker_id=$1 AND j.status='completed'
               AND j.completed_at >= ($2::text::date::timestamp AT TIME ZONE 'Asia/Tashkent')
               AND j.completed_at < (($2::text::date + 1)::timestamp AT TIME ZONE 'Asia/Tashkent')
             ORDER BY j.completed_at DESC, j.id DESC"
        ))
        .bind(worker)
        .bind(day.to_string())
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(CuttingDaily { apparatus, jobs, splits: Vec::new() })
    }

    pub(crate) async fn daily_cutting_remainders(
        &self,
        worker: &str,
        day: chrono::NaiveDate,
    ) -> Result<Vec<Value>, PreparationError> {
        Ok(sqlx::query_scalar(
            "WITH remainders AS (
                SELECT e.created_at, 'Rulon #'||e.job_id AS reference,
                       j.plan->>'material_name' AS detail, e.command->>'remainder_order_id' AS order_id,
                       CASE e.action WHEN 'complete' THEN 'Yakuniy astatka' ELSE 'Astatka topshirish' END AS reason,
                       (e.command->>'remainder_m')::numeric AS quantity
                  FROM mini_preparation_cutting_events e
                  JOIN mini_preparation_cutting_jobs j ON j.id=e.job_id
                 WHERE e.worker_id=$1 AND e.action IN ('remainder','complete')
                UNION ALL
                SELECT e.created_at, roll->>'barcode', roll#>>'{astatka,code}', roll#>>'{astatka,order_id}',
                       'Tayyorlov astatkasi', (roll#>>'{astatka,metres}')::numeric
                  FROM mini_preparation_cutting_events e
                  CROSS JOIN LATERAL jsonb_array_elements(e.command->'recorded_rolls') roll
                 WHERE e.worker_id=$1 AND roll ? 'astatka'
                UNION ALL
                SELECT s.created_at, roll->>'barcode', roll#>>'{astatka,code}', roll#>>'{astatka,order_id}',
                       'Rezka astatkasi', (roll#>>'{astatka,metres}')::numeric
                  FROM mini_current_raw_material_splits s
                  CROSS JOIN LATERAL jsonb_array_elements(s.response_json->'outputs') roll
                 WHERE s.owner_role='tayyorlov_ishchisi' AND s.owner_ref=$1 AND roll ? 'astatka'
             )
             SELECT jsonb_build_object('reference',reference,'detail',detail,'order_id',order_id,
                      'reason',reason,'quantity',quantity,'recorded_at',floor(extract(epoch FROM created_at))::bigint)
               FROM remainders WHERE quantity>0
                AND created_at >= ($2::text::date::timestamp AT TIME ZONE 'Asia/Tashkent')
                AND created_at < (($2::text::date + 1)::timestamp AT TIME ZONE 'Asia/Tashkent')
              ORDER BY created_at DESC, reference DESC",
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
        command.validate_for_plan(!job.detached_rolls.is_empty(), &job.plan)?;
        if job.revision != command.revision {
            return Err(changed());
        }
        if job.roll_detached && (command.action == CuttingAction::DetachRoll || !command.rolls.is_empty()) {
            return Err(PreparationError::Conflict(
                "Rulonlar yechilgan. Yangi rulonlarni yozish uchun ishni davom ettiring.",
            ));
        }
        let detach = command.action == CuttingAction::DetachRoll;
        let releasing = matches!(job.control_state.as_str(), "freeze_requested" | "early_close_requested");
        if job.control_state != "active" && !(releasing && detach) {
            return Err(changed());
        }
        let mut next = command.action.next(&job.status).ok_or_else(changed)?;
        let mut control = job.control_state.as_str();
        if detach && releasing {
            if control == "early_close_requested" {
                next = "completed";
                control = "early_closed";
            } else {
                control = "frozen";
            }
        }
        let opening = matches!(command.action, CuttingAction::Start | CuttingAction::Resume);
        if job.plan.preparation_formula.is_none() && (opening || !command.rolls.is_empty()) {
            return Err(PreparationError::Conflict("Shnek formulasi biriktirilmagan."));
        }
        if opening {
            let master = cutting_team_master(&mut tx, team).await?;
            let mut queue = read_queue(&mut tx, team).await?;
            apply_queue_policy(&mut queue, main_queue_policy(&mut tx, &master).await?);
            if !queue.iter().any(|job| job.id == id && job.queue_allowed == Some(true)) {
                return Err(PreparationError::Conflict("Avval navbat boshidagi bichimni tugating."));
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
                completed_at=CASE WHEN $2='completed' THEN clock_timestamp() ELSE NULL END,
                roll_detached=$5, control_state=$6, cancel_checkpoint=NULL WHERE id=$1",
        ).bind(id).bind(next).bind(revision).bind(worker_ref)
            .bind(next == "paused" && (detach || job.roll_detached)).bind(control)
            .execute(&mut *tx).await?;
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
        if command.action == CuttingAction::Start {
            corrections::capture_start(&mut tx, id, revision, worker_ref).await?;
        }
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
    let (team, apparatus, _) = super::workers::lock_worker_membership(tx, worker).await?;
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
         WHERE j.team_id=$1 AND j.status <> 'completed' AND j.control_state <> 'cancelled' ORDER BY {QUEUE_ORDER}"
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

async fn read_history(tx: &mut Transaction<'_, Postgres>, team: i64, search: &str, limit: Option<i64>)
    -> Result<Vec<CuttingJob>, PreparationError> {
        sqlx::query_as(&format!(
            "SELECT {JOB_FIELDS} FROM {JOB_TABLE}
             LEFT JOIN LATERAL (
                 SELECT e.created_at FROM mini_preparation_cutting_events e
                 WHERE e.job_id = j.id AND e.action IN ('pause', 'complete') AND e.command->>'action' IS DISTINCT FROM 'cancel_start'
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
        .fetch_all(&mut **tx)
        .await.map_err(Into::into)
}
