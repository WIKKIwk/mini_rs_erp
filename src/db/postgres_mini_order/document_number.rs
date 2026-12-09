use sqlx::{PgPool, Postgres, Transaction};

use crate::core::mini_orders::OrderDocumentNumber;
use crate::core::order_edit::OrderEditError;
use crate::core::production_map::QueueActionActor;

pub(super) async fn read(
    pool: &PgPool,
    order_id: &str,
) -> Result<OrderDocumentNumber, OrderEditError> {
    let (number, revision) = sqlx::query_as(
        "SELECT coalesce(document.number, ''), coalesce(document.revision, 0)
         FROM mini_production_maps map
         LEFT JOIN mini_order_document_numbers document ON document.order_id = map.id
         WHERE map.id = $1 AND starts_with(map.id, 'zakaz-') AND map.order_number ~ '^[0-9]{4}$'",
    )
    .bind(order_id)
    .fetch_optional(pool)
    .await?
    .ok_or(OrderEditError::NotFound)?;
    Ok(OrderDocumentNumber { number, revision })
}

pub(super) async fn update(
    pool: &PgPool,
    order_id: &str,
    number: &str,
    expected_revision: i64,
    actor: &QueueActionActor,
) -> Result<OrderDocumentNumber, OrderEditError> {
    let mut tx = pool.begin().await?;
    // Also serializes the first write, when there is no document row to lock.
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM mini_production_maps
         WHERE id = $1 AND starts_with(id, 'zakaz-') AND order_number ~ '^[0-9]{4}$'
         FOR UPDATE",
    )
    .bind(order_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(OrderEditError::NotFound)?;
    let current_revision = sqlx::query_scalar::<_, i64>(
        "SELECT revision FROM mini_order_document_numbers WHERE order_id = $1",
    )
    .bind(order_id)
    .fetch_optional(&mut *tx)
    .await?
    .unwrap_or(0);
    if current_revision != expected_revision {
        return Err(OrderEditError::Conflict);
    }
    let revision = save_tx(&mut tx, order_id, number, actor).await?;
    tx.commit().await?;
    Ok(OrderDocumentNumber {
        number: number.to_owned(),
        revision,
    })
}

pub(crate) async fn save_tx(
    tx: &mut Transaction<'_, Postgres>,
    order_id: &str,
    number: &str,
    actor: &QueueActionActor,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO mini_order_document_numbers (order_id, number, updated_by_role, updated_by_ref)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (order_id) DO UPDATE
             SET number = EXCLUDED.number, revision = mini_order_document_numbers.revision + 1,
                 updated_by_role = EXCLUDED.updated_by_role, updated_by_ref = EXCLUDED.updated_by_ref,
                 updated_at = now()
         RETURNING revision",
    )
    .bind(order_id)
    .bind(number)
    .bind(&actor.role)
    .bind(&actor.ref_)
    .fetch_one(&mut **tx)
    .await
}
