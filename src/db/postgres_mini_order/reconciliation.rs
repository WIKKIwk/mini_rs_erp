use super::{CalculateOrderTemplate, PgPool, ProductionMapDefinition};
use serde_json::{Value, json};
use std::collections::BTreeMap;

// A single statement sees the private calculation, materialized columns,
// map link and every product at the same snapshot. Never infer freshness
// from a template revision alone. Legacy orders still need the locked writer.
#[derive(sqlx::FromRow)]
pub(super) struct Current {
    id: String,
    calculation_json: Value,
    header: Vec<String>,
    kg: f64,
    width_mm: Option<f64>,
    roll_count: Option<i64>,
    products: Value,
}

pub(super) async fn read(
    pool: &PgPool,
    ids: &[String],
) -> Result<BTreeMap<String, Current>, sqlx::Error> {
    // Require lossless numeric -> float8 -> numeric round trips before
    // comparing with the exact float8 parameters used by the upsert.
    let rows = sqlx::query_as::<_, Current>(
        "WITH sync_targets AS (
             SELECT o.id, o.calculation_json,
                    ARRAY[o.code, o.order_number, o.customer_ref, o.customer_name,
                          o.product_code, o.product_name, o.product_form] AS header,
                    o.kg::float8 AS kg, o.width_mm::float8 AS width_mm, o.roll_count::bigint AS roll_count
               FROM mini_orders o JOIN mini_production_maps m ON m.id=o.id AND m.order_id=o.id
              WHERE o.id = ANY($1) AND o.calculation_json IS NOT NULL
                AND o.kg = (o.kg::float8)::numeric
                AND o.width_mm IS NOT DISTINCT FROM (o.width_mm::float8)::numeric
         ), products AS (
             SELECT p.order_id, jsonb_object_agg(p.id, jsonb_build_array(
                 p.item_code, p.product_name, p.material_display, p.color,
                 p.first_layer_material, p.first_layer_micron,
                 p.second_layer_material, p.second_layer_micron,
                 p.third_layer_material, p.third_layer_micron, p.layers_json, p.note
             )) AS products
               FROM mini_order_products p WHERE p.order_id = ANY($1) GROUP BY p.order_id
         )
         SELECT t.*, p.products FROM sync_targets t JOIN products p ON p.order_id=t.id",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| (r.id.clone(), r)).collect())
}

impl Current {
    pub(super) fn matches(self, map: &ProductionMapDefinition) -> bool {
        let Ok(template) = serde_json::from_value::<CalculateOrderTemplate>(self.calculation_json)
        else {
            return false;
        };
        let Ok(expected) = super::order_projection(&self.id, map, &template) else {
            return false;
        };
        let Value::Object(mut products) = self.products else {
            return false;
        };
        if self.header != expected.header
            || self.kg != expected.kg
            || self.width_mm != expected.width_mm
            || self.roll_count != expected.roll_count
            || products.len() != expected.products.len()
        {
            return false;
        }
        let [a, b, c] = expected.layers;
        expected.products.iter().all(|(id, item, name)| {
            products.remove(id)
                == Some(json!([
                    item.trim(),
                    name.trim(),
                    template.material_display.trim(),
                    template.color.trim(),
                    a.material,
                    a.micron,
                    b.material,
                    b.micron,
                    c.material,
                    c.micron,
                    expected.layers_json,
                    template.note.trim()
                ]))
        })
    }
}
