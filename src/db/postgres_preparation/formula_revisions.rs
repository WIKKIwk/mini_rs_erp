use super::formula_variant_orders::OrderRecipeScope;
use super::*;

pub(super) fn parse_stored_formula_lines(lines: &Value) -> Result<Vec<FormulaLine>, PreparationError> {
    #[derive(serde::Deserialize)]
    struct StoredLine {
        item_code: String,
        percent: String,
        #[serde(default)]
        additive: bool,
    }

    let lines: Vec<StoredLine> = serde::Deserialize::deserialize(lines)
        .map_err(|_| PreparationError::Invalid("Formula tarkibi noto‘g‘ri"))?;
    Ok(lines.into_iter().map(|line| FormulaLine {
        item_code: line.item_code,
        percent: line.percent,
        additive: line.additive,
    }).collect())
}

// The same JSON is read by the catalog, order revisions and production snapshots.
pub(super) fn formula_line_payload(
    lines: Vec<NormalizedFormulaLine>,
    mut names: impl FnMut(&str) -> String,
) -> Value {
    let mut rows: Vec<_> = lines.into_iter().map(|line| {
        let name = names(&line.item_code);
        (line, name)
    }).collect();
    rows.sort_by(|(first, first_name), (second, second_name)| {
        first.additive.cmp(&second.additive)
            .then_with(|| first_name.to_lowercase().cmp(&second_name.to_lowercase()))
            .then_with(|| first.item_code.cmp(&second.item_code))
    });
    Value::Array(rows.into_iter().map(|(line, name)| {
        let mut value = json!({"item_code":line.item_code,"name":name,"percent":decimal_text(line.percent)});
        if line.additive {
            value["additive"] = json!(true);
        }
        value
    }).collect())
}

pub(super) async fn resolve_formula_lines(
    tx: &mut Transaction<'_, Postgres>,
    owner: &str,
    lines: Vec<NormalizedFormulaLine>,
) -> Result<Value, PreparationError> {
    let mut names = BTreeMap::new();
    // Normalized lines arrive in code order. Lock each ingredient once.
    for line in &lines {
        if !names.contains_key(&line.item_code) {
            let name = material_name(tx, owner, &line.item_code).await?;
            names.insert(line.item_code.clone(), name);
        }
    }
    Ok(formula_line_payload(lines, |code| names[code].clone()))
}

pub(super) async fn catalog_recipe(
    tx: &mut Transaction<'_, Postgres>,
    variant: &str,
) -> Result<Value, PreparationError> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object(
             'set_id',set_id,'formula_code',formula_code,'name',name,
             'share_percent',share_percent::text,'lines',lines,'updated_at',updated_at,
             'variant_id',variant_id) ORDER BY lower(name),name),'[]'::jsonb)
         FROM mini_preparation_formulas WHERE variant_id=$1",
    )
    .bind(variant)
    .fetch_one(&mut **tx)
    .await?)
}

pub(super) async fn catalog_additives(
    tx: &mut Transaction<'_, Postgres>,
    variant: &str,
) -> Result<Value, PreparationError> {
    Ok(sqlx::query_scalar("SELECT additives FROM mini_preparation_formula_variants WHERE id=$1")
        .bind(variant)
        .fetch_one(&mut **tx)
        .await?)
}

pub(super) async fn recipe_revision(
    tx: &mut Transaction<'_, Postgres>,
    variant: &str,
    formulas: &Value,
    additives: &Value,
) -> Result<i64, PreparationError> {
    // Formula writers and order selection share the owner's transaction lock.
    let existing = sqlx::query_scalar(
        "SELECT id FROM mini_preparation_formula_revisions
         WHERE variant_id=$1 AND content_key=public.mini_preparation_recipe_key($2,$3)",
    )
    .bind(variant)
    .bind(formulas)
    .bind(additives)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(id) = existing {
        return Ok(id);
    }
    Ok(sqlx::query_scalar(
        "INSERT INTO mini_preparation_formula_revisions(variant_id,content_key,formulas,additives)
         VALUES ($1,public.mini_preparation_recipe_key($2,$3),$2,$3) RETURNING id",
    )
    .bind(variant)
    .bind(formulas)
    .bind(additives)
    .fetch_one(&mut **tx)
    .await?)
}

pub(super) struct OrderRecipe {
    pub name: String,
    pub revision: i64,
    pub formulas: Value,
    pub additives: Value,
    pub is_pinned: bool,
}

impl OrderRecipe {
    pub fn summary(&self, variant: &str, code: &str) -> Value {
        let formulas = self.formulas.as_array().expect("recipe formulas array");
        let shares = formulas.iter().try_fold(0, |total, formula| {
            Some(total + decimal(formula["share_percent"].as_str()?).ok()?)
        });
        json!({
            "id":variant,"name":self.name,"formula_code":code,
            "revision_id":self.revision,"formula_count":formulas.len(),
            "shares_complete":!formulas.is_empty() && shares==Some(100*SCALE)
        })
    }
}

pub(super) async fn selected_recipe(
    tx: &mut Transaction<'_, Postgres>,
    scope: &OrderRecipeScope<'_>,
    variant: &str,
) -> Result<Option<OrderRecipe>, PreparationError> {
    let row: Option<(String, i64, Value, Value, bool)> = sqlx::query_as(
        "SELECT s.display_name, r.id, r.formulas, r.additives, s.is_pinned
         FROM mini_preparation_order_formula_selections s
         JOIN mini_preparation_formula_revisions r ON r.id=s.revision_id
         WHERE s.owner_ref=$1 AND s.order_id=$2 AND s.variant_id=$3
           AND s.product_code=$4 AND s.material_id=$5",
    )
    .bind(scope.owner)
    .bind(scope.order)
    .bind(variant)
    .bind(scope.product)
    .bind(scope.material)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(
        row.map(|(name, revision, formulas, additives, is_pinned)| OrderRecipe {
            name,
            revision,
            formulas,
            additives,
            is_pinned,
        }),
    )
}

pub(super) async fn pin_order_recipe(
    tx: &mut Transaction<'_, Postgres>,
    scope: &OrderRecipeScope<'_>,
    variant: &str,
) -> Result<OrderRecipe, PreparationError> {
    let existing = selected_recipe(tx, scope, variant).await?;
    if let Some(selection) = existing.filter(|selection| selection.is_pinned) {
        return Ok(selection);
    }
    let (name, product, material): (String, String, String) = sqlx::query_as(
        "SELECT name,product_code,material_id FROM mini_preparation_formula_variants
         WHERE id=$1 AND owner_ref=$2",
    )
    .bind(variant)
    .bind(scope.owner)
    .fetch_one(&mut **tx)
    .await?;
    let formulas = catalog_recipe(tx, variant).await?;
    let additives = catalog_additives(tx, variant).await?;
    let revision = recipe_revision(tx, variant, &formulas, &additives).await?;
    // An empty catalog has no recipe to freeze. Retain the order name while
    // the operator fills in the reusable draft, then pin on an explicit selection.
    let is_pinned = product != scope.product
        || material != scope.material
        || formulas.as_array().is_some_and(|parts| !parts.is_empty());
    sqlx::query(
        "INSERT INTO mini_preparation_order_formula_selections
         (owner_ref,order_id,variant_id,product_code,material_id,revision_id,display_name,is_pinned)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
         ON CONFLICT (owner_ref,order_id,variant_id,product_code,material_id)
         DO UPDATE SET revision_id=EXCLUDED.revision_id,is_pinned=EXCLUDED.is_pinned
         WHERE NOT mini_preparation_order_formula_selections.is_pinned",
    )
    .bind(scope.owner)
    .bind(scope.order)
    .bind(variant)
    .bind(scope.product)
    .bind(scope.material)
    .bind(revision)
    .bind(&name)
    .bind(is_pinned)
    .execute(&mut **tx)
    .await?;
    // Read the canonical revision when the same composition was saved before.
    selected_recipe(tx, scope, variant)
        .await?
        .ok_or(PreparationError::StoreFailed)
}

pub(super) async fn update_order_revision(
    tx: &mut Transaction<'_, Postgres>,
    scope: &OrderRecipeScope<'_>,
    variant: &str,
    recipe: &OrderRecipe,
) -> Result<(), PreparationError> {
    let revision = recipe_revision(tx, variant, &recipe.formulas, &recipe.additives).await?;
    sqlx::query(
        "UPDATE mini_preparation_order_formula_selections SET revision_id=$6
         WHERE owner_ref=$1 AND order_id=$2 AND variant_id=$3
           AND product_code=$4 AND material_id=$5 AND revision_id<>$6",
    )
    .bind(scope.owner)
    .bind(scope.order)
    .bind(variant)
    .bind(scope.product)
    .bind(scope.material)
    .bind(revision)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
