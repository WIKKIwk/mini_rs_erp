//! Opening stock is a real receipt, independent of a worker or a new cutting job.
use super::cutting_work::{CUTTING_WAREHOUSE_SCOPE, cutting_warehouse, roll_item};
use super::*;
use crate::core::gscale::{
    epc::GscaleEpcGenerator,
    models::{
        CreateMaterialReceiptDraftInput, MaterialReceiptPrintRequest, RawMaterialStockDeleteInput,
    },
    ports::EpcSource,
};
use crate::core::preparation::{decimal_text, roll_limit};
use crate::core::quantity::{ERP_QUANTITY_FACTOR, erp_quantity_to_units, positive_erp_quantity};
use crate::db::postgres_gscale_receipt as receipts;
use serde::{Deserialize, Serialize};

// Opening stock is not part of a cutting plan's filler budget.
const MAX_OPENING_ASTATKA_M: i64 = 40_000;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OpeningRoll {
    request_id: String,
    order_id: String,
    material_id: String,
    micron: u32,
    width_mm: f64,
    metres: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_remaining_m: Option<f64>,
    kg: f64,
    warehouse: String,
}

#[derive(Serialize)]
struct Target {
    order_id: String,
    code: String,
    title: String,
    closed: bool,
    material_id: String,
    material: String,
    micron: u32,
    width_mm: f64,
    roll_limit_m: Option<f64>,
    total_m: f64,
    remaining_m: f64,
    #[serde(skip)]
    specification_key: String,
}

impl OpeningRoll {
    fn astatka_units(
        &self,
        remaining: f64,
        order_width_mm: f64,
        limit: Option<f64>,
    ) -> Result<i64, PreparationError> {
        if [self.metres, self.width_mm, self.kg]
            .iter()
            .any(|&v| positive_erp_quantity(v) != Some(v))
            || self.kg < 0.1
            || self.micron == 0
            || self.warehouse.trim().is_empty()
        {
            return Err(PreparationError::Invalid(
                "Rulon o‘lchamlari yoki vazni noto‘g‘ri",
            ));
        }
        // Match the order-linked material receipt, independent of the next machine.
        let delta = erp_quantity_to_units(self.width_mm - order_width_mm)
            .ok_or(PreparationError::Invalid("Buyurtma eni noto‘g‘ri"))?;
        if !(-10 * ERP_QUANTITY_FACTOR..=40 * ERP_QUANTITY_FACTOR).contains(&delta) {
            return Err(PreparationError::Invalid(
                "Rulon eni buyurtmadan 10 mm dan ortiq tor yoki 40 mm dan ortiq keng",
            ));
        }
        if limit.is_some_and(|max| self.metres > max) {
            return Err(PreparationError::Invalid(
                "Rulon metraji mikron bo‘yicha apparat limitidan oshdi",
            ));
        }
        let left = erp_quantity_to_units(remaining).filter(|v| *v > 0).ok_or(
            PreparationError::Conflict("Buyurtma metraji to‘liq qoplangan"),
        )?;
        if self
            .expected_remaining_m
            .is_some_and(|v| erp_quantity_to_units(v) != Some(left))
        {
            return Err(PreparationError::Conflict(
                "Qolgan metraj o‘zgardi. Sahifani yangilang",
            ));
        }
        let length = erp_quantity_to_units(self.metres)
            .ok_or(PreparationError::Invalid("Rulon metraji noto‘g‘ri"))?;
        let tail = (length - left).max(0);
        if tail > MAX_OPENING_ASTATKA_M * ERP_QUANTITY_FACTOR {
            return Err(PreparationError::Invalid(
                "Astatka 40 000 m dan oshmasligi kerak",
            ));
        }
        Ok(tail)
    }
}

// The historical picker does not reopen production or grant queue access.
async fn targets(
    tx: &mut Transaction<'_, Postgres>,
    owner: &str,
    order: Option<&str>,
) -> Result<Vec<Target>, PreparationError> {
    let assigned: BTreeMap<String, String> = sqlx::query_as(
        "SELECT material_id,material_name FROM mini_preparation_material_responsibilities
         WHERE principal_role='tayyorlov_masteri' AND principal_ref=$1",
    )
    .bind(owner)
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .collect();
    if assigned.is_empty() {
        return Ok(vec![]);
    }
    let settings: Value = sqlx::query_scalar(if order.is_some() {
        "SELECT settings_json FROM mini_preparation_apparatus_settings WHERE owner_ref=$1 FOR SHARE"
    } else {
        "SELECT settings_json FROM mini_preparation_apparatus_settings WHERE owner_ref=$1"
    })
    .bind(owner)
    .fetch_optional(&mut **tx)
    .await?
    .unwrap_or_default();
    let keys = assigned
        .iter()
        .map(|(id, name)| {
            (
                id.as_str(),
                crate::core::calculate_materials::normalize_key(name),
            )
        })
        .collect::<Vec<_>>();
    let rows = sqlx::query(
        "SELECT m.id, COALESCE(NULLIF(n.number,''),NULLIF(m.order_number,''),NULLIF(m.code,''),m.id) AS code,
          m.title, m.lifecycle_status IN ('production_completed','closed') AS closed,
          CASE WHEN jsonb_typeof(m.map_json->'order_kg')='number' THEN (m.map_json->>'order_kg')::float8 END AS kg,
          (m.map_json->>'width_mm')::float8 AS width, (m.map_json->>'base_length')::float8 AS length
         FROM mini_production_maps m LEFT JOIN mini_order_document_numbers n ON n.order_id=m.id
         WHERE m.id LIKE 'zakaz-%' AND ($1::text IS NULL OR m.id=$1)
           AND m.lifecycle_status IN ('released','in_progress','production_completed','closed')
           AND jsonb_typeof(m.map_json->'width_mm')='number'
           AND jsonb_typeof(m.map_json->'base_length')='number'
         ORDER BY m.created_at DESC, m.id"
    ).bind(order).fetch_all(&mut **tx).await?;
    let ids = rows
        .iter()
        .map(|row| row.try_get::<&str, _>("id"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut specs =
        sqlx::query_as::<_, (String, orders::VecLayerSpecs)>(include_str!("order_microns.sql"))
            .bind(&ids)
            .fetch_all(&mut **tx)
            .await?
            .into_iter()
            .map(|(id, spec)| (id, orders::planned_layers(spec.0, &keys)))
            .filter(|(_, layers)| !layers.is_empty())
            .collect::<BTreeMap<_, _>>();
    let ids = specs.keys().map(String::as_str).collect::<Vec<_>>();
    let allocations = order_progress::opening_allocations(tx, owner, &ids).await?;
    let mut result = Vec::new();
    for row in rows {
        let id: String = row.try_get("id")?;
        let Some(layers) = specs.remove(&id) else {
            continue;
        };
        let width: f64 = row.try_get("width")?;
        let length: f64 = row.try_get("length")?;
        if positive_erp_quantity(width).is_none() || positive_erp_quantity(length).is_none() {
            continue;
        }
        let progress = order_progress::calculate(
            &layers,
            Some(length),
            allocations.get(&id).map(Vec::as_slice).unwrap_or_default(),
            None,
        );
        let mut budgets = BTreeMap::new();
        for (key, layer) in layers.iter().cloned().zip(progress.layers) {
            let (total, left) = budgets.entry(key).or_insert((0., 0.));
            *total += length;
            *left += layer.remaining_m;
        }
        for ((material_id, micron), (total_m, remaining)) in budgets {
            let Some(remaining_m) = positive_erp_quantity(remaining) else {
                continue;
            };
            if micron == 0 {
                continue;
            }
            result.push(Target {
                order_id: id.clone(),
                code: row.try_get("code")?,
                title: row.try_get("title")?,
                closed: row.try_get("closed")?,
                material: assigned[&material_id].clone(),
                specification_key: cut_acknowledgements::specification_key(
                    &id,
                    &material_id,
                    Some(width),
                    Some(length),
                    row.try_get("kg")?,
                    layers
                        .iter()
                        .filter(|(m, _)| m == &material_id)
                        .map(|(_, v)| *v)
                        .collect(),
                ),
                material_id,
                micron,
                width_mm: width,
                roll_limit_m: roll_limit(&settings, micron),
                total_m,
                remaining_m,
            });
        }
    }
    Ok(result)
}

async fn lock_assignment(
    tx: &mut Transaction<'_, Postgres>,
    owner: &str,
    material: &str,
) -> Result<(), PreparationError> {
    // Assignments are inserted/deleted. The app role lacks UPDATE for FOR SHARE.
    sqlx::query("LOCK TABLE mini_preparation_material_responsibilities IN SHARE MODE")
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "SELECT material_id FROM mini_preparation_material_responsibilities
            WHERE principal_role='tayyorlov_masteri' AND principal_ref=$1 AND material_id=$2",
    )
    .bind(owner)
    .bind(material)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(PreparationError::Forbidden)?;
    Ok(())
}

impl PostgresPreparationStore {
    pub(super) async fn opening_page_tx(
        tx: &mut Transaction<'_, Postgres>,
        owner: &str,
        read_orders: bool,
        read_rolls: bool,
    ) -> Result<Value, PreparationError> {
        let warehouses: Vec<String> = sqlx::query_scalar(&format!(
            "SELECT w.name {CUTTING_WAREHOUSE_SCOPE} ORDER BY w.name"
        ))
        .bind(owner)
        .fetch_all(&mut **tx)
        .await?;
        let orders = if read_orders {
            targets(tx, owner, None).await?
        } else {
            Vec::new()
        };
        let rolls: Vec<Value> = if read_rolls {
            sqlx::query_scalar(&format!(
            "SELECT jsonb_build_object('barcode',r.barcode,'warehouse',r.warehouse,
             'code',r.payload_json#>>'{{opening_wip,code}}','title',r.payload_json#>>'{{opening_wip,title}}',
             'material',r.payload_json->>'item_name','micron',r.micron,'width_mm',r.width_mm,'metres',r.length_m,'kg',r.qty,
             'astatka_m',COALESCE((r.payload_json#>>'{{order_assignment,astatka,metres}}')::numeric,0),
             'can_cancel',({AVAILABLE_STOCK} AND s.qty=r.qty AND s.warehouse=r.warehouse
                AND NOT EXISTS(SELECT 1 FROM mini_raw_material_events e
                    WHERE e.barcode_key=lower(r.barcode) AND e.event_type<>'receipt_posted')))
             FROM mini_gscale_receipts r JOIN mini_raw_material_stock s ON s.source_receipt_id=r.name AND s.barcode=r.barcode
             WHERE r.payload_json->>'actor_role'='tayyorlov_masteri' AND r.payload_json->>'actor_ref'=$1
             AND r.status='submitted' AND r.payload_json ? 'opening_wip' AND NOT (r.payload_json ? 'stock_soft_deleted')
             AND EXISTS (SELECT 1 FROM mini_preparation_material_responsibilities mr
                 WHERE mr.principal_role='tayyorlov_masteri' AND mr.principal_ref=$1
                   AND mr.material_id=r.payload_json#>>'{{opening_wip,material_id}}')
             AND r.warehouse=ANY($2::text[]) ORDER BY r.created_at DESC,r.barcode"
        )).bind(owner).bind(&warehouses).fetch_all(&mut **tx).await?
        } else {
            Vec::new()
        };
        Ok(
            json!({"orders":orders,"warehouses":warehouses,"rolls":rolls,"astatka_limit_m":MAX_OPENING_ASTATKA_M}),
        )
    }

    pub(crate) async fn receive_opening(
        &self,
        actor: &Principal,
        roll: OpeningRoll,
    ) -> Result<Value, PreparationError> {
        let owner = &actor.ref_;
        let mut tx = self.begin(owner, &roll.request_id).await?;
        cut_acknowledgements::lock_orders(&mut tx, &[&roll.order_id]).await?;
        let warehouse = cutting_warehouse(&mut tx, owner, Some(&roll.warehouse)).await?;
        assigned_warehouse(&mut tx, owner, &warehouse).await?;
        lock_assignment(&mut tx, owner, &roll.material_id).await?;
        let existing: Option<(String,Value,bool)> = sqlx::query_as(
            "SELECT barcode,payload_json#>'{opening_wip,request}', payload_json ? 'stock_soft_deleted'
             FROM mini_gscale_receipts WHERE payload_json->>'actor_role'='tayyorlov_masteri'
               AND payload_json->>'actor_ref'=$1 AND payload_json#>>'{opening_wip,request,request_id}'=$2"
        ).bind(owner).bind(&roll.request_id).fetch_optional(&mut *tx).await?;
        if let Some((barcode, request, deleted)) = existing {
            if request != json!(roll) || deleted {
                return Err(PreparationError::Conflict(
                    "Bu kirim avval saqlangan yoki bekor qilingan",
                ));
            }
            return Ok(json!({"barcode":barcode,"warehouse":warehouse}));
        }
        let target = targets(&mut tx, owner, Some(&roll.order_id))
            .await?
            .into_iter()
            .find(|t| t.material_id == roll.material_id && t.micron == roll.micron)
            .ok_or(PreparationError::Conflict(
                "Buyurtma o‘zgargan yoki metraj to‘liq qoplangan",
            ))?;
        let tail = roll.astatka_units(target.remaining_m, target.width_mm, target.roll_limit_m)?;
        let mut assignment = json!({"order_id":roll.order_id,"order_code":target.code,"material_id":roll.material_id});
        if tail > 0 {
            assignment["astatka"] =
                json!({"order_id":roll.order_id,"code":target.code,"metres":decimal_text(tail)});
        }
        let (item_code, item_name) =
            roll_item(&mut tx, &roll.material_id, &target.material).await?;
        let barcode = GscaleEpcGenerator::new().next_epc();
        let input = CreateMaterialReceiptDraftInput {
            item_code,
            item_name,
            warehouse: warehouse.clone(),
            qty: roll.kg,
            barcode: barcode.clone(),
            width_mm: Some(roll.width_mm),
            micron: Some(f64::from(roll.micron)),
            length_m: Some(roll.metres),
            actor_role: "tayyorlov_masteri".into(),
            actor_ref: owner.clone(),
            actor_display_name: actor.display_name.clone(),
            order_assignment: Some(assignment),
        };
        let payload = json!({"item_name":input.item_name,"actor_role":input.actor_role,"actor_ref":owner,
            "actor_display_name":actor.display_name,"order_assignment":input.order_assignment,
            "opening_wip":{"request":roll,"material_id":target.material_id,"code":target.code,"title":target.title}});
        receipts::insert_prepared_receipt(&mut tx, input, payload, None)
            .await
            .map_err(|e| {
                tracing::error!(%e,"opening roll receipt failed");
                PreparationError::StoreFailed
            })?;
        // Replace this master's manual acknowledgement with actual metres.
        sqlx::query("UPDATE mini_preparation_cut_acknowledgements SET reversed_at=now(),reversed_by=$1,
            reversal_request_id='opening:'||$4::text,reversal_digest=$4 WHERE order_id=$2 AND material_id=$3
            AND confirmed_by=$1 AND reversed_at IS NULL AND specification_key=$5")
            .bind(owner).bind(&roll.order_id).bind(&roll.material_id).bind(&barcode).bind(&target.specification_key).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(json!({"barcode":barcode,"warehouse":warehouse}))
    }

    pub(crate) async fn opening_label(
        &self,
        owner: &str,
        barcode: &str,
    ) -> Result<MaterialReceiptPrintRequest, PreparationError> {
        receipts::opening_label(&self.pool, owner, barcode)
            .await?
            .ok_or(PreparationError::Forbidden)
    }

    pub(crate) async fn cancel_opening(
        &self,
        actor: &Principal,
        barcode: &str,
    ) -> Result<String, PreparationError> {
        let owner = &actor.ref_;
        let mut tx = self.begin(owner, "cancel-opening").await?;
        let (order,warehouse,material): (String,String,String) = sqlx::query_as(
            "SELECT payload_json#>>'{order_assignment,order_id}',warehouse,payload_json#>>'{opening_wip,material_id}'
             FROM mini_gscale_receipts WHERE barcode=$2 AND status='submitted' AND payload_json->>'actor_ref'=$1
               AND payload_json->>'actor_role'='tayyorlov_masteri' AND payload_json ? 'opening_wip'"
        ).bind(owner).bind(barcode).fetch_optional(&mut *tx).await?.ok_or(PreparationError::Forbidden)?;
        cut_acknowledgements::lock_orders(&mut tx, &[&order]).await?;
        assigned_warehouse(&mut tx, owner, &warehouse).await?;
        lock_assignment(&mut tx, owner, &material).await?;
        let locked =
            || PreparationError::Conflict("Band yoki ishlatilgan rulonni bekor qilib bo‘lmaydi");
        sqlx::query(
            "SELECT s.id FROM mini_raw_material_stock s JOIN mini_gscale_receipts r
            ON s.source_receipt_id=r.name AND s.barcode=r.barcode WHERE s.barcode=$1 AND s.qty=r.qty
            AND NOT EXISTS(SELECT 1 FROM mini_raw_material_events e WHERE e.barcode_key=lower($1)
               AND e.event_type<>'receipt_posted') FOR UPDATE OF s",
        )
        .bind(barcode)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(locked)?;
        receipts::delete_stock_tx(
            &mut tx,
            RawMaterialStockDeleteInput {
                barcode: barcode.into(),
                expected_warehouse: warehouse.clone(),
                actor_role: "tayyorlov_masteri".into(),
                actor_ref: owner.clone(),
                actor_display_name: actor.display_name.clone(),
            },
        )
        .await
        .map_err(|_| locked())?;
        tx.commit().await?;
        Ok(warehouse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_roll_uses_the_material_receipt_width_range() {
        let mut roll = OpeningRoll {
            request_id: "request-1".into(),
            expected_remaining_m: None,
            order_id: "zakaz-1".into(),
            material_id: "film".into(),
            micron: 50,
            width_mm: 490.,
            metres: 3000.,
            kg: 90.,
            warehouse: "A".into(),
        };
        for width in [480., 490., 510.5, 530.] {
            roll.width_mm = width;
            assert!(
                roll.astatka_units(12000., 490., Some(6000.)).is_ok(),
                "{width}"
            );
        }
        for width in [479.999999, 530.000001, 0., f64::NAN] {
            roll.width_mm = width;
            assert!(
                roll.astatka_units(12000., 490., Some(6000.)).is_err(),
                "{width}"
            );
        }
        roll.width_mm = 530.2;
        assert!(roll.astatka_units(12000., 490.2, Some(6000.)).is_ok());
    }

    #[test]
    fn opening_roll_limits_physical_metres_and_only_credits_remaining() {
        let mut roll = OpeningRoll {
            request_id: "request-1".into(),
            expected_remaining_m: None,
            order_id: "zakaz-1".into(),
            material_id: "film".into(),
            micron: 20,
            width_mm: 600.,
            metres: 13000.,
            kg: 90.,
            warehouse: "A".into(),
        };
        let limit = roll_limit(&Value::Null, roll.micron);
        assert_eq!(
            roll.astatka_units(12000., 600., limit).unwrap(),
            1000 * ERP_QUANTITY_FACTOR
        );
        assert!(roll.astatka_units(20000., 600., Some(12999.)).is_err());
        assert!(roll.astatka_units(0., 600., limit).is_err());
        roll.metres = 3000.;
        assert_eq!(roll.astatka_units(12000., 600., limit).unwrap(), 0);
        assert_eq!(roll.astatka_units(3000., 600., limit).unwrap(), 0);
        assert_eq!(roll.astatka_units(2999.999999, 600., limit).unwrap(), 1);
        roll.metres = 40001.;
        assert_eq!(
            roll.astatka_units(1., 600., None).unwrap(),
            40000 * ERP_QUANTITY_FACTOR
        );
        assert!(roll.astatka_units(0.999999, 600., None).is_err());
        roll.metres = 0.;
        assert!(roll.astatka_units(12000., 600., limit).is_err());
    }
}
