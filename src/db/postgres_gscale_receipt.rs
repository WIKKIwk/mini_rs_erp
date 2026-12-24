use std::collections::{BTreeMap, BTreeSet};

use async_trait::async_trait;
use sqlx::{PgPool, Postgres, Transaction};

use crate::core::auth::models::Principal;
use crate::core::gscale::models::{
    CreateMaterialReceiptDraftInput, MaterialReceiptDraft, MaterialReceiptPrintRequest, RawMaterialStockDeleteInput,
    RawMaterialStockEntry, RawMaterialStockUpdateInput,
};
use crate::core::gscale::ports::{GscalePortError, MaterialReceiptStorePort};
use crate::core::quantity::positive_erp_quantity;
use crate::db::postgres_raw_material_events::{
    RawMaterialEventDraft, insert_raw_material_event_tx,
};

#[derive(Clone)]
pub struct PostgresGscaleReceiptStore {
    pool: PgPool,
}

impl PostgresGscaleReceiptStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

include!("postgres_gscale_receipt_store.rs");

#[derive(sqlx::FromRow)]
struct MaterialReceiptRow {
    name: String,
    item_code: String,
    warehouse: String,
    qty: f64,
    width_mm: Option<f64>,
    micron: Option<f64>,
    length_m: Option<f64>,
    uom: String,
    barcode: String,
    payload_json: serde_json::Value,
}

#[derive(Clone, sqlx::FromRow)]
struct RawMaterialStockRow {
    is_metalayzer: bool,
    id: String,
    warehouse: String,
    item_code: String,
    item_name: String,
    barcode: String,
    qty: f64,
    uom: String,
    status: String,
    reserved_order_id: String,
    source_receipt_id: String,
    width_mm: Option<f64>,
    micron: Option<f64>,
    length_m: Option<f64>,
}

async fn raw_material_stock_status_tx(
    tx: &mut Transaction<'_, Postgres>,
    barcode: &str,
) -> Result<Option<String>, GscalePortError> {
    sqlx::query_scalar::<_, String>(
        "SELECT status
         FROM mini_raw_material_stock
         WHERE lower(barcode) = lower($1)
         FOR UPDATE",
    )
    .bind(barcode.trim())
    .fetch_optional(&mut **tx)
    .await
    .map_err(|error| GscalePortError::StoreWrite(error.to_string()))
}

async fn upsert_raw_material_stock_tx(
    tx: &mut Transaction<'_, Postgres>,
    row: &MaterialReceiptRow,
) -> Result<(), GscalePortError> {
    let mut payload = serde_json::json!({
        "source_receipt_id": row.name.trim(),
        "source": "mini_gscale_receipts_submit",
        "preparation_formula": row.payload_json["order_assignment"]["preparation_formula"],
        "item_name": row_item_name(row),
        "width_mm": row.width_mm,
        "micron": row.micron,
        "length_m": row.length_m,
    });
    if let Some(actual) = row.payload_json["order_assignment"].get("astatka") {
        payload["astatka"] = actual.clone();
    }
    if let Some(tails) = row.payload_json["order_assignment"].get("lane_astatka") {
        payload["lane_astatka"] = tails.clone();
    }
    if row.payload_json["order_assignment"]["guided_roll"].is_object() {
        payload["requires_rezka"] = serde_json::json!(true);
    }
    let result = sqlx::query(
        "INSERT INTO mini_raw_material_stock (
             id, warehouse, item_code, item_name, barcode, qty, width_mm, micron, length_m,
             uom, status, source_receipt_id, payload_json
         )
         VALUES ($1, $2, $3, $4, $5,
                 ($6::double precision)::numeric(18,6),
                 ($7::double precision)::numeric(18,6),
                 ($8::double precision)::numeric(18,6),
                 ($9::double precision)::numeric(18,6),
                 $10, 'available', $11, $12)
         ON CONFLICT (barcode) DO UPDATE SET
           warehouse = excluded.warehouse,
           item_code = excluded.item_code,
           item_name = excluded.item_name,
           qty = excluded.qty,
           width_mm = excluded.width_mm,
           micron = excluded.micron,
           length_m = excluded.length_m,
           uom = excluded.uom,
           status = excluded.status,
           reserved_order_id = '',
           source_receipt_id = excluded.source_receipt_id,
           payload_json = excluded.payload_json,
           updated_at = now()
         WHERE mini_raw_material_stock.status <> 'deleted'",
    )
    .bind(raw_stock_id(&row.barcode))
    .bind(row.warehouse.trim())
    .bind(row.item_code.trim())
    .bind(row_item_name(row))
    .bind(row.barcode.trim())
    .bind(row.qty)
    .bind(row.width_mm)
    .bind(row.micron)
    .bind(row.length_m)
    .bind(row.uom.trim())
    .bind(row.name.trim())
    .bind(payload)
    .execute(&mut **tx)
    .await
    .map_err(|error| GscalePortError::StoreWrite(error.to_string()))?;
    if result.rows_affected() != 1 {
        return Err(GscalePortError::InvalidInput(
            "raw_material_stock_deleted".to_string(),
        ));
    }
    Ok(())
}

pub(crate) async fn post_cutting_receipt(
    tx: &mut Transaction<'_, Postgres>,
    input: CreateMaterialReceiptDraftInput,
    job_id: i64,
    worker: &Principal,
) -> Result<(), GscalePortError> {
    let payload = serde_json::json!({
        "item_name": input.item_name,
        "actor_role": "tayyorlov_masteri",
        "actor_ref": input.actor_ref,
        "cutting_job_id": job_id,
        "produced_by_ref": worker.ref_,
        "produced_by_name": worker.display_name,
        "order_assignment": input.order_assignment,
    });
    insert_prepared_receipt(tx, input, payload, Some((job_id, worker))).await
}

pub(crate) async fn insert_prepared_receipt(
    tx: &mut Transaction<'_, Postgres>,
    input: CreateMaterialReceiptDraftInput,
    payload: serde_json::Value,
    cutting: Option<(i64, &Principal)>,
) -> Result<(), GscalePortError> {
    let row = sqlx::query_as::<_, MaterialReceiptRow>(
        "INSERT INTO mini_gscale_receipts (
            name,status,item_code,warehouse,qty,width_mm,micron,length_m,uom,barcode,payload_json,submitted_at
         ) VALUES ($1,'submitted',$2,$3,($4::float8)::numeric,($5::float8)::numeric,
                   ($6::float8)::numeric,($7::float8)::numeric,'kg',$8,$9,clock_timestamp())
         RETURNING name,item_code,warehouse,qty::float8 AS qty,width_mm::float8 AS width_mm,
                   micron::float8 AS micron,length_m::float8 AS length_m,uom,barcode,payload_json",
    )
    .bind(receipt_name(&input.barcode))
    .bind(&input.item_code)
    .bind(&input.warehouse)
    .bind(input.qty)
    .bind(input.width_mm)
    .bind(input.micron)
    .bind(input.length_m)
    .bind(&input.barcode)
    .bind(payload)
    .fetch_one(&mut **tx)
    .await
    .map_err(|error| GscalePortError::StoreWrite(error.to_string()))?;
    upsert_raw_material_stock_tx(tx, &row).await?;
    let mut event = receipt_event_draft(&row, None);
    event.owner_role = event.actor_role;
    event.owner_ref = event.actor_ref;
    if let Some((job_id, worker)) = cutting {
        event.actor_role = "tayyorlov_ishchisi".into();
        event.actor_ref = worker.ref_.clone();
        event.actor_display_name = worker.display_name.clone();
        event.payload_json["cutting_job_id"] = serde_json::json!(job_id);
    } else {
        event.actor_role = "tayyorlov_masteri".into();
        event.actor_ref = input.actor_ref;
        event.payload_json["opening_wip"] = serde_json::json!(true);
    }
    insert_raw_material_event_tx(tx, event)
        .await
        .map_err(|error| GscalePortError::StoreWrite(error.to_string()))?;
    Ok(())
}

pub(crate) async fn cutting_receipt_label(
    pool: &PgPool,
    job_id: i64,
    worker: &str,
    barcode: &str,
) -> Result<Option<MaterialReceiptPrintRequest>, sqlx::Error> {
    let row: Option<MaterialReceiptRow> = sqlx::query_as(
        "SELECT r.name,r.item_code,r.warehouse,r.qty::float8 AS qty,r.width_mm::float8 AS width_mm,
                r.micron::float8 AS micron,r.length_m::float8 AS length_m,r.uom,r.barcode,r.payload_json
         FROM mini_gscale_receipts r
         JOIN mini_preparation_cutting_jobs j ON j.id=$1 AND j.worker_id=$2
         JOIN mini_preparation_team_memberships m ON m.worker_id=j.worker_id
              AND m.team_id=j.team_id AND m.ended_at IS NULL AND m.apparatus='preparation'
         JOIN mini_workers w ON w.id=j.worker_id AND w.active AND w.preparation_only
         JOIN mini_preparation_worker_credentials c ON c.worker_id=w.id AND c.credential_hash IS NOT NULL
         WHERE r.barcode=$3 AND r.status='submitted' AND r.payload_json->>'cutting_job_id'=j.id::text
           AND r.payload_json->>'produced_by_ref'=$2",
    )
    .bind(job_id)
    .bind(worker)
    .bind(barcode)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(prepared_label))
}

pub(crate) async fn opening_label(
    pool: &PgPool, owner: &str, barcode: &str,
) -> Result<Option<MaterialReceiptPrintRequest>, sqlx::Error> {
    let row = sqlx::query_as::<_, MaterialReceiptRow>(
        "SELECT name,item_code,warehouse,qty::float8 AS qty,width_mm::float8 AS width_mm,
                micron::float8 AS micron,length_m::float8 AS length_m,uom,barcode,payload_json
         FROM mini_gscale_receipts
         WHERE barcode=$2 AND status='submitted' AND payload_json->>'actor_ref'=$1
           AND payload_json->>'actor_role'='tayyorlov_masteri' AND payload_json ? 'opening_wip'
           AND NOT (payload_json ? 'stock_soft_deleted')
           AND EXISTS (SELECT 1 FROM mini_preparation_material_responsibilities mr
               WHERE ($3::text IS NULL OR mr.section_id=$3) AND mr.principal_role='tayyorlov_masteri' AND mr.principal_ref=$1
                 AND mr.material_id=mini_gscale_receipts.payload_json#>>'{opening_wip,material_id}')
           AND EXISTS (SELECT 1 FROM mini_warehouse_assignments a WHERE a.assignment_kind='warehouse'
               AND a.principal_role='tayyorlov_masteri' AND a.principal_ref=$1 AND lower(a.warehouse_name)=lower(mini_gscale_receipts.warehouse))",
    ).bind(owner).bind(barcode)
        .bind(crate::db::postgres_preparation::sections::current_section()).fetch_optional(pool).await?;
    Ok(row.map(prepared_label))
}

fn prepared_label(row: MaterialReceiptRow) -> MaterialReceiptPrintRequest {
    MaterialReceiptPrintRequest {
        item_name: row_item_name(&row).to_owned(),
        item_code: row.item_code,
        warehouse: row.warehouse,
        gross_qty: row.qty,
        width_mm: row.width_mm,
        micron: row.micron,
        length_m: row.length_m,
        unit: row.uom,
        label_kind: "material_product".into(),
        print_count: 1,
        ..Default::default()
    }
}

fn receipt_event_draft(
    row: &MaterialReceiptRow,
    previous_status: Option<String>,
) -> RawMaterialEventDraft {
    let actor_role = payload_string(&row.payload_json, "actor_role");
    let actor_ref = payload_string(&row.payload_json, "actor_ref");
    let actor_display_name = payload_string(&row.payload_json, "actor_display_name");
    let owner_is_material = actor_role.trim() == "material_taminotchi";
    RawMaterialEventDraft {
        idempotency_key: format!("receipt_posted:{}", row.name.trim()),
        event_type: "receipt_posted".to_string(),
        warehouse: row.warehouse.trim().to_string(),
        barcode: row.barcode.trim().to_string(),
        item_code: row.item_code.trim().to_string(),
        item_name: row_item_name(row).to_string(),
        qty_delta: row.qty,
        uom: row.uom.trim().to_string(),
        stock_status_before: previous_status,
        stock_status_after: Some("available".to_string()),
        order_id: row.payload_json["order_assignment"]["order_id"].as_str().map(str::to_string),
        apparatus: row.payload_json["order_assignment"]["apparatus"].as_str().map(str::to_string),
        actor_role: actor_role.clone(),
        actor_ref: actor_ref.clone(),
        actor_display_name: actor_display_name.clone(),
        owner_role: if owner_is_material {
            actor_role
        } else {
            String::new()
        },
        owner_ref: if owner_is_material {
            actor_ref
        } else {
            String::new()
        },
        owner_display_name: if owner_is_material {
            actor_display_name
        } else {
            String::new()
        },
        source_type: "gscale_receipt".to_string(),
        source_id: row.name.trim().to_string(),
        source_line_ref: Some(row.barcode.trim().to_string()),
        correlation_id: None,
        payload_json: serde_json::json!({
            "receipt_id": row.name.trim(),
            "preparation_formula": row.payload_json["order_assignment"]["preparation_formula"],
            "source_receipt_id": row.name.trim(),
            "width_mm": row.width_mm,
            "micron": row.micron,
            "length_m": row.length_m,
        }),
    }
}

fn row_item_name(row: &MaterialReceiptRow) -> &str {
    let item_name = row
        .payload_json
        .get("item_name")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim();
    if item_name.is_empty() {
        row.item_code.trim()
    } else {
        item_name
    }
}

fn payload_string(payload: &serde_json::Value, key: &str) -> String {
    payload
        .get(key)
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

async fn raw_material_stock_rows_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    barcodes: &[String],
) -> Result<BTreeMap<String, RawMaterialStockRow>, GscalePortError> {
    let rows = sqlx::query_as::<_, RawMaterialStockRow>(
        "SELECT id, warehouse, item_code, item_name, barcode,
                qty::float8 AS qty, width_mm::float8 AS width_mm,
                micron::float8 AS micron, length_m::float8 AS length_m, uom,
                status, reserved_order_id, source_receipt_id, is_metalayzer
         FROM mini_raw_material_stock
         WHERE lower(barcode) = ANY($1)
         FOR UPDATE",
    )
    .bind(barcodes)
    .fetch_all(&mut **tx)
    .await
    .map_err(|error| GscalePortError::StoreWrite(error.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|row| (stock_key(&row.barcode), row))
        .collect())
}

fn stock_status_event_draft(
    event_type: &str,
    row: &RawMaterialStockRow,
    stock_status_before: Option<String>,
    stock_status_after: Option<String>,
    order_id: &str,
    actor: (&str, &str, &str),
) -> RawMaterialEventDraft {
    let (actor_role, actor_ref, actor_display_name) = actor;
    let qty_delta = if event_type == "consumption_posted" {
        -row.qty
    } else {
        0.0
    };
    RawMaterialEventDraft {
        idempotency_key: format!(
            "{}:{}:{}",
            event_type,
            row.barcode.trim().to_ascii_uppercase(),
            order_id.trim()
        ),
        event_type: event_type.to_string(),
        warehouse: row.warehouse.trim().to_string(),
        barcode: row.barcode.trim().to_string(),
        item_code: row.item_code.trim().to_string(),
        item_name: row.item_name.trim().to_string(),
        qty_delta,
        uom: row.uom.trim().to_string(),
        stock_status_before,
        stock_status_after,
        order_id: Some(order_id.trim().to_string()),
        apparatus: None,
        actor_role: actor_role.trim().to_string(),
        actor_ref: actor_ref.trim().to_string(),
        actor_display_name: actor_display_name.trim().to_string(),
        owner_role: String::new(),
        owner_ref: String::new(),
        owner_display_name: String::new(),
        source_type: "consumption".to_string(),
        source_id: order_id.trim().to_string(),
        source_line_ref: Some(row.barcode.trim().to_string()),
        correlation_id: None,
        payload_json: serde_json::json!({
            "barcode": row.barcode.trim(),
            "order_id": order_id.trim(),
            "source_receipt_id": row.source_receipt_id.trim(),
        }),
    }
}

fn stock_key(barcode: &str) -> String {
    barcode.trim().to_ascii_lowercase()
}

fn row_to_draft(row: MaterialReceiptRow) -> MaterialReceiptDraft {
    MaterialReceiptDraft {
        order_assignment: row.payload_json.get("order_assignment").filter(|value| value.is_object()).cloned(),
        name: row.name,
        item_code: row.item_code,
        warehouse: row.warehouse,
        qty: row.qty,
        width_mm: row.width_mm,
        micron: row.micron,
        length_m: row.length_m,
        uom: row.uom,
        barcode: row.barcode,
    }
}

fn row_to_stock(row: RawMaterialStockRow) -> RawMaterialStockEntry {
    RawMaterialStockEntry {
        is_metalayzer: row.is_metalayzer,
        id: row.id,
        warehouse: row.warehouse,
        item_code: row.item_code,
        item_name: row.item_name,
        barcode: row.barcode,
        qty: row.qty,
        width_mm: row.width_mm,
        micron: row.micron,
        length_m: row.length_m,
        uom: row.uom,
        status: row.status,
        reserved_order_id: row.reserved_order_id,
        source_receipt_id: row.source_receipt_id,
    }
}

fn raw_material_stock_correction_event(
    previous: &RawMaterialStockRow,
    updated: &RawMaterialStockRow,
    input: &RawMaterialStockUpdateInput,
) -> RawMaterialEventDraft {
    let random: [u8; 16] = rand::random();
    let owner_is_material = input.actor_role.trim() == "material_taminotchi";
    RawMaterialEventDraft {
        idempotency_key: format!(
            "stock_corrected:{}",
            data_encoding::HEXLOWER.encode(&random)
        ),
        event_type: "stock_corrected".to_string(),
        warehouse: updated.warehouse.trim().to_string(),
        barcode: updated.barcode.trim().to_string(),
        item_code: updated.item_code.trim().to_string(),
        item_name: updated.item_name.trim().to_string(),
        qty_delta: updated.qty - previous.qty,
        uom: updated.uom.trim().to_string(),
        stock_status_before: Some(previous.status.trim().to_string()),
        stock_status_after: Some(updated.status.trim().to_string()),
        order_id: None,
        apparatus: None,
        actor_role: input.actor_role.trim().to_string(),
        actor_ref: input.actor_ref.trim().to_string(),
        actor_display_name: input.actor_display_name.trim().to_string(),
        owner_role: if owner_is_material {
            input.actor_role.trim().to_string()
        } else {
            String::new()
        },
        owner_ref: if owner_is_material {
            input.actor_ref.trim().to_string()
        } else {
            String::new()
        },
        owner_display_name: if owner_is_material {
            input.actor_display_name.trim().to_string()
        } else {
            String::new()
        },
        source_type: "stock_correction".to_string(),
        source_id: updated.source_receipt_id.trim().to_string(),
        source_line_ref: Some(updated.barcode.trim().to_string()),
        correlation_id: None,
        payload_json: serde_json::json!({
            "stock_id": updated.id.trim(),
            "source_receipt_id": updated.source_receipt_id.trim(),
            "previous_item_code": previous.item_code.trim(),
            "previous_item_name": previous.item_name.trim(),
            "previous_qty": previous.qty,
            "item_code": updated.item_code.trim(),
            "item_name": updated.item_name.trim(),
            "qty": updated.qty,
            "barcode_unchanged": true,
            "source_receipt_id_unchanged": true,
        }),
    }
}

fn raw_material_stock_delete_event(
    previous: &RawMaterialStockRow,
    deleted: &RawMaterialStockRow,
    input: &RawMaterialStockDeleteInput,
) -> RawMaterialEventDraft {
    let random: [u8; 16] = rand::random();
    let owner_is_material = input.actor_role.trim() == "material_taminotchi";
    let source_id = if deleted.source_receipt_id.trim().is_empty() {
        deleted.id.trim()
    } else {
        deleted.source_receipt_id.trim()
    };
    RawMaterialEventDraft {
        idempotency_key: format!("stock_deleted:{}", data_encoding::HEXLOWER.encode(&random)),
        event_type: "stock_deleted".to_string(),
        warehouse: deleted.warehouse.trim().to_string(),
        barcode: deleted.barcode.trim().to_string(),
        item_code: deleted.item_code.trim().to_string(),
        item_name: deleted.item_name.trim().to_string(),
        qty_delta: -previous.qty,
        uom: deleted.uom.trim().to_string(),
        stock_status_before: Some(previous.status.trim().to_string()),
        stock_status_after: Some(deleted.status.trim().to_string()),
        order_id: None,
        apparatus: None,
        actor_role: input.actor_role.trim().to_string(),
        actor_ref: input.actor_ref.trim().to_string(),
        actor_display_name: input.actor_display_name.trim().to_string(),
        owner_role: if owner_is_material {
            input.actor_role.trim().to_string()
        } else {
            String::new()
        },
        owner_ref: if owner_is_material {
            input.actor_ref.trim().to_string()
        } else {
            String::new()
        },
        owner_display_name: if owner_is_material {
            input.actor_display_name.trim().to_string()
        } else {
            String::new()
        },
        source_type: "stock_delete".to_string(),
        source_id: source_id.to_string(),
        source_line_ref: Some(deleted.barcode.trim().to_string()),
        correlation_id: None,
        payload_json: serde_json::json!({
            "stock_id": deleted.id.trim(),
            "source_receipt_id": deleted.source_receipt_id.trim(),
            "previous_qty": previous.qty,
            "soft_delete": true,
        }),
    }
}

fn normalized_unique_barcodes(barcodes: &[String]) -> Vec<String> {
    barcodes
        .iter()
        .map(|barcode| barcode.trim().to_ascii_lowercase())
        .filter(|barcode| !barcode.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn receipt_name(barcode: &str) -> String {
    format!("GSR-{}", barcode.trim().to_ascii_uppercase())
}

fn raw_stock_id(barcode: &str) -> String {
    format!("raw:{}", barcode.trim().to_ascii_lowercase())
}
