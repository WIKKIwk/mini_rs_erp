use std::collections::BTreeMap;

use sqlx::PgPool;

use crate::core::apparatus_standard::ApparatusId;
use crate::core::production_map::{
    CompletedQueueOrder, CompletedQueueOrderStatus, OrderProgressBatch, OrderRunSession,
    ProductionMapError, ProductionOrderLogEntry,
};

use super::progress_helpers::{
    ProgressBatchRow, ProgressSessionRow, QueueActionLogRow, progress_batch_from_row,
    progress_session_from_row, queue_action_log_from_row,
};


pub(super) async fn load_completed_queue_orders_for_actor(
    pool: &PgPool,
    actor_ref: &str,
    limit: usize,
) -> Result<Vec<CompletedQueueOrder>, ProductionMapError> {
    let actor_ref = actor_ref.trim();
    if actor_ref.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    load_completed_queue_orders(pool, Some(actor_ref), None, limit).await
}

pub(super) async fn load_completed_queue_orders_for_apparatuses(
    pool: &PgPool,
    apparatuses: &[String],
    limit: usize,
) -> Result<Vec<CompletedQueueOrder>, ProductionMapError> {
    let scope = apparatuses.iter().map(|id| ApparatusId::new(id.trim().to_string())
        .map(|id| id.to_string()).map_err(|_| ProductionMapError::StoreFailed))
        .collect::<Result<std::collections::BTreeSet<_>, _>>()?
        .into_iter().collect::<Vec<_>>();
    if scope.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    load_completed_queue_orders(pool, None, Some(&scope), limit).await
}

async fn load_completed_queue_orders(
    pool: &PgPool,
    actor_ref: Option<&str>,
    apparatuses: Option<&[String]>,
    limit: usize,
) -> Result<Vec<CompletedQueueOrder>, ProductionMapError> {
    // The explicit "all" worker window uses MAX; SQL LIMIT NULL is unbounded.
    // Keep the existing cap for ordinary bounded history callers.
    let limit = (limit != usize::MAX).then(|| i64::try_from(limit.min(500)).unwrap_or(500));
    let rows = sqlx::query_as::<_, (String, String, String, i64)>(
        "WITH latest_actor_history AS (
            SELECT DISTINCT ON (order_id, canonical_apparatus_id)
                id,
                order_id,
                canonical_apparatus_id AS apparatus_id,
                created_at,
                CASE
                    WHEN action = 'freeze' THEN 'frozen'
                    WHEN action = 'complete' AND to_state = 'completed'
                        THEN 'completed'
                    ELSE 'in_progress'
                END AS history_status
            FROM mini_queue_action_events
            WHERE ($1::text IS NOT NULL OR $2::text[] IS NOT NULL)
              AND ($1::text IS NULL OR actor_ref = $1)
              AND ($2::text[] IS NULL OR canonical_apparatus_id = ANY($2))
              AND (
                  action IN ('pause', 'freeze', 'detach_roll', 'roll_complete', 'complete')
                  OR (action = 'resume' AND payload_json->>'event' = 'reactivation')
              )
              AND COALESCE(payload_json->>'completion_request', 'false') <> 'true'
            ORDER BY order_id, canonical_apparatus_id, created_at DESC, id DESC
         )
         SELECT order_id, apparatus_id, history_status,
                EXTRACT(EPOCH FROM created_at)::bigint AS completed_at_unix
         FROM latest_actor_history
         WHERE history_status <> 'frozen'
         ORDER BY created_at DESC, id DESC
         LIMIT $3",
    )
    .bind(actor_ref)
    .bind(apparatuses)
    .bind(limit)
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;

    Ok(rows
        .into_iter()
        .map(
            |(order_id, apparatus, completion_status, completed_at_unix)| CompletedQueueOrder {
                apparatus,
                order_id,
                completed_at_unix,
                status: if completion_status == "completed" {
                    CompletedQueueOrderStatus::Completed
                } else {
                    CompletedQueueOrderStatus::InProgress
                },
                issue_note: String::new(),
            },
        )
        .collect())
}

pub(super) async fn load_queue_action_logs_for_orders(
    pool: &PgPool,
    order_ids: &[String],
) -> Result<BTreeMap<String, Vec<ProductionOrderLogEntry>>, ProductionMapError> {
    let order_ids = order_ids
        .iter()
        .map(|order_id| order_id.trim().to_string())
        .filter(|order_id| !order_id.is_empty())
        .collect::<Vec<_>>();
    if order_ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let rows = sqlx::query_as::<_, QueueActionLogRow>(
        "SELECT event_id, canonical_apparatus_id AS apparatus, order_id,
                stage_node_id,
                action, from_state, to_state,
                actor_role, actor_ref, actor_display_name,
                EXTRACT(EPOCH FROM created_at)::bigint AS created_at_unix,
                COALESCE((payload_json->>'completed_with_issue')::boolean, false) AS completed_with_issue,
                COALESCE(payload_json->>'issue_note', '') AS issue_note,
                payload_json->'zero_output_waste' AS zero_output_waste
         FROM mini_queue_action_events
         WHERE order_id = ANY($1)
         ORDER BY created_at ASC, id ASC",
    )
    .bind(&order_ids)
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let mut logs: BTreeMap<String, Vec<ProductionOrderLogEntry>> = BTreeMap::new();
    for row in rows {
        let entry = queue_action_log_from_row(row)?;
        logs.entry(entry.order_id.clone()).or_default().push(entry);
    }
    Ok(logs)
}

/// Keep the audit table intact while avoiding a transfer/decoding of every
/// historical event whenever a worker's current queue is rebuilt.
pub(super) async fn load_queue_snapshot_logs_for_orders<'a>(
    executor: impl sqlx::PgExecutor<'a>,
    order_ids: &[String],
) -> Result<BTreeMap<String, Vec<ProductionOrderLogEntry>>, ProductionMapError> {
    let order_ids = order_ids
        .iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    if order_ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let rows = sqlx::query_as::<_, QueueActionLogRow>(
        "WITH candidates AS MATERIALIZED (
             SELECT id,order_id,stage_node_id,action,to_state,created_at
             FROM mini_queue_action_events WHERE order_id=ANY($1)
         ), snapshot_ids AS (
             (SELECT DISTINCT ON (order_id,stage_node_id) id
              FROM candidates ORDER BY order_id,stage_node_id,created_at DESC,id DESC)
             UNION
             (SELECT DISTINCT ON (order_id,stage_node_id) id
              FROM candidates WHERE action='freeze' AND to_state='frozen'
              ORDER BY order_id,stage_node_id,created_at DESC,id DESC)
         )
         SELECT event.event_id,event.canonical_apparatus_id AS apparatus,event.order_id,
                event.stage_node_id,event.action,event.from_state,event.to_state,
                event.actor_role,event.actor_ref,event.actor_display_name,
                EXTRACT(EPOCH FROM event.created_at)::bigint AS created_at_unix,
                COALESCE((event.payload_json->>'completed_with_issue')::boolean,false) AS completed_with_issue,
                COALESCE(event.payload_json->>'issue_note','') AS issue_note,
                event.payload_json->'zero_output_waste' AS zero_output_waste
         FROM mini_queue_action_events event JOIN snapshot_ids USING (id)
         ORDER BY event.created_at ASC,event.id ASC",
    )
    .bind(&order_ids)
    .fetch_all(executor)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let mut logs: BTreeMap<String, Vec<ProductionOrderLogEntry>> = BTreeMap::new();
    for row in rows {
        let entry = queue_action_log_from_row(row)?;
        logs.entry(entry.order_id.clone()).or_default().push(entry);
    }
    Ok(logs)
}

pub(super) async fn load_queue_action_logs_for_worker(
    pool: &PgPool,
    worker_refs: &[String],
    _worker_display_name: &str,
    limit: usize,
) -> Result<Vec<ProductionOrderLogEntry>, ProductionMapError> {
    let worker_refs = normalized_refs(worker_refs);
    if worker_refs.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let limit = i64::try_from(limit.min(500)).unwrap_or(500);
    let rows = sqlx::query_as::<_, QueueActionLogRow>(
        "SELECT event_id, canonical_apparatus_id AS apparatus, order_id,
                stage_node_id,
                action, from_state, to_state,
                actor_role, actor_ref, actor_display_name,
                EXTRACT(EPOCH FROM created_at)::bigint AS created_at_unix,
                COALESCE((payload_json->>'completed_with_issue')::boolean, false) AS completed_with_issue,
                COALESCE(payload_json->>'issue_note', '') AS issue_note,
                payload_json->'zero_output_waste' AS zero_output_waste
         FROM mini_queue_action_events AS event
         WHERE event.actor_ref = ANY($1)
            OR EXISTS (
                SELECT 1
                FROM mini_worker_identity_aliases AS alias
                WHERE alias.worker_id = ANY($1)
                  AND alias.alias_type = 'phone'
                  AND event.actor_ref ~ '^[+0-9() .-]+$'
                  AND alias.alias_key = regexp_replace(event.actor_ref, '[^0-9]', '', 'g')
                  AND event.created_at >= alias.valid_from
                  AND (alias.valid_to IS NULL OR event.created_at < alias.valid_to)
            )
         ORDER BY created_at DESC, id DESC
         LIMIT $2",
    )
    .bind(&worker_refs)
    .bind(limit)
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    rows.into_iter().map(queue_action_log_from_row).collect()
}

pub(super) async fn load_active_queue_stage(
    pool: &PgPool,
    apparatus: &str,
    order_id: &str,
) -> Result<Option<String>, ProductionMapError> {
    let apparatus = ApparatusId::new(apparatus.trim().to_string())
        .map_err(|_| ProductionMapError::StoreFailed)?;
    // Match the full session reader's status set and ordering exactly.
    sqlx::query_scalar(
        "SELECT stage_node_id FROM mini_order_run_sessions
         WHERE order_id = $1 AND canonical_apparatus_id = $2
           AND status IN ('active', 'paused', 'frozen', 'roll_detached')
         ORDER BY updated_at DESC LIMIT 1",
    )
    .bind(order_id.trim())
    .bind(apparatus.as_str())
    .fetch_optional(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)
}

pub(super) async fn load_active_order_run_session(
    pool: &PgPool,
    apparatus: &str,
    order_id: &str,
) -> Result<Option<OrderRunSession>, ProductionMapError> {
    let apparatus = ApparatusId::new(apparatus.trim().to_string())
        .map_err(|_| ProductionMapError::StoreFailed)?;
    let row = sqlx::query_as::<_, ProgressSessionRow>(
        "SELECT session_id, canonical_apparatus_id AS apparatus, order_id, stage_node_id, status,
                worker_role, worker_ref, worker_display_name,
                EXTRACT(EPOCH FROM started_at)::bigint AS started_at_unix,
                EXTRACT(EPOCH FROM updated_at)::bigint AS updated_at_unix,
                payload_json
         FROM mini_order_run_sessions
         WHERE order_id = $1
           AND canonical_apparatus_id = $2
           AND status IN ('active', 'paused', 'frozen', 'roll_detached')
         ORDER BY updated_at DESC
         LIMIT 1",
    )
    .bind(order_id.trim())
    .bind(apparatus.as_str())
    .fetch_optional(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    row.map(progress_session_from_row).transpose()
}

pub(super) async fn load_active_order_run_sessions_for_orders(
    pool: &PgPool,
    order_ids: &[String],
) -> Result<BTreeMap<String, Vec<OrderRunSession>>, ProductionMapError> {
    let order_ids = order_ids
        .iter()
        .map(|order_id| order_id.trim().to_string())
        .filter(|order_id| !order_id.is_empty())
        .collect::<Vec<_>>();
    if order_ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let rows = sqlx::query_as::<_, ProgressSessionRow>(
        "SELECT session_id, canonical_apparatus_id AS apparatus, order_id, stage_node_id, status,
                worker_role, worker_ref, worker_display_name,
                EXTRACT(EPOCH FROM started_at)::bigint AS started_at_unix,
                EXTRACT(EPOCH FROM updated_at)::bigint AS updated_at_unix,
                payload_json
         FROM mini_order_run_sessions
         WHERE order_id = ANY($1)
           AND status IN ('active', 'paused', 'frozen', 'roll_detached')
         ORDER BY order_id ASC, canonical_apparatus_id ASC, updated_at DESC, session_id ASC",
    )
    .bind(&order_ids)
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let mut sessions_by_order = BTreeMap::new();
    for row in rows {
        let session = progress_session_from_row(row)?;
        sessions_by_order
            .entry(session.order_id.clone())
            .or_insert_with(Vec::new)
            .push(session);
    }
    Ok(sessions_by_order)
}

pub(super) async fn load_active_order_run_session_for_qolip(
    pool: &PgPool,
    qolip_code: &str,
) -> Result<Option<OrderRunSession>, ProductionMapError> {
    let qolip_code = qolip_code.trim();
    if qolip_code.is_empty() {
        return Ok(None);
    }
    let row = sqlx::query_as::<_, ProgressSessionRow>(
        "SELECT session_id, canonical_apparatus_id AS apparatus, order_id, stage_node_id, status,
                worker_role, worker_ref, worker_display_name,
                EXTRACT(EPOCH FROM started_at)::bigint AS started_at_unix,
                EXTRACT(EPOCH FROM updated_at)::bigint AS updated_at_unix,
                payload_json
         FROM mini_order_run_sessions
         WHERE status IN ('active', 'paused', 'frozen', 'roll_detached')
           AND (payload_json->>'requeued_at_tail') IS DISTINCT FROM 'true'
           AND payload_json->>'qolip_lock_owner' = 'true'
           AND (
             lower(payload_json->>'qolip_code') = lower($1)
             OR EXISTS (
                 SELECT 1
                 FROM jsonb_array_elements_text(
                     CASE
                         WHEN jsonb_typeof(payload_json->'qolip_codes') = 'array'
                         THEN payload_json->'qolip_codes'
                         ELSE '[]'::jsonb
                     END
                 ) AS code(value)
                 WHERE lower(code.value) = lower($1)
             )
           )
         ORDER BY updated_at DESC
         LIMIT 1",
    )
    .bind(qolip_code)
    .fetch_optional(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    row.map(progress_session_from_row).transpose()
}

pub(super) async fn load_active_order_run_sessions_for_worker(
    pool: &PgPool,
    worker_refs: &[String],
    running_on_apparatus: Option<&[String]>,
    limit: usize,
) -> Result<Vec<OrderRunSession>, ProductionMapError> {
    let worker_refs = normalized_refs(worker_refs);
    if worker_refs.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let limit = i64::try_from(limit.min(500)).unwrap_or(500);
    let rows = sqlx::query_as::<_, ProgressSessionRow>(
        "SELECT session.session_id, session.canonical_apparatus_id AS apparatus, session.order_id,
                session.stage_node_id, session.status,
                session.worker_role, session.worker_ref, session.worker_display_name,
                EXTRACT(EPOCH FROM session.started_at)::bigint AS started_at_unix,
                EXTRACT(EPOCH FROM session.updated_at)::bigint AS updated_at_unix,
                session.payload_json
         FROM mini_order_run_sessions AS session
         WHERE session.status IN ('active', 'paused', 'frozen', 'roll_detached')
           AND (session.payload_json->>'requeued_at_tail') IS DISTINCT FROM 'true'
           AND ($3::text[] IS NULL OR (
               session.status = 'active' AND session.canonical_apparatus_id = ANY($3)
           ))
           AND (
               session.worker_ref = ANY($1)
               OR EXISTS (
                   SELECT 1
                   FROM mini_worker_identity_aliases AS alias
                   WHERE alias.worker_id = ANY($1)
                     AND alias.alias_type = 'phone'
                     AND session.worker_ref ~ '^[+0-9() .-]+$'
                     AND alias.alias_key = regexp_replace(session.worker_ref, '[^0-9]', '', 'g')
                     AND session.started_at >= alias.valid_from
                     AND (alias.valid_to IS NULL OR session.started_at < alias.valid_to)
               )
           )
         ORDER BY updated_at DESC, session_id DESC
         LIMIT $2",
    )
    .bind(&worker_refs)
    .bind(limit)
    .bind(running_on_apparatus)
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    rows.into_iter().map(progress_session_from_row).collect()
}

pub(super) async fn load_order_run_session<'e, E: sqlx::Executor<'e, Database = sqlx::Postgres>>(
    executor: E,
    session_id: &str,
) -> Result<Option<OrderRunSession>, ProductionMapError> {
    let row = sqlx::query_as::<_, ProgressSessionRow>(
        "SELECT session_id, canonical_apparatus_id AS apparatus, order_id, stage_node_id, status,
                worker_role, worker_ref, worker_display_name,
                EXTRACT(EPOCH FROM started_at)::bigint AS started_at_unix,
                EXTRACT(EPOCH FROM updated_at)::bigint AS updated_at_unix,
                payload_json
         FROM mini_order_run_sessions
         WHERE session_id = $1",
    )
    .bind(session_id.trim())
    .fetch_optional(executor)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    row.map(progress_session_from_row).transpose()
}

pub(super) async fn load_order_run_sessions_for_order<'a>(
    executor: impl sqlx::PgExecutor<'a>,
    order_id: &str,
) -> Result<Vec<OrderRunSession>, ProductionMapError> {
    let order_id = order_id.trim();
    if order_id.is_empty() {
        return Ok(Vec::new());
    }
    let order_ids = vec![order_id.to_string()];
    let mut sessions = load_order_run_sessions_for_orders(executor, &order_ids).await?;
    Ok(sessions.remove(order_id).unwrap_or_default())
}

pub(super) async fn load_order_run_sessions_for_orders<'a>(
    executor: impl sqlx::PgExecutor<'a>,
    order_ids: &[String],
) -> Result<BTreeMap<String, Vec<OrderRunSession>>, ProductionMapError> {
    let order_ids = order_ids
        .iter()
        .map(|order_id| order_id.trim().to_string())
        .filter(|order_id| !order_id.is_empty())
        .collect::<Vec<_>>();
    if order_ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let rows = sqlx::query_as::<_, ProgressSessionRow>(
        "SELECT session_id, canonical_apparatus_id AS apparatus, order_id, stage_node_id, status,
                worker_role, worker_ref, worker_display_name,
                EXTRACT(EPOCH FROM started_at)::bigint AS started_at_unix,
                EXTRACT(EPOCH FROM updated_at)::bigint AS updated_at_unix,
                payload_json
         FROM mini_order_run_sessions
         WHERE order_id = ANY($1)
         ORDER BY order_id ASC, started_at ASC, session_id ASC",
    )
    .bind(&order_ids)
    .fetch_all(executor)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let mut sessions = BTreeMap::new();
    for row in rows {
        let session = progress_session_from_row(row)?;
        sessions
            .entry(session.order_id.clone())
            .or_insert_with(Vec::new)
            .push(session);
    }
    Ok(sessions)
}

pub(super) async fn load_order_run_sessions_for_audit(
    pool: &PgPool,
) -> Result<Vec<OrderRunSession>, ProductionMapError> {
    let mut result = Vec::new();
    visit_audit_sessions(pool, &mut |row| result.push(row)).await?;
    Ok(result)
}

pub(super) async fn visit_audit_sessions(
    pool: &PgPool,
    visit: &mut (dyn FnMut(OrderRunSession) + Send),
) -> Result<(), ProductionMapError> {
    let mut rows = sqlx::query_as::<_, ProgressSessionRow>(
        "SELECT session_id, canonical_apparatus_id AS apparatus, order_id, stage_node_id, status,
                worker_role, worker_ref, worker_display_name,
                EXTRACT(EPOCH FROM started_at)::bigint AS started_at_unix,
                EXTRACT(EPOCH FROM updated_at)::bigint AS updated_at_unix,
                payload_json
         FROM mini_order_run_sessions
         ORDER BY started_at ASC, session_id ASC",
    )
    .fetch(pool);
    while let Some(row) = std::future::poll_fn(|cx| rows.as_mut().poll_next(cx)).await {
        let row = row.map_err(|_| ProductionMapError::StoreFailed)?;
        visit(progress_session_from_row(row)?);
    }
    Ok(())
}

include!("helpers_parts/load_active_order_run_sessions_for_apparatus.rs");

/// The order lock serializes new outputs with card saves and weight corrections.
/// Only read these sources and their direct children, never the whole order.
pub(super) async fn check_rezka_balance_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    order: &str,
    mut balance: crate::core::production_map::rezka_weight::Balance,
) -> Result<Option<serde_json::Value>, ProductionMapError> {
    let ids: Vec<_> = balance.sources.iter().cloned().collect();
    let sql = format!("{SELECT_ORDER_PROGRESS_BATCHES}
        WHERE batch.order_id = $1 AND (batch.batch_id = ANY($2)
        OR batch.parent_batch_id = ANY($2))");
    let rows = sqlx::query_as::<_, ProgressBatchRow>(&sql)
        .bind(order)
        .bind(&ids)
        .fetch_all(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    for id in ids.iter().filter(|id| !rows.iter().any(|row| &row.batch_id == *id)) {
        if let Some((record, _)) = super::opening_wip_helpers::load_opening_wip_batch_tx(tx, id).await?
            && record.batch.order_id == order
        {
            balance.opening(&record.batch);
        }
    }
    for row in rows {
        balance.existing(&progress_batch_from_row(row)?);
    }
    balance.check()
}
