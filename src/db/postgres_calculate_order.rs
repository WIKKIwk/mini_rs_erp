use std::collections::BTreeSet;

use async_trait::async_trait;
use sqlx::PgPool;

use crate::core::calculate_orders::{
    CalculateOrderError, CalculateOrderImage, CalculateOrderStorePort, CalculateOrderTemplate,
    OrderImageLookup, ReusableCalculation,
    hydrate_template_dimensions, hydrate_template_layers, validate_template,
};
use crate::core::formula::{DEFAULT_EDGE_ALLOWANCE_MM, derive_width_mm};

#[derive(Clone)]
pub struct PostgresCalculateOrderStore {
    pool: PgPool,
}

const REUSABLE_ORDER_SNAPSHOT: &str =
    include_str!("postgres_calculate_order_parts/reusable_order_snapshot.sql");

pub(crate) async fn lock_reusable_order_source(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    owner: &str,
    template: &CalculateOrderTemplate,
    order_id: Option<&str>,
) -> Result<(), crate::core::production_map::ProductionMapError> {
    use crate::core::production_map::ProductionMapError;
    let Some(order_id) = order_id else { return Ok(()) };
    // Recheck identity while holding the product and source order through the
    // save. A concurrent rename, reassignment or deletion cannot retarget it.
    let sql = format!("{REUSABLE_ORDER_SNAPSHOT} FOR SHARE OF o FOR KEY SHARE OF i");
    let source = sqlx::query_scalar::<_, serde_json::Value>(&sql)
        .bind(owner).bind(template.item_code.trim()).bind(template.customer_ref.trim())
        .bind(order_id)
        .fetch_optional(&mut **tx).await.map_err(|_| ProductionMapError::StoreFailed)?;
    if source.is_none() {
        return Err(ProductionMapError::TemplateIdentityConflict);
    }
    Ok(())
}

impl PostgresCalculateOrderStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CalculateOrderStorePort for PostgresCalculateOrderStore {
    async fn validate_read_identity(&self, owner: &str, template: &CalculateOrderTemplate) -> Result<(), CalculateOrderError> {
        let mut tx=self.pool.begin().await.map_err(|_| CalculateOrderError::StoreFailed)?;
        resolve_template_identity_tx(&mut tx,owner,template,true).await?;
        Ok(())
    }
    async fn validate_identity(
        &self,
        owner: &str,
        template: &CalculateOrderTemplate,
    ) -> Result<(), CalculateOrderError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|_| CalculateOrderError::StoreFailed)?;
        resolve_template_identity_tx(&mut tx, owner, template, false).await?;
        Ok(())
    }
    async fn image_id_for_order(
        &self, lookup: &OrderImageLookup,
    ) -> Result<Option<String>, CalculateOrderError> {
        // Fetch only image-reference metadata, never the full template archive.
        // order_number is a JSON field, not a relational table column.
        let rows = sqlx::query_scalar::<_, serde_json::Value>(
            "SELECT jsonb_build_object(
                'source_map_id', coalesce(payload_json->>'source_map_id', ''),
                'order_number', coalesce(payload_json->>'order_number', ''),
                'code', code, 'item_code', item_code, 'product', product_name,
                'width_mm', coalesce(payload_json->'width_mm', '0'::jsonb),
                'image_id', coalesce(payload_json->>'image_id', ''))
             FROM mini_quick_order_templates
             WHERE btrim(payload_json->>'source_map_id') = ANY($1)
                OR btrim(payload_json->>'order_number') = ANY($2)
                OR btrim(code) = ANY($2)
                OR lower(btrim(item_code)) = ANY($3)
                OR lower(btrim(product_name)) = ANY($3)",
        ).bind(&lookup.source_ids).bind(&lookup.order_keys).bind(&lookup.product_keys)
            .fetch_all(&self.pool).await.map_err(|_| CalculateOrderError::StoreFailed)?;
        let candidates = rows.into_iter().map(serde_json::from_value)
            .collect::<Result<Vec<CalculateOrderTemplate>, _>>()
            .map_err(|_| CalculateOrderError::StoreFailed)?;
        Ok(lookup.resolve(&candidates))
    }
    async fn list(
        &self,
        owner_key: &str,
    ) -> Result<Vec<CalculateOrderTemplate>, CalculateOrderError> {
        // Older catalog renames updated the column but left the serialized
        // product stale. Read the column for single-product templates.
        let rows = sqlx::query_scalar::<_, serde_json::Value>(
            "SELECT CASE
                 WHEN COALESCE(payload_json->'products', '[]'::jsonb) = '[]'::jsonb
                      AND payload_json->>'product' IS DISTINCT FROM product_name
                 THEN payload_json || jsonb_build_object(
                     'product', product_name,
                     'name', CASE WHEN payload_json->>'name' = payload_json->>'product'
                                  THEN product_name ELSE COALESCE(payload_json->>'name', name) END)
                 ELSE payload_json END
             FROM mini_quick_order_templates
             WHERE owner_key = $1
                OR ($1 LIKE 'admin:%' AND owner_key LIKE 'telegram:%')
                OR ($1 LIKE 'admin:%' AND owner_key LIKE 'brigader:%')
                OR ($1 LIKE 'brigader:%' AND (owner_key LIKE 'admin:%' OR owner_key LIKE 'telegram:%' OR owner_key LIKE 'brigader:%'))
                OR ($1 LIKE 'sales_manager:%' AND owner_key LIKE 'admin:%')
             ORDER BY saved_at DESC",
        )
        .bind(owner_key.trim())
        .fetch_all(&self.pool)
        .await
        .map_err(|_| CalculateOrderError::StoreFailed)?;

        json_rows_to_templates(rows)
    }

    async fn reusable_calculation(
        &self, owner: &str, item_code: &str, customer_ref: &str, exclude_id: &str,
    ) -> Result<Option<ReusableCalculation>, CalculateOrderError> {
        let row = sqlx::query_scalar::<_, serde_json::Value>(
            "SELECT t.payload_json || jsonb_build_object(
                 'item_code', i.code, 'product', i.name,
                 'name', CASE WHEN t.name = coalesce(t.payload_json->>'product',t.product_name)
                              THEN i.name ELSE t.name END)
             FROM mini_quick_order_templates t JOIN mini_items i ON i.code=t.reuse_item_code
             WHERE i.code=$2 AND ($3='' OR t.customer_ref=$3) AND t.id<>$4
               AND (t.owner_key=$1
                 OR ($1 LIKE 'admin:%' AND (t.owner_key LIKE 'telegram:%' OR t.owner_key LIKE 'brigader:%'))
                 OR ($1 LIKE 'brigader:%' AND (t.owner_key LIKE 'admin:%' OR t.owner_key LIKE 'telegram:%' OR t.owner_key LIKE 'brigader:%'))
                 OR ($1 LIKE 'sales_manager:%' AND t.owner_key LIKE 'admin:%'))
               AND (coalesce(btrim(t.payload_json->>'source_map_id'),'')=''
                    OR EXISTS (SELECT FROM mini_production_maps m WHERE m.id=t.payload_json->>'source_map_id'))
             ORDER BY t.saved_at DESC, t.id DESC LIMIT 1",
        ).bind(owner).bind(item_code).bind(customer_ref).bind(exclude_id)
            .fetch_optional(&self.pool).await.map_err(|_| CalculateOrderError::StoreFailed)?;
        if let Some(value) = row {
            return Ok(Some(ReusableCalculation {
                template: serde_json::from_value(value).map_err(|_| CalculateOrderError::StoreFailed)?,
                from_order: false,
            }));
        }
        let row = sqlx::query_scalar::<_, serde_json::Value>(REUSABLE_ORDER_SNAPSHOT)
            .bind(owner).bind(item_code).bind(customer_ref).bind(None::<&str>)
            .fetch_optional(&self.pool).await.map_err(|_| CalculateOrderError::StoreFailed)?;
        let template: Option<CalculateOrderTemplate> = row.map(serde_json::from_value)
            .transpose().map_err(|_| CalculateOrderError::StoreFailed)?;
        Ok(template.map(|mut template| {
            if !template.image_id.is_empty() {
                template.image_url = format!("/v1/mobile/admin/production-maps/order-image/view?order_id={}",
                    urlencoding::encode(&template.source_map_id));
            }
            ReusableCalculation { template, from_order: true }
        }))
    }

    async fn list_all(&self) -> Result<Vec<CalculateOrderTemplate>, CalculateOrderError> {
        let rows = sqlx::query_scalar::<_, serde_json::Value>(
            "SELECT payload_json
             FROM mini_quick_order_templates
             ORDER BY saved_at DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|_| CalculateOrderError::StoreFailed)?;

        json_rows_to_templates(rows)
    }

    async fn upsert(
        &self,
        owner_key: &str,
        template: CalculateOrderTemplate,
    ) -> Result<CalculateOrderTemplate, CalculateOrderError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|_| CalculateOrderError::StoreFailed)?;
        let saved = upsert_template_tx(&mut tx, owner_key, template).await?;
        tx.commit()
            .await
            .map_err(|_| CalculateOrderError::StoreFailed)?;
        Ok(saved)
    }

    async fn delete(&self, owner_key: &str, id: &str) -> Result<(), CalculateOrderError> {
        sqlx::query(
            "DELETE FROM mini_quick_order_templates
             WHERE id = $2
               AND (owner_key = $1
                    OR ($1 LIKE 'admin:%' AND owner_key LIKE 'telegram:%')
                OR ($1 LIKE 'admin:%' AND owner_key LIKE 'brigader:%')
                OR ($1 LIKE 'brigader:%' AND (owner_key LIKE 'admin:%' OR owner_key LIKE 'telegram:%' OR owner_key LIKE 'brigader:%')))",
        )
        .bind(owner_key.trim())
        .bind(id.trim())
        .execute(&self.pool)
        .await
        .map_err(|_| CalculateOrderError::StoreFailed)?;

        Ok(())
    }

    async fn save_image(
        &self,
        owner_key: &str,
        image: CalculateOrderImage,
    ) -> Result<CalculateOrderImage, CalculateOrderError> {
        let saved = stamp_image(image)?;
        sqlx::query(
            "INSERT INTO mini_quick_order_images
                (owner_key, image_id, image_name, image_mime, image_size_bytes, body, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, now())
             ON CONFLICT (owner_key, image_id) DO UPDATE SET
                image_name = excluded.image_name,
                image_mime = excluded.image_mime,
                image_size_bytes = excluded.image_size_bytes,
                body = excluded.body",
        )
        .bind(owner_key.trim())
        .bind(&saved.image_id)
        .bind(&saved.image_name)
        .bind(&saved.image_mime)
        .bind(saved.image_size_bytes as i64)
        .bind(&saved.body)
        .execute(&self.pool)
        .await
        .map_err(|_| CalculateOrderError::StoreFailed)?;

        Ok(saved)
    }

    async fn get_image(
        &self,
        owner_key: &str,
        image_id: &str,
    ) -> Result<Option<CalculateOrderImage>, CalculateOrderError> {
        let row = sqlx::query_as::<_, (String, String, String, i64, Vec<u8>)>(
            "SELECT image_id, image_name, image_mime, image_size_bytes, body
             FROM mini_quick_order_images AS image
             WHERE image_id = $2
               AND (owner_key = $1
                    OR ($1 LIKE 'admin:%' AND owner_key LIKE 'telegram:%')
                OR ($1 LIKE 'admin:%' AND owner_key LIKE 'brigader:%')
                OR ($1 LIKE 'brigader:%' AND (owner_key LIKE 'admin:%' OR owner_key LIKE 'telegram:%' OR owner_key LIKE 'brigader:%'))
                    OR ($1 LIKE 'sales_manager:%' AND (owner_key LIKE 'admin:%' OR owner_key LIKE 'brigader:%')
                        AND EXISTS (SELECT 1 FROM mini_quick_order_templates AS t
                                    WHERE t.owner_key LIKE 'admin:%'
                                      AND t.payload_json->>'image_id' = image.image_id)))
             ORDER BY created_at DESC
             LIMIT 1",
        )
        .bind(owner_key.trim())
        .bind(image_id.trim())
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| CalculateOrderError::StoreFailed)?;

        Ok(row.map(
            |(image_id, image_name, image_mime, image_size_bytes, body)| CalculateOrderImage {
                image_id,
                image_name,
                image_mime,
                image_size_bytes: image_size_bytes.max(0) as u64,
                body,
            },
        ))
    }

    async fn get_image_global(
        &self,
        image_id: &str,
    ) -> Result<Option<CalculateOrderImage>, CalculateOrderError> {
        let row = sqlx::query_as::<_, (String, String, String, i64, Vec<u8>)>(
            "SELECT image_id, image_name, image_mime, image_size_bytes, body
             FROM mini_quick_order_images
             WHERE image_id = $1
             ORDER BY created_at DESC
             LIMIT 1",
        )
        .bind(image_id.trim())
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| CalculateOrderError::StoreFailed)?;

        Ok(row.map(
            |(image_id, image_name, image_mime, image_size_bytes, body)| CalculateOrderImage {
                image_id,
                image_name,
                image_mime,
                image_size_bytes: image_size_bytes.max(0) as u64,
                body,
            },
        ))
    }
}

pub(crate) async fn upsert_template_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    owner_key: &str,
    mut template: CalculateOrderTemplate,
) -> Result<CalculateOrderTemplate, CalculateOrderError> {
    validate_template(&template)?;
    // Serialize both identity lookups, including absent rows, for owner retries.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("quick-template:{}", owner_key.trim()))
        .execute(&mut **tx)
        .await
        .map_err(|_| CalculateOrderError::StoreFailed)?;
    if template.code.trim().is_empty() {
        template.code = format!(
            "Z-{}",
            if template.id.trim().is_empty() {
                new_id()
            } else {
                template.id.trim().to_string()
            }
        );
    }
    let existing = resolve_template_identity_tx(tx, owner_key, &template, false).await?;
    if let Some(identity) = &existing {
        template.variant_id = identity.variant_id.clone();
    }
    let write_owner = existing
            .as_ref()
            .map(|row| row.owner.as_str())
            .unwrap_or(owner_key.trim())
            .to_string();
    let saved = stamp_template(template, existing.map(|row| row.id));
    let payload = serde_json::to_value(&saved).map_err(|_| CalculateOrderError::StoreFailed)?;
    let written = sqlx::query(
        "INSERT INTO mini_quick_order_templates
            (id, owner_key, code, name, item_code, product_name, customer_ref,
             customer_name, payload_json, quick_key, saved_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now())
         ON CONFLICT (id) DO UPDATE SET
            code = excluded.code, name = excluded.name,
            item_code = excluded.item_code, product_name = excluded.product_name,
            customer_ref = excluded.customer_ref, customer_name = excluded.customer_name,
            payload_json = excluded.payload_json, quick_key = excluded.quick_key,
            saved_at = excluded.saved_at
         WHERE mini_quick_order_templates.owner_key = excluded.owner_key
           AND (btrim(mini_quick_order_templates.item_code) = '' OR mini_quick_order_templates.item_code = excluded.item_code)",
    )
    .bind(&saved.id)
    .bind(&write_owner)
    .bind(&saved.code)
    .bind(&saved.name)
    .bind(&saved.item_code)
    .bind(&saved.product)
    .bind(&saved.customer_ref)
    .bind(&saved.customer)
    .bind(payload)
    .bind(quick_template_key(&saved))
    .execute(&mut **tx)
    .await
    .map_err(|_| CalculateOrderError::StoreFailed)?;
    if written.rows_affected() != 1 {
        return Err(CalculateOrderError::IdentityConflict);
    }
    Ok(saved)
}

fn json_rows_to_templates(
    rows: Vec<serde_json::Value>,
) -> Result<Vec<CalculateOrderTemplate>, CalculateOrderError> {
    let templates = rows
        .into_iter()
        .map(|payload| {
            serde_json::from_value::<CalculateOrderTemplate>(payload)
                .map(hydrate_template_dimensions)
                .map_err(|_| CalculateOrderError::StoreFailed)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(dedupe_templates(templates))
}

pub(crate) fn stamp_template(
    template: CalculateOrderTemplate,
    existing_id: Option<String>,
) -> CalculateOrderTemplate {
    let mut template = hydrate_template_layers(template);
    template.id = existing_id
        .filter(|id| !id.trim().is_empty())
        .or_else(|| (!template.id.trim().is_empty()).then(|| template.id.trim().to_string()))
        .unwrap_or_else(new_id);
    template.code = template.code.trim().to_string();
    template.name = template.name.trim().to_string();
    template.order_number = template.order_number.trim().to_string();
    template.customer_ref = template.customer_ref.trim().to_string();
    template.customer = template.customer.trim().to_string();
    template.item_code = template.item_code.trim().to_string();
    template.product = template.product.trim().to_string();
    template.status = template.status.trim().to_string();
    template.material_display = template.material_display.trim().to_string();
    template.color = template.color.trim().to_string();
    template.image_id = template.image_id.trim().to_string();
    template.image_name = template.image_name.trim().to_string();
    template.image_mime = template.image_mime.trim().to_string();
    template.image_url = template.image_url.trim().to_string();
    template.edge_allowance_mm = if template.edge_allowance_mm.is_finite() {
        template.edge_allowance_mm
    } else {
        DEFAULT_EDGE_ALLOWANCE_MM
    };
    template.width_mm = if template.products.is_empty() { derive_width_mm(
        Some(template.frame_product_size_mm),
        Some(template.frame_count),
        Some(template.edge_allowance_mm),
    )
    .unwrap_or_default() } else { crate::core::order_layout::useful_width(&template.products) + template.edge_allowance_mm };
    template.first_layer_material = template.first_layer_material.trim().to_string();
    template.first_layer_micron = template.first_layer_micron.trim().to_string();
    template.second_layer_material = template.second_layer_material.trim().to_string();
    template.second_layer_micron = template.second_layer_micron.trim().to_string();
    template.third_layer_material = template.third_layer_material.trim().to_string();
    template.third_layer_micron = template.third_layer_micron.trim().to_string();
    template.note = template.note.trim().to_string();
    template.source_map_id = template.source_map_id.trim().to_string();
    template.variant_id = template.variant_id.trim().to_string();
    template.saved_at = unix_micros().to_string();
    template
}

fn stamp_image(mut image: CalculateOrderImage) -> Result<CalculateOrderImage, CalculateOrderError> {
    image.image_id = image.image_id.trim().to_string();
    image.image_name = image.image_name.trim().to_string();
    image.image_mime = image.image_mime.trim().to_string();
    image.image_size_bytes = image.body.len() as u64;
    if image.image_id.is_empty() {
        return Err(CalculateOrderError::InvalidInput("id kerak".to_string()));
    }
    if image.image_name.is_empty() {
        image.image_name = "rang.jpg".to_string();
    }
    if image.image_mime.is_empty() {
        image.image_mime = "image/jpeg".to_string();
    }
    Ok(image)
}

fn dedupe_templates(templates: Vec<CalculateOrderTemplate>) -> Vec<CalculateOrderTemplate> {
    let mut seen = BTreeSet::new();
    let mut result = Vec::with_capacity(templates.len());
    for template in templates {
        let key = quick_template_key(&template);
        if key == "id:" || seen.insert(key) {
            result.push(template);
        }
    }
    result
}

pub(crate) fn quick_template_key(template: &CalculateOrderTemplate) -> String {
    if !template.variant_id.is_empty() {
        return format!("variant:{}", template.variant_id);
    }
    let product_key = [
        template.item_code.as_str(),
        template.product.as_str(),
        template.name.as_str(),
    ]
    .into_iter()
    .map(normalize_key)
    .find(|value| !value.is_empty())
    .unwrap_or_default();
    if product_key.is_empty() {
        return legacy_template_key(template);
    }
    let mut parts = vec![
        "quick".to_string(),
        normalize_key(&template.customer_ref),
        normalize_key(&template.customer),
        product_key,
        normalize_key(&template.status),
        normalize_key(&template.material_display),
        normalize_key(&template.color),
        number_key(template.frame_product_size_mm),
        number_key(template.frame_count),
        number_key(template.edge_allowance_mm),
        number_key(template.waste_percent),
        option_integer_key(template.roll_count),
    ];
    for layer in template.effective_layers() {
        parts.push(normalize_key(&layer.material));
        parts.push(normalize_key(&layer.micron));
    }
    for product in &template.products {
        parts.push(normalize_key(&product.item_code));
        parts.push(number_key(product.frame_product_size_mm));
        parts.push(product.frame_count.to_string());
    }
    parts.push(normalize_key(&template.note));
    if let Some(options) = &template.production_options {
        parts.push(serde_json::to_string(options).expect("finite order production options"));
    }
    parts.join("|")
}

fn legacy_template_key(template: &CalculateOrderTemplate) -> String {
    let code = normalize_key(&template.code);
    if code.is_empty() {
        format!("id:{}", template.id.trim())
    } else {
        format!("code:{code}")
    }
}

fn normalize_key(value: &str) -> String {
    value.trim().to_lowercase()
}

fn number_key(value: f64) -> String {
    if value.is_finite() {
        format!("{value:.3}")
    } else {
        String::new()
    }
}

fn option_integer_key(value: Option<i64>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

fn new_id() -> String {
    unix_micros().to_string()
}

fn unix_micros() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_micros())
        .unwrap_or_default()
}

include!("postgres_calculate_order_parts/resolve_template_identity_tx.rs");
