pub(super) async fn load_active_order_run_sessions_for_apparatus(
    pool: &PgPool,
    apparatus: &str,
) -> Result<Vec<OrderRunSession>, ProductionMapError> {
    let rows = sqlx::query_as::<_, ProgressSessionRow>(
        "SELECT session_id, canonical_apparatus_id AS apparatus, order_id, stage_node_id, status,
                worker_role, worker_ref, worker_display_name,
                EXTRACT(EPOCH FROM started_at)::bigint AS started_at_unix,
                EXTRACT(EPOCH FROM updated_at)::bigint AS updated_at_unix, payload_json
         FROM mini_order_run_sessions
         WHERE canonical_apparatus_id = $1 AND status = 'active'
         ORDER BY started_at ASC, session_id ASC",
    ).bind(apparatus.trim()).fetch_all(pool).await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    rows.into_iter().map(progress_session_from_row).collect()
}

pub(super) async fn load_progress_batch<'e, E: sqlx::Executor<'e, Database = sqlx::Postgres>>(
    pool: E,
    batch_id: &str,
) -> Result<Option<OrderProgressBatch>, ProductionMapError> {
    let row = sqlx::query_as::<_, ProgressBatchRow>(
        "SELECT batch.batch_id, batch.revision, batch.session_id,
                COALESCE(EXTRACT(EPOCH FROM batch.production_started_at)::bigint, 0) AS started_at_unix,
                EXTRACT(EPOCH FROM batch.production_completed_at)::bigint AS completed_at_unix,
                batch.canonical_apparatus_id AS apparatus, batch.order_id, batch.action, batch.status,
                produced_qty::float8 AS produced_qty, uom, qr_payload,
                label_item_code, label_item_name, executor_name,
                worker_role, worker_ref, worker_display_name,
                wip_status, COALESCE(batch.canonical_current_apparatus_id, '') AS current_apparatus,
                current_location,
                COALESCE(batch.canonical_next_apparatus_id, '') AS next_apparatus,
                parent_batch_id, used_by_session_id,
                COALESCE(batch.canonical_used_by_apparatus_id, '') AS used_by_apparatus,
                processed_by_session_id,
                COALESCE(batch.canonical_processed_by_apparatus_id, '') AS processed_by_apparatus,
                return_ink_kg::float8 AS return_ink_kg,
                lamination_print_leftover_rolls::float8 AS lamination_print_leftover_rolls,
                lamination_film_leftover_rolls::float8 AS lamination_film_leftover_rolls,
                rezka_bosma_waste::float8 AS rezka_bosma_waste,
                rezka_lamination_waste::float8 AS rezka_lamination_waste,
                rezka_edge_waste::float8 AS rezka_edge_waste,
                total_waste::float8 AS total_waste,
                finished_goods_kg::float8 AS finished_goods_kg,
                bobina_kg::float8 AS bobina_kg,
                finished_goods_meter::float8 AS finished_goods_meter,
                diameter::float8 AS diameter,
                description,
                payload_json
         FROM mini_progress_batches AS batch
         WHERE batch.batch_id = $1",
    )
    .bind(batch_id.trim())
    .fetch_optional(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    row.map(progress_batch_from_row).transpose()
}

pub(super) async fn load_progress_batches_for_worker(
    pool: &PgPool,
    worker_refs: &[String],
    _worker_display_name: &str,
    limit: usize,
) -> Result<Vec<OrderProgressBatch>, ProductionMapError> {
    let worker_refs = normalized_refs(worker_refs);
    if worker_refs.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let limit = i64::try_from(limit.min(500)).unwrap_or(500);
    let rows = sqlx::query_as::<_, ProgressBatchRow>(
        "SELECT batch.batch_id, batch.revision, batch.session_id,
                COALESCE(EXTRACT(EPOCH FROM batch.production_started_at)::bigint, 0) AS started_at_unix,
                EXTRACT(EPOCH FROM batch.production_completed_at)::bigint AS completed_at_unix,
                batch.canonical_apparatus_id AS apparatus, batch.order_id, batch.action, batch.status,
                produced_qty::float8 AS produced_qty, uom, qr_payload,
                label_item_code, label_item_name, executor_name,
                worker_role, worker_ref, worker_display_name,
                wip_status, COALESCE(batch.canonical_current_apparatus_id, '') AS current_apparatus,
                current_location,
                COALESCE(batch.canonical_next_apparatus_id, '') AS next_apparatus,
                parent_batch_id, used_by_session_id,
                COALESCE(batch.canonical_used_by_apparatus_id, '') AS used_by_apparatus,
                processed_by_session_id,
                COALESCE(batch.canonical_processed_by_apparatus_id, '') AS processed_by_apparatus,
                return_ink_kg::float8 AS return_ink_kg,
                lamination_print_leftover_rolls::float8 AS lamination_print_leftover_rolls,
                lamination_film_leftover_rolls::float8 AS lamination_film_leftover_rolls,
                rezka_bosma_waste::float8 AS rezka_bosma_waste,
                rezka_lamination_waste::float8 AS rezka_lamination_waste,
                rezka_edge_waste::float8 AS rezka_edge_waste,
                total_waste::float8 AS total_waste,
                finished_goods_kg::float8 AS finished_goods_kg,
                bobina_kg::float8 AS bobina_kg,
                finished_goods_meter::float8 AS finished_goods_meter,
                diameter::float8 AS diameter,
                description,
                payload_json
         FROM mini_progress_batches AS batch
         WHERE COALESCE(batch.payload_json->>'origin', '') <> 'layer_remainder'
           AND (batch.worker_ref = ANY($1)
            OR EXISTS (
                SELECT 1
                FROM mini_worker_identity_aliases AS alias
                WHERE alias.worker_id = ANY($1)
                  AND alias.alias_type = 'phone'
                  AND batch.worker_ref ~ '^[+0-9() .-]+$'
                  AND alias.alias_key = regexp_replace(batch.worker_ref, '[^0-9]', '', 'g')
                  AND batch.created_at >= alias.valid_from
                  AND (alias.valid_to IS NULL OR batch.created_at < alias.valid_to)
            ))
         ORDER BY updated_at DESC, created_at DESC, batch_id DESC
         LIMIT $2",
    )
    .bind(&worker_refs)
    .bind(limit)
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    rows.into_iter().map(progress_batch_from_row).collect()
}


const SELECT_ORDER_PROGRESS_BATCHES: &str = "SELECT batch.batch_id, batch.revision, batch.session_id,
                COALESCE(EXTRACT(EPOCH FROM batch.production_started_at)::bigint, 0) AS started_at_unix,
                EXTRACT(EPOCH FROM batch.production_completed_at)::bigint AS completed_at_unix,
                batch.canonical_apparatus_id AS apparatus, batch.order_id, batch.action, batch.status,
                produced_qty::float8 AS produced_qty, uom, qr_payload,
                label_item_code, label_item_name, executor_name,
                worker_role, worker_ref, worker_display_name,
                wip_status, COALESCE(batch.canonical_current_apparatus_id, '') AS current_apparatus,
                current_location,
                COALESCE(batch.canonical_next_apparatus_id, '') AS next_apparatus,
                parent_batch_id, used_by_session_id,
                COALESCE(batch.canonical_used_by_apparatus_id, '') AS used_by_apparatus,
                processed_by_session_id,
                COALESCE(batch.canonical_processed_by_apparatus_id, '') AS processed_by_apparatus,
                return_ink_kg::float8 AS return_ink_kg,
                lamination_print_leftover_rolls::float8 AS lamination_print_leftover_rolls,
                lamination_film_leftover_rolls::float8 AS lamination_film_leftover_rolls,
                rezka_bosma_waste::float8 AS rezka_bosma_waste,
                rezka_lamination_waste::float8 AS rezka_lamination_waste,
                rezka_edge_waste::float8 AS rezka_edge_waste,
                total_waste::float8 AS total_waste,
                finished_goods_kg::float8 AS finished_goods_kg,
                bobina_kg::float8 AS bobina_kg,
                finished_goods_meter::float8 AS finished_goods_meter,
                diameter::float8 AS diameter,
                description,
                payload_json
         FROM mini_progress_batches AS batch";

pub(super) async fn load_progress_batches_for_order<'a>(
    executor: impl sqlx::PgExecutor<'a>,
    order_id: &str,
) -> Result<Vec<OrderProgressBatch>, ProductionMapError> {
    let order_id = order_id.trim();
    if order_id.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!("{SELECT_ORDER_PROGRESS_BATCHES} WHERE batch.order_id = $1
        ORDER BY updated_at DESC, created_at DESC, batch_id DESC");
    sqlx::query_as::<_, ProgressBatchRow>(&sql)
        .bind(order_id)
        .fetch_all(executor)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?
        .into_iter()
        .map(progress_batch_from_row)
        .collect()
}

pub(super) async fn load_progress_batches_for_orders(
    pool: &PgPool,
    order_ids: &[String],
) -> Result<BTreeMap<String, Vec<OrderProgressBatch>>, ProductionMapError> {
    load_queue_control_batches(pool, order_ids, &[]).await
}

pub(super) async fn load_queue_control_batches(
    pool: &PgPool,
    order_ids: &[String],
    peer_ids: &[String],
) -> Result<BTreeMap<String, Vec<OrderProgressBatch>>, ProductionMapError> {
    let order_ids = order_ids
        .iter()
        .map(|order_id| order_id.trim().to_string())
        .filter(|order_id| !order_id.is_empty())
        .collect::<Vec<_>>();
    if order_ids.is_empty() && peer_ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    use sqlx::{Connection, TransactionManager, postgres::PgTransactionManager};
    let mut conn = pool.acquire().await.map_err(|_| ProductionMapError::StoreFailed)?;
    if order_ids.len() == 1 && peer_ids.is_empty() {
        return read_queue_batches(&mut conn, &order_ids, peer_ids).await;
    }
    let mut tx = if PgTransactionManager::get_transaction_depth(&conn) == 0 {
        conn.begin_with("BEGIN READ ONLY").await
    } else {
        conn.begin().await
    }.map_err(|_| ProductionMapError::StoreFailed)?;
    let batches = read_queue_batches(&mut tx, &order_ids, peer_ids).await?;
    // Roll back the local work_mem override even inside a page savepoint.
    tx.rollback().await.map_err(|_| ProductionMapError::StoreFailed)?;
    Ok(batches)
}

pub(super) async fn read_queue_batches(
    conn: &mut sqlx::PgConnection,
    order_ids: &[String],
    peer_ids: &[String],
) -> Result<BTreeMap<String, Vec<OrderProgressBatch>>, ProductionMapError> {
    if order_ids.len() > 1 || !peer_ids.is_empty() {
        sqlx::query("SELECT set_config('work_mem', '16MB', true)
                     WHERE pg_size_bytes(current_setting('work_mem')) < 16777216")
            .execute(&mut *conn).await.map_err(|_| ProductionMapError::StoreFailed)?;
    }
    // Keep peers partitioned by every persisted input to chain::ProjectionMap::route.
    // Raw values deliberately distinguish even more cases than the route cache.
    // Detail rows retain their full identity and chronological order.
    const WITH_PEERS: &str = "batch.order_id = ANY($1) OR batch.batch_id IN (
        SELECT min(peer.batch_id) FROM mini_progress_batches peer
        WHERE peer.order_id = ANY($2)
        GROUP BY peer.order_id, peer.action, peer.status, peer.wip_status,
                 peer.canonical_apparatus_id, peer.canonical_next_apparatus_id,
                 peer.canonical_current_apparatus_id, peer.canonical_used_by_apparatus_id,
                 peer.used_by_session_id, peer.canonical_processed_by_apparatus_id,
                 (btrim(peer.used_by_session_id) = btrim(peer.session_id)),
                 peer.processed_by_session_id, peer.payload_json->'stage_node_id',
                 peer.payload_json->'next_stage_node_id', peer.payload_json->'wip_route_binding'
    )";
    let predicate = if peer_ids.is_empty() { "batch.order_id = ANY($1)" } else { WITH_PEERS };
    let sql = format!("{SELECT_ORDER_PROGRESS_BATCHES} WHERE {predicate}
        ORDER BY batch.order_id ASC, updated_at DESC, created_at DESC, batch_id DESC");
    let mut query = sqlx::query_as::<_, ProgressBatchRow>(&sql).bind(order_ids);
    if !peer_ids.is_empty() {
        query = query.bind(peer_ids);
    }
    let rows = query.fetch_all(conn).await.map_err(|_| ProductionMapError::StoreFailed)?;
    let mut batches = BTreeMap::new();
    for row in rows {
        let batch = progress_batch_from_row(row)?;
        batches
            .entry(batch.order_id.clone())
            .or_insert_with(Vec::new)
            .push(batch);
    }
    Ok(batches)
}

pub(super) async fn load_progress_batches_for_audit(
    pool: &PgPool,
) -> Result<Vec<OrderProgressBatch>, ProductionMapError> {
    let rows = sqlx::query_as::<_, ProgressBatchRow>(
        "SELECT batch.batch_id, batch.revision, batch.session_id,
                COALESCE(EXTRACT(EPOCH FROM batch.production_started_at)::bigint, 0) AS started_at_unix,
                EXTRACT(EPOCH FROM batch.production_completed_at)::bigint AS completed_at_unix,
                batch.canonical_apparatus_id AS apparatus, batch.order_id, batch.action, batch.status,
                produced_qty::float8 AS produced_qty, uom, qr_payload,
                label_item_code, label_item_name, executor_name,
                worker_role, worker_ref, worker_display_name,
                wip_status, COALESCE(batch.canonical_current_apparatus_id, '') AS current_apparatus,
                current_location,
                COALESCE(batch.canonical_next_apparatus_id, '') AS next_apparatus,
                parent_batch_id, used_by_session_id,
                COALESCE(batch.canonical_used_by_apparatus_id, '') AS used_by_apparatus,
                processed_by_session_id,
                COALESCE(batch.canonical_processed_by_apparatus_id, '') AS processed_by_apparatus,
                return_ink_kg::float8 AS return_ink_kg,
                lamination_print_leftover_rolls::float8 AS lamination_print_leftover_rolls,
                lamination_film_leftover_rolls::float8 AS lamination_film_leftover_rolls,
                rezka_bosma_waste::float8 AS rezka_bosma_waste,
                rezka_lamination_waste::float8 AS rezka_lamination_waste,
                rezka_edge_waste::float8 AS rezka_edge_waste,
                total_waste::float8 AS total_waste,
                finished_goods_kg::float8 AS finished_goods_kg,
                bobina_kg::float8 AS bobina_kg,
                finished_goods_meter::float8 AS finished_goods_meter,
                diameter::float8 AS diameter,
                description,
                payload_json
         FROM mini_progress_batches AS batch
         ORDER BY updated_at DESC, created_at DESC, batch_id DESC",
    )
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    rows.into_iter().map(progress_batch_from_row).collect()
}

pub(super) async fn load_progress_batch_by_qr(
    pool: &PgPool,
    qr_payload: &str,
) -> Result<Option<OrderProgressBatch>, ProductionMapError> {
    let row = sqlx::query_as::<_, ProgressBatchRow>(
        "SELECT batch.batch_id, batch.revision, batch.session_id,
                COALESCE(EXTRACT(EPOCH FROM batch.production_started_at)::bigint, 0) AS started_at_unix,
                EXTRACT(EPOCH FROM batch.production_completed_at)::bigint AS completed_at_unix,
                batch.canonical_apparatus_id AS apparatus, batch.order_id, batch.action, batch.status,
                produced_qty::float8 AS produced_qty, uom, qr_payload,
                label_item_code, label_item_name, executor_name,
                worker_role, worker_ref, worker_display_name,
                wip_status, COALESCE(batch.canonical_current_apparatus_id, '') AS current_apparatus,
                current_location,
                COALESCE(batch.canonical_next_apparatus_id, '') AS next_apparatus,
                parent_batch_id, used_by_session_id,
                COALESCE(batch.canonical_used_by_apparatus_id, '') AS used_by_apparatus,
                processed_by_session_id,
                COALESCE(batch.canonical_processed_by_apparatus_id, '') AS processed_by_apparatus,
                return_ink_kg::float8 AS return_ink_kg,
                lamination_print_leftover_rolls::float8 AS lamination_print_leftover_rolls,
                lamination_film_leftover_rolls::float8 AS lamination_film_leftover_rolls,
                rezka_bosma_waste::float8 AS rezka_bosma_waste,
                rezka_lamination_waste::float8 AS rezka_lamination_waste,
                rezka_edge_waste::float8 AS rezka_edge_waste,
                total_waste::float8 AS total_waste,
                finished_goods_kg::float8 AS finished_goods_kg,
                bobina_kg::float8 AS bobina_kg,
                finished_goods_meter::float8 AS finished_goods_meter,
                diameter::float8 AS diameter,
                description,
                payload_json
         FROM mini_progress_batches AS batch
         WHERE lower(batch.qr_payload) = lower($1)",
    )
    .bind(qr_payload.trim())
    .fetch_optional(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    row.map(progress_batch_from_row).transpose()
}

fn normalized_refs(worker_refs: &[String]) -> Vec<String> {
    worker_refs
        .iter()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect()
}
