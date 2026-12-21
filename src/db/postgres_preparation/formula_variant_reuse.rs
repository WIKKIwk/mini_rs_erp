use super::formula_variant_orders::OrderRecipeScope;
use super::*;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

impl PostgresPreparationStore {
    pub async fn available_formula_variants(
        &self,
        owner: &str,
        product: &str,
        material: &str,
        order_id: &str,
    ) -> Result<Value, PreparationError> {
        if order_id.trim().is_empty() {
            return Err(PreparationError::Invalid("Buyurtma tanlanmagan"));
        }
        let linked = self.formula_variants_in_order(owner, product, material, false, order_id).await?;
        let linked: BTreeSet<String> = linked["variants"].as_array().into_iter().flatten()
            .filter_map(|entry| entry["id"].as_str().map(str::to_owned)).collect();
        let copies: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT id, request_id, catalog_source_id FROM mini_preparation_formula_variants
             WHERE owner_ref=$1 AND product_code=$2 AND material_id=$3 AND archived_at IS NULL",
        ).bind(owner).bind(product.trim()).bind(material.trim()).fetch_all(&self.pool).await?;
        let linked_sources: BTreeSet<_> = copies.iter()
            .filter(|(id, _, _)| linked.contains(id))
            .filter_map(|(_, _, source)| source.as_deref())
            .collect();
        let linked_copy_requests: BTreeSet<_> = copies.iter()
            .filter(|(id, _, _)| linked.contains(id))
            .filter_map(|(_, request, _)| request.as_deref())
            .collect();
        let mut catalog = self.formula_catalog(owner).await?;
        if let Some(entries) = catalog["formulas"].as_array_mut() {
            entries.retain(|entry| {
                let id = entry["id"].as_str().unwrap_or_default();
                if linked.contains(id) || linked_sources.contains(id) {
                    return false;
                }
                let key = reuse_request_id(product.trim(), material.trim(), id);
                !linked_copy_requests.contains(key.as_str())
            });
        }
        Ok(catalog)
    }

    pub async fn reuse_formula_variant(
        &self,
        owner: &str,
        input: FormulaVariantReuse,
    ) -> Result<Value, PreparationError> {
        self.reuse_formula_variant_in_order(owner, input, "").await
    }

    pub async fn reuse_formula_variant_in_order(
        &self,
        owner: &str,
        input: FormulaVariantReuse,
        order_id: &str,
    ) -> Result<Value, PreparationError> {
        input.validate()?;
        let product = input.product_code.trim();
        let material = input.material_id.trim();
        let source = input.source_variant_id.trim();
        let scope = OrderRecipeScope::new(owner, order_id, product, material);
        let mut tx = self.formula_write_transaction(owner).await?;
        let target_material = responsibility_material_name(&mut tx, owner, material).await?;
        if !scope.order.is_empty() {
            formula_variant_orders::order_scope(&mut tx, owner, scope.order, product, material).await?;
        }
        let (source_product, source_material, source_name): (String, String, String) =
            sqlx::query_as(
                "SELECT product_code, material_id, name FROM mini_preparation_formula_variants
                 WHERE id=$1 AND owner_ref=$2 AND catalog_source_id IS NULL AND archived_at IS NULL",
            )
            .bind(source)
            .bind(owner)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(PreparationError::Forbidden)?;
        if source_product == product && source_material == material {
            let result = variant_summary_in_order(&mut tx, &scope, source).await?;
            tx.commit().await?;
            return Ok(result);
        }

        // An order may already hold the shared recipe or a historical copy.
        if !scope.order.is_empty() && formula_revisions::selected_recipe(&mut tx, &scope, source).await?.is_some() {
            let result = variant_summary_in_order(&mut tx, &scope, source).await?;
            tx.commit().await?;
            return Ok(result);
        }

        // A retired copy can descend through another retired copy. Look up
        // its canonical identity instead of reconstructing its creation key.
        if !scope.order.is_empty() {
            let archived: Option<String> = sqlx::query_scalar(
                "SELECT v.id FROM mini_preparation_order_formula_selections s
                 JOIN mini_preparation_formula_variants v ON v.id=s.variant_id
                 WHERE s.owner_ref=$1 AND s.order_id=$2 AND s.product_code=$3
                   AND s.material_id=$4 AND v.catalog_source_id=$5
                 ORDER BY EXISTS(
                     SELECT 1 FROM mini_preparation_order_formula_exclusions x
                     WHERE x.owner_ref=s.owner_ref AND x.order_id=s.order_id
                       AND x.product_code=s.product_code AND x.material_id=s.material_id
                       AND x.variant_id=s.variant_id
                 ), v.created_at, v.id LIMIT 1",
            )
            .bind(owner)
            .bind(scope.order)
            .bind(product)
            .bind(material)
            .bind(source)
            .fetch_optional(&mut *tx)
            .await?;
            if let Some(id) = archived {
                let result = variant_summary_in_order(&mut tx, &scope, &id).await?;
                tx.commit().await?;
                return Ok(result);
            }
        }

        // Preserve the product-scoped copy for the legacy catalog-only API.
        // An existing copy also preserves earlier order choices and codes.
        let request_id = reuse_request_id(product, material, source);
        let previous: Option<String> = sqlx::query_scalar(
            "SELECT id FROM mini_preparation_formula_variants
             WHERE owner_ref=$1 AND request_id=$2 AND archived_at IS NULL AND product_code=$3 AND material_id=$4
               AND ($5='' OR catalog_source_id IS NULL OR EXISTS (
                   SELECT 1 FROM mini_preparation_order_formula_selections s
                   WHERE s.owner_ref=$1 AND s.order_id=$5
                     AND s.product_code=$3 AND s.material_id=$4
                     AND s.variant_id=mini_preparation_formula_variants.id
               ))",
        )
        .bind(owner)
        .bind(&request_id)
        .bind(product)
        .bind(material)
        .bind(scope.order)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(id) = previous {
            let result = variant_summary_in_order(&mut tx, &scope, &id).await?;
            tx.commit().await?;
            return Ok(result);
        }

        let source_formulas: Vec<(String, Value, Option<String>)> = sqlx::query_as(
            "SELECT name, lines, share_percent::text FROM mini_preparation_formulas
             WHERE owner_ref=$1 AND variant_id=$2 ORDER BY name",
        )
        .bind(owner)
        .bind(source)
        .fetch_all(&mut *tx)
        .await?;
        let mut formulas = Vec::new();
        let mut ingredients = BTreeSet::new();
        for (name, lines, share) in source_formulas {
            let lines = formula_revisions::parse_stored_formula_lines(&lines)?;
            let lines = FormulaUpsert {
                product_code: product.into(),
                material_id: material.into(),
                name: name.clone(),
                lines,
            }
            .normalized_lines()?;
            ingredients.extend(lines.iter().map(|line| line.item_code.clone()));
            formulas.push((name, lines, share));
        }
        let mut names = BTreeMap::new();
        for code in ingredients {
            names.insert(code.clone(), material_name(&mut tx, owner, &code).await?);
        }

        if !scope.order.is_empty() {
            let result = variant_summary_in_order(&mut tx, &scope, source).await?;
            tx.commit().await?;
            return Ok(result);
        }

        let mut name = source_name.clone();
        let mut suffix_number = 2;
        while sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM mini_preparation_formula_variants
             WHERE owner_ref=$1 AND product_code=$2 AND material_id=$3 AND archived_at IS NULL AND lower(name)=lower($4))",
        )
        .bind(owner)
        .bind(product)
        .bind(material)
        .bind(&name)
        .fetch_one(&mut *tx)
        .await?
        {
            let suffix = format!(" ({suffix_number})");
            name = format!(
                "{}{}",
                source_name
                    .chars()
                    .take(160 - suffix.len())
                    .collect::<String>(),
                suffix
            );
            suffix_number += 1;
        }
        let additives = FormulaAdditivesUpdate {
            additives: formula_revisions::parse_stored_formula_lines(
                &formula_revisions::catalog_additives(&mut tx, source).await?,
            )?,
        }
        .normalized()?;
        let additives = formula_revisions::resolve_formula_lines(&mut tx, owner, additives).await?;
        let id: String = sqlx::query_scalar(
            "INSERT INTO mini_preparation_formula_variants(owner_ref,product_code,material_id,name,request_id,is_default,additives)
             VALUES ($1,$2,$3,$4,$5,NOT EXISTS(SELECT 1 FROM mini_preparation_formula_variants
                 WHERE owner_ref=$1 AND product_code=$2 AND material_id=$3 AND is_default),$6) RETURNING id",
        ).bind(owner).bind(product).bind(material).bind(name).bind(request_id).bind(additives)
            .fetch_one(&mut *tx).await?;
        for (name, lines, share) in formulas {
            let lines = formula_revisions::formula_line_payload(lines, |code| names[code].clone());
            sqlx::query(
                "INSERT INTO mini_preparation_formulas(owner_ref,product_code,material_id,material_name,variant_id,name,lines,share_percent)
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8::text::numeric)",
            ).bind(owner).bind(product).bind(material).bind(&target_material).bind(&id)
                .bind(name).bind(lines).bind(share).execute(&mut *tx).await?;
        }
        order_formula_contents::record_catalog_revision(&mut tx, &id).await?;
        let result = variant_summary(&mut tx, owner, &id).await?;
        tx.commit().await?;
        Ok(result)
    }
}

fn reuse_request_id(product: &str, material: &str, source: &str) -> String {
    format!("reuse:{:x}", Sha256::digest(json!([product, material, source]).to_string()))
}

async fn variant_summary_in_order(
    tx: &mut Transaction<'_, Postgres>,
    scope: &OrderRecipeScope<'_>,
    id: &str,
) -> Result<Value, PreparationError> {
    let mut summary = variant_summary(tx, scope.owner, id).await?;
    if !scope.order.is_empty() {
        formula_variant_orders::restore(tx, scope, id).await?;
        let selected = formula_revisions::pin_order_recipe(tx, scope, id).await?;
        let fields = selected.summary(id, summary["formula_code"].as_str().unwrap_or_default());
        for (key, value) in fields.as_object().expect("variant summary object") {
            summary[key] = value.clone();
        }
        summary["product_code"] = json!(scope.product);
        summary["material_id"] = json!(scope.material);
    }
    Ok(summary)
}

async fn variant_summary(
    tx: &mut Transaction<'_, Postgres>,
    owner: &str,
    id: &str,
) -> Result<Value, PreparationError> {
    Ok(sqlx::query_scalar(
        "SELECT jsonb_build_object('id',v.id,'name',v.name,'formula_code',v.formula_code,
             'product_code',v.product_code,'material_id',v.material_id,'formula_count',count(f.name),
             'shares_complete',count(f.name)>0 AND count(f.name)=count(f.share_percent)
                 AND COALESCE(sum(f.share_percent),0)=100)
         FROM mini_preparation_formula_variants v LEFT JOIN mini_preparation_formulas f ON f.variant_id=v.id
         WHERE v.id=$1 AND v.owner_ref=$2 GROUP BY v.id",
    ).bind(id).bind(owner).fetch_one(&mut **tx).await?)
}
