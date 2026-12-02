use std::collections::BTreeMap;

use sqlx::{PgPool, Postgres, Transaction};

use crate::core::apparatus_standard::ApparatusId;
use crate::core::production_map::{
    ProductionMapDefinition, ProductionMapError, ProductionOrderLifecycleStatus,
};

use super::transaction_locks::{lock_apparatus_tx, lock_order_tx};

pub(super) async fn load_maps(
    pool: &PgPool,
) -> Result<Vec<ProductionMapDefinition>, ProductionMapError> {
    // Stable tie-breaker keeps implicit queue order identical to scoped reads,
    // even when a batch saves several maps at the same transaction timestamp.
    let rows = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json
         FROM mini_production_maps
         ORDER BY updated_at DESC, id ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;

    Ok(decode_list_maps(rows))
}

pub(super) async fn load_order_catalog_maps(
    pool: &PgPool,
) -> Result<Vec<ProductionMapDefinition>, ProductionMapError> {
    // Filter on the same ID the service sees after decoding, including legacy payloads.
    let rows = sqlx::query_scalar(
        "SELECT map_json FROM mini_production_maps
         WHERE map_json->>'id' LIKE 'zakaz-%' ORDER BY updated_at DESC, id ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    Ok(decode_list_maps(rows))
}

fn decode_list_maps(rows: Vec<serde_json::Value>) -> Vec<ProductionMapDefinition> {
    rows.into_iter()
        .filter_map(|payload| {
            match serde_json::from_value::<ProductionMapDefinition>(payload) {
                Ok(map) => Some(map),
                Err(error) => {
                    // One corrupt stored map must not fail list/snapshot reads
                    // for every other order.
                    tracing::warn!(?error, "skipping stored production map with invalid payload");
                    None
                }
            }
        })
        .collect()
}

pub(super) async fn load_map_by_id(
    pool: &PgPool,
    map_id: &str,
) -> Result<Option<ProductionMapDefinition>, ProductionMapError> {
    let payload = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json FROM mini_production_maps WHERE id = $1",
    ).bind(map_id.trim()).fetch_optional(pool).await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    payload
        .map(|payload| {
            serde_json::from_value(payload).map_err(|error| {
                tracing::warn!(?error, map_id, "stored production map has invalid payload");
                ProductionMapError::StoreFailed
            })
        })
        .transpose()
}

#[cfg(test)]
mod map_read_tests {
    use super::*;

    #[tokio::test]
    async fn catalog_matches_decoded_order_ids_and_keeps_ties_stable() {
        let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL")
            .unwrap_or_else(|_| "postgres://wikki@127.0.0.1:5432/postgres".into());
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(1)
            .connect(&url).await.unwrap();
        sqlx::raw_sql(r#"
            CREATE TEMP TABLE mini_production_maps (id TEXT PRIMARY KEY, map_json JSONB, updated_at INT);
            INSERT INTO mini_production_maps VALUES
                ('legacy', '{"id":"zakaz-old","product_code":"p","title":"old"}', 1),
                ('zakaz-b', '{"id":"zakaz-b","product_code":"p","title":"second"}', 1),
                ('zakaz-new','{"id":"zakaz-new","product_code":"p","title":"new"}', 2),
                ('zakaz-template', '{"id":"template","product_code":"p","title":"t"}', 3),
                ('broken', '{"id":"zakaz-broken"}', 4);
        "#).execute(&pool).await.unwrap();
        let maps = load_order_catalog_maps(&pool).await.unwrap();
        assert_eq!(maps.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(),
            ["zakaz-new", "zakaz-old", "zakaz-b"]);
    }

    #[tokio::test]
    async fn stored_invalid_map_is_an_error_not_a_missing_map() {
        let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL")
            .unwrap_or_else(|_| "postgres://wikki@127.0.0.1:5432/postgres".into());
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect(&url).await.unwrap();
        sqlx::query("CREATE TEMP TABLE mini_production_maps (id TEXT PRIMARY KEY, map_json JSONB)")
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO mini_production_maps VALUES ('template-invalid', '{\"broken\":true}')")
            .execute(&pool).await.unwrap();
        assert_eq!(load_map_by_id(&pool, "template-absent").await.unwrap(), None);
        assert_eq!(load_map_by_id(&pool, "template-invalid").await,
            Err(ProductionMapError::StoreFailed));
        let stored: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mini_production_maps")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(stored, 1, "reading a corrupt map must not delete it");
        pool.close().await;
    }
}

pub(super) async fn load_maps_for_apparatus(
    pool: &PgPool,
    apparatus: &str,
) -> Result<Vec<ProductionMapDefinition>, ProductionMapError> {
    // Node projections are written atomically with map_json. This is only a
    // candidate filter: Rust still applies chain/alternative/visibility rules.
    let rows = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json FROM mini_production_maps
         WHERE id IN (
             SELECT map_id FROM mini_production_map_nodes
             WHERE canonical_apparatus_id = $1 OR canonical_alternative_apparatus_id = $1
         ) ORDER BY updated_at DESC, id ASC",
    ).bind(apparatus.trim()).fetch_all(pool).await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    Ok(rows.into_iter().filter_map(|payload| match serde_json::from_value(payload) {
        Ok(map) => Some(map),
        Err(error) => {
            tracing::warn!(?error, "skipping stored production map with invalid payload");
            None
        }
    }).collect())
}

pub(super) async fn load_maps_for_snapshot_scope(
    pool: &PgPool,
    apparatus: &[String],
    extra_order_ids: &[String],
) -> Result<Vec<ProductionMapDefinition>, ProductionMapError> {
    if apparatus.is_empty() && extra_order_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json FROM mini_production_maps
         WHERE id = ANY($2::TEXT[]) OR id IN (
             SELECT map_id FROM mini_production_map_nodes
             WHERE canonical_apparatus_id = ANY($1::TEXT[])
                OR canonical_alternative_apparatus_id = ANY($1::TEXT[])
         ) ORDER BY updated_at DESC, id ASC",
    ).bind(apparatus).bind(extra_order_ids).fetch_all(pool).await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    Ok(rows.into_iter().filter_map(|payload| match serde_json::from_value(payload) {
        Ok(map) => Some(map),
        Err(error) => {
            tracing::warn!(?error, "skipping stored production map with invalid payload");
            None
        }
    }).collect())
}

pub(super) async fn load_maps_by_lifecycle_statuses(
    pool: &PgPool,
    statuses: &[ProductionOrderLifecycleStatus],
) -> Result<Vec<ProductionMapDefinition>, ProductionMapError> {
    load_maps_by_lifecycle_statuses_scoped(pool, statuses, false).await
}

pub(super) async fn load_raw_material_assignment_maps(
    pool: &PgPool,
) -> Result<Vec<ProductionMapDefinition>, ProductionMapError> {
    load_maps_by_lifecycle_statuses_scoped(
        pool,
        &[
            ProductionOrderLifecycleStatus::Released,
            ProductionOrderLifecycleStatus::InProgress,
        ],
        true,
    ).await
}

async fn load_maps_by_lifecycle_statuses_scoped(
    pool: &PgPool,
    statuses: &[ProductionOrderLifecycleStatus],
    material_orders_only: bool,
) -> Result<Vec<ProductionMapDefinition>, ProductionMapError> {
    if statuses.is_empty() {
        return Ok(Vec::new());
    }
    let statuses = statuses
        .iter()
        .map(|status| status.as_str().to_string())
        .collect::<Vec<_>>();
    let rows = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json
         FROM mini_production_maps
         WHERE lifecycle_status = ANY($1::TEXT[])
           AND (NOT $2::BOOLEAN OR btrim(id) LIKE 'zakaz-%')
         ORDER BY updated_at DESC",
    )
    .bind(&statuses)
    .bind(material_orders_only)
    .fetch_all(pool)
    .await
    .map_err(|error| {
        tracing::warn!(%error, "production map candidate read failed");
        ProductionMapError::StoreFailed
    })?;

    Ok(rows
        .into_iter()
        .filter_map(|payload| {
            match serde_json::from_value::<ProductionMapDefinition>(payload) {
                Ok(map) => Some(map),
                Err(error) => {
                    tracing::warn!(?error, "skipping stored production map with invalid payload");
                    None
                }
            }
        })
        .collect())
}

pub(super) async fn delete_map_by_id(
    pool: &PgPool,
    map_id: &str,
) -> Result<(), ProductionMapError> {
    let map_id = map_id.trim();
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    lock_order_tx(&mut tx, map_id).await?;
    let has_closure = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM mini_order_control_states WHERE order_id = $1 AND early_close IS NOT NULL)")
        .bind(map_id).fetch_one(&mut *tx).await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    if has_closure {
        return Err(ProductionMapError::OrderDeleteBlocked(vec![
            crate::core::production_map::OrderDeleteBlocker::new(
                "early_close_history",
                "Erta yopilgan buyurtmaning sababi va tarixini o‘chirib bo‘lmaydi",
            ),
        ]));
    }
    let mini_order_id = sqlx::query_scalar::<_, Option<String>>(
        "SELECT order_id FROM mini_production_maps WHERE id = $1 FOR UPDATE",
    )
    .bind(map_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?
    .flatten();
    sqlx::query("DELETE FROM mini_queue_states WHERE order_id = $1")
        .bind(map_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    sqlx::query(
        "UPDATE mini_queue_sequences
         SET order_ids = COALESCE(
                 (
                     SELECT jsonb_agg(entry.value ORDER BY entry.ordinality)
                     FROM jsonb_array_elements(mini_queue_sequences.order_ids)
                          WITH ORDINALITY AS entry(value, ordinality)
                     WHERE entry.value <> to_jsonb($1::text)
                 ),
                 '[]'::jsonb
             ),
             updated_at = now()
         WHERE order_ids @> jsonb_build_array($1::text)",
    )
    .bind(map_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    sqlx::query("DELETE FROM mini_production_maps WHERE id = $1")
        .bind(map_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    if let Some(order_id) = mini_order_id {
        sqlx::query("DELETE FROM mini_orders WHERE id = $1")
            .bind(order_id)
            .execute(&mut *tx)
            .await
            .map_err(|_| ProductionMapError::StoreFailed)?;
    }
    tx.commit()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)
}

pub(super) async fn load_apparatus_sequences(
    pool: &PgPool,
) -> Result<BTreeMap<String, Vec<String>>, ProductionMapError> {
    let rows = sqlx::query_as::<_, (String, serde_json::Value)>(
        "SELECT canonical_apparatus_id, order_ids
         FROM mini_queue_sequences
         ORDER BY canonical_apparatus_id ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;

    Ok(rows
        .into_iter()
        .filter_map(|(apparatus, payload)| {
            let apparatus = match ApparatusId::new(apparatus) {
                Ok(apparatus) => apparatus.to_string(),
                Err(error) => {
                    tracing::warn!(?error, "skipping stored queue sequence with invalid apparatus");
                    return None;
                }
            };
            match serde_json::from_value::<Vec<String>>(payload) {
                Ok(order_ids) => Some((apparatus, order_ids)),
                Err(error) => {
                    tracing::warn!(
                        ?error,
                        apparatus = %apparatus,
                        "skipping stored queue sequence with invalid payload"
                    );
                    None
                }
            }
        })
        .collect())
}

pub(super) async fn save_apparatus_sequence(
    pool: &PgPool,
    apparatus: &str,
    order_ids: Vec<String>,
) -> Result<(), ProductionMapError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    save_apparatus_sequence_tx(&mut tx, apparatus, &order_ids).await?;
    tx.commit()
        .await
        .map_err(|_| ProductionMapError::StoreFailed)
}

pub(super) async fn save_apparatus_sequence_tx(
    tx: &mut Transaction<'_, Postgres>,
    apparatus: &str,
    order_ids: &[String],
) -> Result<(), ProductionMapError> {
    let apparatus_id = lock_apparatus_tx(tx, apparatus).await?;
    let order_ids = order_ids
        .iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    let payload = serde_json::to_value(order_ids).map_err(|_| ProductionMapError::StoreFailed)?;
    sqlx::query(
        "WITH saved AS (INSERT INTO mini_queue_sequences
            (apparatus, canonical_apparatus_id, order_ids, updated_at)
         VALUES (COALESCE((SELECT name FROM mini_apparatus WHERE id = $1), $1), $1, $2, now())
         ON CONFLICT (canonical_apparatus_id) DO UPDATE SET
           apparatus = excluded.apparatus,
           order_ids = excluded.order_ids,
           revision = mini_queue_sequences.revision + 1,
           updated_at = excluded.updated_at
         WHERE mini_queue_sequences.order_ids IS DISTINCT FROM excluded.order_ids
         RETURNING canonical_apparatus_id, revision)
         INSERT INTO mini_queue_events
           (canonical_apparatus_id, revision, base_revision, event_type, ops)
         SELECT canonical_apparatus_id, revision, revision - 1, 'invalidate', '[]'::jsonb
         FROM saved",
    )
    .bind(apparatus_id.as_str())
    .bind(payload)
    .execute(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    Ok(())
}

pub(super) async fn apply_apparatus_sequence_delta_tx(
    tx: &mut Transaction<'_, Postgres>,
    apparatus: &str,
    order_id: &str,
    incoming_order_ids: &[String],
    remove_order: bool,
    append_order: bool,
) -> Result<(), ProductionMapError> {
    let apparatus_id = lock_apparatus_tx(tx, apparatus).await?;
    let current = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT order_ids
         FROM mini_queue_sequences
         WHERE canonical_apparatus_id = $1
         FOR UPDATE",
    )
    .bind(apparatus_id.as_str())
    .fetch_optional(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let mut order_ids = current
        .map(|payload| {
            serde_json::from_value::<Vec<String>>(payload)
                .map_err(|_| ProductionMapError::StoreFailed)
        })
        .transpose()?
        .unwrap_or_else(|| incoming_order_ids.to_vec());
    if remove_order {
        order_ids.retain(|candidate| candidate.trim() != order_id.trim());
    }
    if append_order {
        order_ids.retain(|candidate| candidate.trim() != order_id.trim());
        order_ids.push(order_id.trim().to_string());
    }
    save_apparatus_sequence_tx(tx, apparatus_id.as_str(), &order_ids).await
}

pub(super) async fn load_apparatus_queue_states(
    pool: &PgPool,
) -> Result<BTreeMap<String, BTreeMap<String, String>>, ProductionMapError> {
    let rows = sqlx::query_as::<_, (String, String, String)>(
        "SELECT canonical_apparatus_id, order_id, state
         FROM mini_queue_states
         ORDER BY canonical_apparatus_id ASC, order_id ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;

    let mut grouped = BTreeMap::<String, BTreeMap<String, String>>::new();
    for (apparatus, order_id, state) in rows {
        let apparatus = match ApparatusId::new(apparatus) {
            Ok(apparatus) => apparatus.to_string(),
            Err(error) => {
                tracing::warn!(?error, "skipping stored queue state with invalid apparatus");
                continue;
            }
        };
        grouped
            .entry(apparatus)
            .or_default()
            .insert(order_id, state);
    }
    Ok(grouped)
}
