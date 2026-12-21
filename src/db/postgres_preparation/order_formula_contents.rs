use super::formula_revisions::{
    OrderRecipe, catalog_additives, catalog_recipe, recipe_revision, resolve_formula_lines,
    selected_recipe, update_order_revision,
};
use super::formula_variant_orders::OrderRecipeScope;
use super::*;

pub(super) async fn scoped_selection(
    tx: &mut Transaction<'_, Postgres>,
    scope: &OrderRecipeScope<'_>,
    variant: &str,
) -> Result<Option<OrderRecipe>, PreparationError> {
    if scope.order.is_empty() {
        return Ok(None);
    }
    formula_variant_orders::order_recipe_scope(tx, scope, variant).await?;
    selected_recipe(tx, scope, variant).await
}

pub(super) async fn record_catalog_revision(
    tx: &mut Transaction<'_, Postgres>,
    variant: &str,
) -> Result<(), PreparationError> {
    let formulas = catalog_recipe(tx, variant).await?;
    let additives = catalog_additives(tx, variant).await?;
    recipe_revision(tx, variant, &formulas, &additives).await?;
    Ok(())
}

pub(super) async fn upsert_order_component(
    tx: &mut Transaction<'_, Postgres>,
    scope: &OrderRecipeScope<'_>,
    variant: &str,
    mut recipe: OrderRecipe,
    name: &str,
    lines: Value,
) -> Result<Value, PreparationError> {
    let formulas = recipe
        .formulas
        .as_array_mut()
        .expect("recipe formulas array");
    let formula = if let Some(existing) = formulas.iter_mut().find(|f| f["name"] == name) {
        existing["lines"] = lines;
        existing.clone()
    } else {
        let formula_code: String =
            sqlx::query_scalar("SELECT public.mini_preparation_next_formula_code()")
                .fetch_one(&mut **tx)
                .await?;
        let formula = json!({
            "formula_code":formula_code,"name":name,"lines":lines,"variant_id":variant,
            "share_percent":if formulas.is_empty() { Some("100.000000") } else { None }
        });
        formulas.push(formula.clone());
        formulas.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        formula
    };
    update_order_revision(tx, scope, variant, &recipe).await?;
    Ok(formula)
}

impl PostgresPreparationStore {
    pub async fn update_recipe_additives(
        &self,
        owner: &str,
        target: FormulaVariantTarget,
        input: FormulaAdditivesUpdate,
    ) -> Result<Value, PreparationError> {
        let scope = OrderRecipeScope::new(owner, &target.order_id, &target.product_code, &target.material_id);
        let variant = target.variant_id.trim();
        formula_variant_orders::validate_target(scope.product, scope.material, variant)?;
        let lines = input.normalized()?;
        let mut tx = self.formula_write_transaction(owner).await?;
        let selection = scoped_selection(&mut tx, &scope, variant).await?;
        if let Some(mut recipe) = selection.filter(|recipe| recipe.is_pinned) {
            recipe.additives = resolve_formula_lines(&mut tx, owner, lines).await?;
            update_order_revision(&mut tx, &scope, variant, &recipe).await?;
            tx.commit().await?;
            return Ok(json!({"additives":recipe.additives}));
        }

        let variant = formula_variants::variant_scope(
            &mut tx, owner, scope.product, scope.material, variant, false,
        ).await?;
        let additives = resolve_formula_lines(&mut tx, owner, lines).await?;
        sqlx::query("UPDATE mini_preparation_formula_variants SET additives=$2 WHERE id=$1")
            .bind(&variant)
            .bind(&additives)
            .execute(&mut *tx)
            .await?;
        record_catalog_revision(&mut tx, &variant).await?;
        tx.commit().await?;
        Ok(json!({"additives":additives}))
    }

    pub(super) async fn list_catalog_formula_contents(
        &self,
        owner: &str,
        product: &str,
        material: &str,
        variant: &str,
        saved_only: bool,
    ) -> Result<Value, PreparationError> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE((
                SELECT jsonb_build_object('additives',v.additives,'formulas',(
                    SELECT COALESCE(jsonb_agg(jsonb_build_object(
                        'formula_code',f.formula_code,'name',f.name,'lines',f.lines,
                        'share_percent',f.share_percent::text,'variant_id',f.variant_id
                    ) ORDER BY lower(f.name),f.name),'[]'::jsonb)
                    FROM mini_preparation_formulas f WHERE f.variant_id=v.id
                ))
                FROM mini_preparation_formula_variants v
                WHERE v.owner_ref=$1 AND v.archived_at IS NULL AND v.product_code=$2
                  AND ((v.material_id=$3) OR (NOT $5 AND $4<>'' AND lower(v.material_id)=lower($3)))
                  AND ((v.id=$4 AND $4<>'') OR ($4='' AND v.is_default))
             ), jsonb_build_object('formulas','[]'::jsonb,'additives','[]'::jsonb))",
        )
        .bind(owner)
        .bind(product)
        .bind(material)
        .bind(variant.trim())
        .bind(saved_only)
        .fetch_one(&self.pool)
        .await?)
    }

    pub async fn list_order_formula_components(
        &self,
        owner: &str,
        product: &str,
        material: &str,
        variant: &str,
        order: &str,
    ) -> Result<Value, PreparationError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        let scope = OrderRecipeScope::new(owner, order, product, material);
        let selection = scoped_selection(&mut tx, &scope, variant).await?;
        let (name, formulas, additives) = match selection {
            Some(recipe) if recipe.is_pinned => (recipe.name, recipe.formulas, recipe.additives),
            draft => {
                let (catalog_name, additives): (String, Value) = sqlx::query_as(
                    "SELECT name,additives FROM mini_preparation_formula_variants WHERE id=$1",
                )
                .bind(variant)
                .fetch_one(&mut *tx)
                .await?;
                let name = draft.map_or(catalog_name, |recipe| recipe.name);
                (name, catalog_recipe(&mut tx, variant).await?, additives)
            }
        };
        let key: String =
            sqlx::query_scalar("SELECT encode(public.mini_preparation_recipe_key($1,$2),'hex')")
                .bind(&formulas)
                .bind(&additives)
                .fetch_one(&mut *tx)
                .await?;
        tx.commit().await?;
        Ok(
            json!({"product_code":product,"material_id":material,"variant_name":name,
            "recipe_key":key,"formulas":formulas,"additives":additives}),
        )
    }
}
