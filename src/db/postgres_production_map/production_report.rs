use crate::core::production_map::{ProductionMapDefinition, ProductionMapError, chain};
use serde_json::{Value, json};
use sqlx::PgPool;

pub(super) async fn load(
    pool: &PgPool,
    from: &str,
    until: &str,
) -> Result<Value, ProductionMapError> {
    load_for(pool, from, until, &[], false, false).await
}

pub(super) async fn load_for(
    pool: &PgPool,
    from: &str,
    until: &str,
    ids: &[String],
    matches: bool,
    workers: bool,
) -> Result<Value, ProductionMapError> {
    let mut tx = pool.begin().await.map_err(failure)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await
        .map_err(failure)?;
    sqlx::query("SET LOCAL statement_timeout = '25s'")
        .execute(&mut *tx)
        .await
        .map_err(failure)?;
    let now: String = sqlx::query_scalar("SELECT transaction_timestamp()::text")
        .fetch_one(&mut *tx)
        .await
        .map_err(failure)?;
    // Restrict the shared quantity pipeline before materializing eligible rolls.
    let text: String = sqlx::query_scalar(concat!(
        "WITH scoped_batches AS NOT MATERIALIZED (
            SELECT * FROM mini_progress_batches
            WHERE canonical_apparatus_id IS NOT NULL
              AND (cardinality($4::text[]) = 0 OR order_id = ANY($4))
        )",
        include_str!("output_quantities.sql"),
        include_str!("production_report.sql")
    ))
    .bind(from)
    .bind(until)
    .bind(now)
    .bind(ids)
    .bind(matches)
    .bind(workers)
    .fetch_one(&mut *tx)
    .await
    .map_err(failure)?;
    tx.commit().await.map_err(failure)?;
    // Release the connection before parsing. Keep large snapshots off Tokio workers.
    if text.len() > 64 * 1024 * 1024 {
        return Err(ProductionMapError::StoreFailed);
    }
    tokio::task::spawn_blocking(move || decode(text))
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?
}

fn decode(text: String) -> Result<Value, ProductionMapError> {
    let mut data: Value =
        serde_json::from_str(&text).map_err(|_| ProductionMapError::StoreFailed)?;
    drop(text);
    if data["orders"].is_null() {
        data["orders"] = json!([]);
    }
    // Resolve topology using the same graph as production. Never expose raw map payloads.
    for order in data["orders"]
        .as_array_mut()
        .ok_or(ProductionMapError::StoreFailed)?
    {
        let raw = order["map"].take();
        if raw.is_null() {
            continue;
        }
        let map: ProductionMapDefinition =
            serde_json::from_value(raw).map_err(|_| ProductionMapError::StoreFailed)?;
        order["stages"] = Value::Array(
            chain::linear_work_stages(&map)
                .into_iter()
                .filter(|s| s.apparatus_id.is_some())
                .map(|s| {
                    let previous = chain::previous_work_stages_for_node(&map, &s.node_id);
                    let next = chain::next_work_stages_for_node(&map, &s.node_id);
                    json!({
                        "node": s.node_id,
                        "machine": s.apparatus_id,
                        "title": s.station_title,
                        "previous": previous.iter().map(|n| &n.node_id).collect::<Vec<_>>(),
                        "next": next.iter().map(|n| &n.node_id).collect::<Vec<_>>(),
                        "final": chain::is_final_work_stage_node(&map, &s.node_id)
                    })
                })
                .collect(),
        );
    }
    Ok(data)
}

fn failure(err: sqlx::Error) -> ProductionMapError {
    tracing::error!(%err, "production report failed");
    ProductionMapError::StoreFailed
}
