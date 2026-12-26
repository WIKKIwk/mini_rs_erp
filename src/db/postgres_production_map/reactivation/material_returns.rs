//! The request event identifies one physical handoff, even if a roll is used again.
use super::*;
use crate::core::production_map::{
    MaterialReturnConfirmation, PendingMaterialReturn, ProductionQrRawMaterial,
};

fn denied() -> ProductionMapError {
    ProductionMapError::QueueActionNotAllowed
}
fn failed(_: sqlx::Error) -> ProductionMapError {
    ProductionMapError::StoreFailed
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Receipt {
    order_id: String,
    apparatus: String,
    session_id: String,
    warehouse: String,
    material: ProductionQrRawMaterial,
    worker: String,
    comment: String,
}

impl Receipt {
    fn event(&self, actor: &QueueActionActor, request: Option<&str>) -> RawMaterialEventDraft {
        let m = &self.material;
        let (kind, before, after, key) = match request {
            None => (
                "return_requested",
                "in_use",
                "return_pending",
                format!(
                    "return-request:{}:{}",
                    self.session_id,
                    m.stock_id.as_deref().unwrap_or_default()
                ),
            ),
            Some(id) => (
                "return_accepted",
                "return_pending",
                "available",
                format!("return-accept:{id}"),
            ),
        };
        RawMaterialEventDraft {
            idempotency_key: key,
            event_type: kind.into(),
            warehouse: self.warehouse.clone(),
            barcode: m.barcode.clone(),
            item_code: m.item_code.clone(),
            item_name: m.item_name.clone(),
            qty_delta: 0.0,
            uom: m.uom.clone().unwrap_or_default(),
            stock_status_before: Some(before.into()),
            stock_status_after: Some(after.into()),
            order_id: Some(self.order_id.clone()),
            apparatus: Some(self.apparatus.clone()),
            actor_role: actor.role.clone(),
            actor_ref: actor.ref_.clone(),
            actor_display_name: actor.display_name.clone(),
            owner_role: String::new(),
            owner_ref: String::new(),
            owner_display_name: String::new(),
            source_type: "order_assignment".into(),
            source_id: self.session_id.clone(),
            source_line_ref: m.stock_id.clone(),
            correlation_id: request.map(str::to_owned),
            payload_json: json!(self),
        }
    }
}

pub(in crate::db::postgres_production_map) async fn request(
    tx: &mut Transaction<'_, Postgres>,
    session: &OrderRunSession,
    actor: &QueueActionActor,
    confirmation: &MaterialReturnConfirmation,
    assignments: &[Value],
    originals: &[Value],
    checkpoint: &Value,
) -> Result<(), ProductionMapError> {
    for m in &confirmation.materials {
        let stock_id = m
            .stock_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .ok_or_else(denied)?;
        let qty = m.source_qty.filter(|q| *q > 0.).ok_or_else(denied)?;
        let uom = m
            .uom
            .as_deref()
            .filter(|u| !u.is_empty())
            .ok_or_else(denied)?;
        let assignment = assignments
            .iter()
            .find(|a| field(a, "barcode").eq_ignore_ascii_case(&m.barcode))
            .ok_or_else(denied)?;
        if originals.contains(assignment)
            || field(assignment, "item_code") != m.item_code
            || assignment["payload_json"]
                .get("layer_remainder_operation_id")
                .is_some()
            || checkpoint["raw"]
                .as_array()
                .ok_or_else(denied)?
                .iter()
                .any(|r| {
                    field(r, "id") == stock_id
                        || field(r, "barcode").eq_ignore_ascii_case(&m.barcode)
                })
        {
            return Err(denied());
        }
        // The mounted roll must still be whole, at the same station and in the same order.
        let warehouse:String=sqlx::query_scalar("SELECT s.warehouse FROM mini_raw_material_stock s
            WHERE s.id=$1 AND lower(s.barcode)=lower($2) AND s.status='in_use' AND s.reserved_order_id=$3
              AND s.qty::float8=$4 AND s.uom=$5 AND s.item_code=$6
              AND s.payload_json->>'in_use_order_id'=$3
              AND coalesce(s.payload_json->>'inventory_transfer_id','')=''
              AND (SELECT e.event_type='usage_started' AND e.order_id=$3 AND e.canonical_apparatus_id=$7
                   AND e.payload_json->>'stock_id'=s.id FROM mini_raw_material_events e
                   WHERE e.barcode_key=lower(s.barcode) ORDER BY e.id DESC LIMIT 1)
            FOR UPDATE OF s")
            .bind(stock_id).bind(&m.barcode).bind(&session.order_id).bind(qty).bind(uom).bind(&m.item_code).bind(&session.apparatus)
            .fetch_optional(&mut **tx).await.map_err(failed)?.ok_or_else(denied)?;
        let receipt = Receipt {
            order_id: session.order_id.clone(),
            apparatus: session.apparatus.clone(),
            session_id: session.session_id.clone(),
            warehouse,
            material: m.clone(),
            worker: actor.display_name.clone(),
            comment: confirmation.comment.trim().into(),
        };
        let id = insert_raw_material_event_tx(tx, receipt.event(actor, None))
            .await
            .map_err(failed)?
            .ok_or_else(denied)?;
        sqlx::query("UPDATE mini_raw_material_stock SET status='return_pending',
          payload_json=(payload_json-'in_use_order_id')||jsonb_build_object('pending_return_id',$2::text),updated_at=now() WHERE id=$1")
          .bind(stock_id).bind(id).execute(&mut **tx).await.map_err(failed)?;
        let removed=sqlx::query("DELETE FROM mini_raw_material_assignments WHERE lower(barcode)=lower($1) AND order_id=$2 AND canonical_apparatus_id=$3")
          .bind(&m.barcode).bind(&session.order_id).bind(&session.apparatus).execute(&mut **tx).await.map_err(failed)?;
        if removed.rows_affected() != 1 {
            return Err(denied());
        }
    }
    Ok(())
}

pub(in crate::db::postgres_production_map) async fn pending(
    store: &PostgresProductionMapStore,
    groups: &[String],
) -> Result<Vec<PendingMaterialReturn>, ProductionMapError> {
    let rows: Vec<(String, sqlx::types::Json<Receipt>)> = sqlx::query_as(
        "SELECT e.event_id,e.payload_json FROM mini_raw_material_stock s
         JOIN mini_raw_material_events e ON e.event_id=s.payload_json->>'pending_return_id'
         JOIN mini_items i ON i.code=s.item_code
         WHERE s.status='return_pending' AND e.event_type='return_requested'
           AND lower(i.item_group)=ANY($1) ORDER BY e.id",
    )
    .bind(groups)
    .fetch_all(&store.pool)
    .await
    .map_err(failed)?;
    Ok(rows
        .into_iter()
        .map(|(return_id, sqlx::types::Json(r))| PendingMaterialReturn {
            return_id,
            order_id: r.order_id,
            apparatus: r.apparatus,
            worker: r.worker,
            comment: r.comment,
            barcode: r.material.barcode,
            item_name: r.material.item_name,
            qty: r.material.source_qty.unwrap_or_default(),
            uom: r.material.uom.unwrap_or_default(),
        })
        .collect())
}

pub(in crate::db::postgres_production_map) async fn accept(
    store: &PostgresProductionMapStore,
    id: &str,
    groups: &[String],
    actor: &QueueActionActor,
) -> Result<String, ProductionMapError> {
    if actor.role != "material_taminotchi" || actor.ref_.trim().is_empty() {
        return Err(denied());
    }
    let mut tx = store.pool.begin().await.map_err(failed)?;
    let sqlx::types::Json(r):sqlx::types::Json<Receipt>=sqlx::query_scalar(
        "SELECT e.payload_json FROM mini_raw_material_events e JOIN mini_items i ON i.code=e.item_code
         WHERE e.event_type='return_requested' AND e.event_id=$1 AND lower(i.item_group)=ANY($2)")
        .bind(id).bind(groups).fetch_optional(&mut *tx).await.map_err(failed)?.ok_or_else(denied)?;
    let m = &r.material;
    let stock_id = m.stock_id.as_deref().ok_or_else(denied)?;
    sqlx::query("SELECT id FROM mini_raw_material_stock WHERE id=$1 FOR UPDATE")
        .bind(stock_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(failed)?
        .ok_or_else(denied)?;
    let prior: Option<String> = sqlx::query_scalar(
        "SELECT actor_ref FROM mini_raw_material_events WHERE idempotency_key=$1",
    )
    .bind(format!("return-accept:{id}"))
    .fetch_optional(&mut *tx)
    .await
    .map_err(failed)?;
    if let Some(owner) = prior {
        return if owner == actor.ref_ {
            Ok(r.warehouse)
        } else {
            Err(denied())
        };
    }
    let result=sqlx::query("UPDATE mini_raw_material_stock s SET status='available',reserved_order_id='',
            payload_json=payload_json-'pending_return_id',updated_at=now()
            WHERE s.id=$1 AND s.status='return_pending' AND s.payload_json->>'pending_return_id'=$2
            AND s.reserved_order_id=$3 AND s.qty::float8=$4 AND s.uom=$5 AND s.item_code=$6 AND s.warehouse=$7
            AND lower(s.barcode)=lower($8) AND NOT EXISTS(SELECT 1 FROM mini_raw_material_assignments a WHERE lower(a.barcode)=lower(s.barcode))")
        .bind(stock_id).bind(id).bind(&r.order_id).bind(m.source_qty).bind(&m.uom).bind(&m.item_code).bind(&r.warehouse).bind(&m.barcode)
        .execute(&mut *tx).await.map_err(failed)?;
    if result.rows_affected() != 1 {
        return Err(denied());
    }
    insert_raw_material_event_tx(&mut tx, r.event(actor, Some(id)))
        .await
        .map_err(failed)?
        .ok_or_else(denied)?;
    tx.commit().await.map_err(failed)?;
    Ok(r.warehouse)
}
