use sqlx::{PgConnection, PgPool, Postgres, Transaction};

use crate::core::apparatus_standard::ApparatusId;
use crate::core::production_map::wip_route::validate_map_wip_routes;
use crate::core::production_map::map_edit::{MapEditFacts, validate_locked_stages};
use crate::core::production_map::{
    ProductionMapDefinition, ProductionMapError, ProductionMapNodeKind,
};
use crate::core::quantity::positive_erp_quantity;

use super::transaction_locks::lock_order_tx;

pub(super) async fn put_map_inner(
    pool: &PgPool,
    map: &ProductionMapDefinition,
    expected_revision: Option<&str>,
) -> Result<Option<String>, ProductionMapError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    write_map_tx(&mut tx, map, true, expected_revision, &[]).await?;
    let revision = if expected_revision.is_some() {
        let sql = "SELECT map_json FROM mini_production_maps WHERE id = $1";
        let stored = sqlx::query_scalar::<_, sqlx::types::Json<ProductionMapDefinition>>(sql)
            .bind(&map.id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
        Some(crate::core::production_map::wip_route::production_map_fingerprint(&stored.0))
    } else {
        None
    };
    tx.commit()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    Ok(revision)
}

pub(super) async fn put_map_inner_tx(
    tx: &mut Transaction<'_, Postgres>,
    map: &ProductionMapDefinition,
) -> Result<(), ProductionMapError> {
    write_map_tx(tx, map, false, None, &[]).await
}

pub(super) async fn write_map_tx(
    tx: &mut Transaction<'_, Postgres>,
    map: &ProductionMapDefinition,
    preserve_queue_position: bool,
    expected_revision: Option<&str>,
    rerouted: &[String],
) -> Result<(), ProductionMapError> {
    lock_order_tx(tx, &map.id).await?;
    let mut stored_map = map.clone();
    stored_map.roll_count = map.roll_count.filter(|value| *value > 0);
    stored_map.width_mm = map.width_mm.and_then(positive_erp_quantity);
    validate_outstanding_wip_routes_tx(tx, &stored_map, expected_revision, rerouted).await?;
    let payload = serde_json::to_value(&stored_map).map_err(|_| ProductionMapError::StoreFailed)?;
    sqlx::query(
        "INSERT INTO mini_production_maps
            (id, product_code, title, code, order_number, roll_count, width_mm, map_json, updated_at)
         VALUES ($1, $2, $3, $4, $5,
                 $6::bigint,
                 ($7::double precision)::numeric(18,6), $8, now())
         ON CONFLICT (id) DO UPDATE SET
            product_code = excluded.product_code,
            title = excluded.title,
            code = excluded.code,
            order_number = excluded.order_number,
            roll_count = excluded.roll_count,
            width_mm = excluded.width_mm,
            map_json = (excluded.map_json - 'standard_print_side')
                || CASE WHEN NOT (excluded.map_json ? 'duplicate_rezka_labels')
                            AND mini_production_maps.map_json ? 'duplicate_rezka_labels'
                    THEN jsonb_build_object('duplicate_rezka_labels', mini_production_maps.map_json -> 'duplicate_rezka_labels')
                    ELSE '{}'::jsonb END
                || CASE WHEN NOT (excluded.map_json ? 'include_bobina_in_net')
                            AND mini_production_maps.map_json ? 'include_bobina_in_net'
                    THEN jsonb_build_object('include_bobina_in_net', mini_production_maps.map_json -> 'include_bobina_in_net')
                    ELSE '{}'::jsonb END
                || CASE WHEN mini_production_maps.map_json ? 'standard_print_side'
                    THEN jsonb_build_object('standard_print_side', mini_production_maps.map_json -> 'standard_print_side')
                    ELSE '{}'::jsonb END,
            updated_at = CASE
                WHEN $9 AND mini_production_maps.id NOT LIKE 'template-%'
                    AND (btrim(mini_production_maps.order_number) <> ''
                        OR btrim(mini_production_maps.code) <> ''
                        OR mini_production_maps.id LIKE 'zakaz-%')
                THEN mini_production_maps.updated_at
                ELSE excluded.updated_at END",
    )
    .bind(map.id.trim())
    .bind(map.product_code.trim())
    .bind(map.title.trim())
    .bind(map.code.trim())
    .bind(map.order_number.trim())
    .bind(stored_map.roll_count)
    .bind(stored_map.width_mm)
    .bind(payload)
    .bind(preserve_queue_position)
    .execute(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    mirror_map_graph_tx(tx, map).await?;
    Ok(())
}

/// Map saves and input claims share the order lock. Re-read both the graph and
/// its outstanding inputs here, so a service-layer preview cannot race with a
/// roll being claimed in another application process.
async fn validate_outstanding_wip_routes_tx(
    tx: &mut Transaction<'_, Postgres>,
    next: &ProductionMapDefinition,
    expected_revision: Option<&str>,
    rerouted: &[String],
) -> Result<(), ProductionMapError> {
    let previous = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json FROM mini_production_maps WHERE id = $1 FOR UPDATE",
    )
    .bind(next.id.trim())
    .fetch_optional(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let Some(previous) = previous else {
        if expected_revision.is_some() {
            return Err(ProductionMapError::MapEditConflict);
        }
        return Ok(());
    };
    let previous = serde_json::from_value::<ProductionMapDefinition>(previous)
        .map_err(|_| ProductionMapError::StoreFailed)?;
    if let Some(expected) = expected_revision
        && crate::core::production_map::wip_route::production_map_fingerprint(&previous) != expected
    {
        return Err(ProductionMapError::MapEditConflict);
    }
    if previous == *next {
        return Ok(());
    }
    if expected_revision.is_some() {
        let facts = load_map_edit_facts(&mut **tx, &previous.id).await?;
        validate_locked_stages(
            &previous, next, &facts.locked_nodes(&previous, false), &facts.controls,
        )?;
        return validate_map_wip_routes(&previous, next, &facts.batches);
    }
    let ids = sqlx::query_scalar::<_, String>(
        "SELECT batch_id FROM mini_progress_batches
         WHERE order_id = $1 AND wip_status IN ('waiting', 'in_use') AND NOT(batch_id = ANY($2))
         ORDER BY batch_id FOR UPDATE",
    )
    .bind(next.id.trim())
    .bind(rerouted)
    .fetch_all(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let mut batches = Vec::with_capacity(ids.len());
    for id in ids {
        batches.push(
            super::order_query_helpers::load_progress_batch(&mut **tx, &id)
                .await?
                .ok_or(ProductionMapError::WipRouteChanged)?,
        );
    }
    validate_map_wip_routes(&previous, next, &batches)
}

pub(super) async fn load_map_edit_facts(
    conn: &mut PgConnection,
    order_id: &str,
) -> Result<MapEditFacts, ProductionMapError> {
    let queue_states = sqlx::query_as::<_, (String, String)>(
        "SELECT canonical_apparatus_id, state FROM mini_queue_states WHERE order_id = $1",
    )
    .bind(order_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?
    .into_iter()
    .collect();
    let controls = sqlx::query_scalar::<_, sqlx::types::Json<_>>(
        "SELECT record_json FROM mini_stage_order_controls WHERE order_id = $1",
    )
    .bind(order_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?
    .into_iter()
    .map(|record| record.0)
    .collect();
    let sessions = super::order_query_helpers::load_order_run_sessions_for_order(&mut *conn, order_id).await?;
    let batches = super::order_query_helpers::load_progress_batches_for_order(conn, order_id).await?;
    Ok(MapEditFacts { queue_states, sessions, batches, controls })
}

async fn mirror_map_graph_tx(
    tx: &mut Transaction<'_, Postgres>,
    map: &ProductionMapDefinition,
) -> Result<(), ProductionMapError> {
    let map_id = map.id.trim();
    sqlx::query("DELETE FROM mini_production_map_edges WHERE map_id = $1")
        .bind(map_id)
        .execute(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    sqlx::query("DELETE FROM mini_production_map_nodes WHERE map_id = $1")
        .bind(map_id)
        .execute(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;

    for node in &map.nodes {
        let payload = serde_json::to_value(node).map_err(|_| ProductionMapError::StoreFailed)?;
        let canonical_apparatus_id = if node.kind == ProductionMapNodeKind::Apparatus {
            Some(
                ApparatusId::new(node.apparatus_id.trim().to_string())
                    .map_err(|_| ProductionMapError::MissingId)?
                    .to_string(),
            )
        } else {
            None
        };
        let canonical_alternative_apparatus_id =
            if node.alternative_assigned_apparatus_id.trim().is_empty() {
                None
            } else {
                Some(
                    ApparatusId::new(node.alternative_assigned_apparatus_id.trim().to_string())
                        .map_err(|_| ProductionMapError::MissingId)?
                        .to_string(),
                )
            };
        sqlx::query(
            "INSERT INTO mini_production_map_nodes
                (map_id, node_id, kind, title, canonical_apparatus_id,
                 canonical_alternative_apparatus_id, payload_json)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(map_id)
        .bind(node.id.trim())
        .bind(node_kind(&node.kind))
        .bind(node.title.trim())
        .bind(canonical_apparatus_id)
        .bind(canonical_alternative_apparatus_id)
        .bind(payload)
        .execute(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    }

    for (index, edge) in map.edges.iter().enumerate() {
        let payload = serde_json::to_value(edge).map_err(|_| ProductionMapError::StoreFailed)?;
        sqlx::query(
            "INSERT INTO mini_production_map_edges
                (map_id, edge_index, from_node_id, to_node_id, branch, payload_json)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(map_id)
        .bind(index as i32)
        .bind(edge.from.trim())
        .bind(edge.to.trim())
        .bind(edge.branch.trim())
        .bind(payload)
        .execute(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    }
    Ok(())
}

fn node_kind(kind: &ProductionMapNodeKind) -> &'static str {
    match kind {
        ProductionMapNodeKind::Start => "start",
        ProductionMapNodeKind::Location => "location",
        ProductionMapNodeKind::Material => "material",
        ProductionMapNodeKind::Apparatus => "apparatus",
        ProductionMapNodeKind::KkProduct => "kk_product",
        ProductionMapNodeKind::Formula => "formula",
        ProductionMapNodeKind::Condition => "condition",
        ProductionMapNodeKind::Task => "task",
        ProductionMapNodeKind::Wait => "wait",
        ProductionMapNodeKind::Output => "output",
        ProductionMapNodeKind::End => "end",
    }
}

pub(super) async fn reject_order_number_immutable(
    pool: &PgPool,
    map: &ProductionMapDefinition,
) -> Result<(), ProductionMapError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    let result = reject_order_number_immutable_tx(&mut tx, map).await;
    tx.commit()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    result
}

pub(super) async fn reject_order_number_immutable_tx(
    tx: &mut Transaction<'_, Postgres>,
    map: &ProductionMapDefinition,
) -> Result<(), ProductionMapError> {
    let id = map.id.trim();
    if !id.starts_with("zakaz-") {
        return Ok(());
    }
    let order_number = map.order_number.trim();
    if order_number.is_empty() {
        return Ok(());
    }
    let existing = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json FROM mini_production_maps WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let Some(payload) = existing else {
        return Ok(());
    };
    let existing_map = serde_json::from_value::<ProductionMapDefinition>(payload)
        .map_err(|_| ProductionMapError::StoreFailed)?;
    let existing_number = existing_map.order_number.trim();
    if !existing_number.is_empty() && existing_number != order_number {
        return Err(ProductionMapError::OrderNumberImmutable);
    }
    Ok(())
}

pub(super) async fn reject_duplicate_order_number(
    pool: &PgPool,
    map: &ProductionMapDefinition,
) -> Result<(), ProductionMapError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    let result = reject_duplicate_order_number_tx(&mut tx, map).await;
    tx.commit()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    result
}

pub(super) async fn reject_duplicate_order_number_tx(
    tx: &mut Transaction<'_, Postgres>,
    map: &ProductionMapDefinition,
) -> Result<(), ProductionMapError> {
    let order_number = map.order_number.trim();
    if order_number.is_empty() {
        return Ok(());
    }
    let rows = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json
         FROM mini_production_maps
         WHERE order_number = $1",
    )
    .bind(order_number)
    .fetch_all(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;

    for payload in rows {
        let existing = serde_json::from_value::<ProductionMapDefinition>(payload)
            .map_err(|_| ProductionMapError::StoreFailed)?;
        if existing.order_number.trim() == order_number && !is_same_zakaz(&existing, map) {
            return Err(ProductionMapError::DuplicateOrderNumber);
        }
    }
    Ok(())
}

fn is_same_zakaz(existing: &ProductionMapDefinition, next: &ProductionMapDefinition) -> bool {
    existing.id.trim() == next.id.trim()
        && existing.title.trim() == next.title.trim()
        && existing.product_code.trim() == next.product_code.trim()
}
