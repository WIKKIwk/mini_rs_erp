use super::{PostgresPreparationStore, cutting_work::LEGACY_FEED};
use crate::core::preparation::{
    PreparationError,
    cutting_work::{CuttingPlan, build_guided_roll, needs_rezka},
};
use serde_json::{Value, json};
use sqlx::types::Json;

impl PostgresPreparationStore {
    pub(crate) async fn legacy_rezka_layout(
        &self,
        master: &str,
        barcode: &str,
        confirmation: Option<(&str, &[String])>,
    ) -> Result<Value, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let lock = if confirmation.is_some() {
            " FOR UPDATE OF s"
        } else {
            ""
        };
        let row: Option<(String, String, f64, Json<CuttingPlan>, Option<String>, String)> = sqlx::query_as(&format!(
            "SELECT s.id,extract(epoch FROM s.updated_at)::text,s.width_mm::float8,j.plan,{LEGACY_FEED},s.length_m::text
             FROM mini_raw_material_stock s
             JOIN mini_gscale_receipts r ON r.name=s.source_receipt_id AND r.barcode=s.barcode
             JOIN mini_preparation_cutting_jobs j ON j.id::text=r.payload_json->>'cutting_job_id'
             WHERE lower(s.barcode)=lower($2) AND s.status IN ('available','on_paddon')
               AND s.qty>0 AND s.width_mm>0 AND s.length_m>0 AND s.reserved_order_id=''
               AND NOT (s.payload_json ? 'guided_roll')
               AND NOT COALESCE((r.payload_json#>'{{order_assignment}}') ? 'guided_roll',false)
               AND btrim(COALESCE(s.payload_json->>'inventory_transfer_id',''))=''
               AND NOT EXISTS (SELECT 1 FROM mini_raw_material_assignments a
                               WHERE lower(a.barcode)=lower(s.barcode))
               AND EXISTS (SELECT 1 FROM mini_warehouse_assignments w
                           WHERE w.principal_role='tayyorlov_masteri' AND w.principal_ref=$1
                             AND w.assignment_kind='warehouse' AND lower(w.warehouse_name)=lower(s.warehouse))
               AND r.status='submitted' AND r.payload_json->>'actor_role'='tayyorlov_masteri'
               AND r.payload_json->>'actor_ref'=$1 AND j.submitted_by=$1
               AND COALESCE(r.payload_json#>>'{{order_assignment,order_id}}','')='' {lock}",
        ))
        .bind(master)
        .bind(barcode.trim())
        .fetch_optional(&mut *tx)
        .await?;
        let (id, revision, width, Json(plan), offset, length) = row.ok_or(PreparationError::Conflict(
            "Tasdiqlash uchun bo‘sh, sxemasiz Tayyorlov ruloni topilmadi",
        ))?;
        let lane_count: u64 = plan
            .orders
            .iter()
            .map(|order| u64::from(order.dimensions.lanes))
            .sum();
        if !needs_rezka(&plan.orders, &plan.variants) || lane_count > 100 {
            return Err(PreparationError::Invalid(
                "Eski rulon uchun 2–100 ta kadrli bichim kerak",
            ));
        }
        if let Some((expected_revision, order)) = confirmation {
            if revision != expected_revision {
                return Err(PreparationError::Conflict(
                    "Rulon o‘zgargan. QR ni qayta skanerlang",
                ));
            }
            let settings: Value = sqlx::query_scalar(
                "SELECT settings_json FROM mini_preparation_apparatus_settings WHERE owner_ref=$1 FOR SHARE",
            ).bind(master).fetch_optional(&mut *tx).await?.unwrap_or(Value::Null);
            let layout = build_guided_roll(
                &settings,
                &plan.orders,
                &plan.variants,
                order,
                plan.extra_width_mm,
                width,
            )?;
            let layout = layout.segment(
                offset.as_deref().map(crate::core::preparation::decimal).transpose()?.unwrap_or(0),
                crate::core::preparation::decimal(&length)?,
            ).map_err(|_| PreparationError::Invalid("Rulon metraji noto‘g‘ri"))?;
            sqlx::query("UPDATE mini_raw_material_stock SET
                payload_json=payload_json || jsonb_build_object('guided_roll',$2::jsonb,'requires_rezka',true),
                updated_at=clock_timestamp()
                WHERE id=$1")
                .bind(&id)
                .bind(Json(layout))
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            return Ok(json!({"ok": true}));
        }
        tx.commit().await?;
        Ok(json!({"revision": revision, "orders": plan.orders}))
    }
}
