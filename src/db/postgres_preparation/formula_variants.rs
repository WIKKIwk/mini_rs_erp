use super::*;

pub(super) async fn variant_scope(
    tx: &mut Transaction<'_, Postgres>,
    owner: &str,
    code: &str,
    material: &str,
    variant_id: &str,
    create_default: bool,
) -> Result<String, PreparationError> {
    let variant = variant_id.trim();
    if variant.is_empty() && create_default {
        return sqlx::query_scalar(
            "SELECT public.mini_preparation_default_formula_variant($1,$2,$3)",
        )
        .bind(owner)
        .bind(code)
        .bind(material)
        .fetch_one(&mut **tx)
        .await
        .map_err(PreparationError::from);
    }
    sqlx::query_scalar(
        "SELECT id FROM mini_preparation_formula_variants WHERE owner_ref=$1 AND product_code=$2
         AND archived_at IS NULL AND material_id=$3 AND ((id=$4 AND $4<>'') OR ($4='' AND is_default))",
    )
    .bind(owner)
    .bind(code)
    .bind(material)
    .bind(variant)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(PreparationError::Invalid(
        "Shnek varianti topilmadi. Ro‘yxatni yangilang",
    ))
}

fn checked_formula_materials(
    primary: &str,
    additional: &[String],
    assigned: &[String],
) -> Result<Vec<String>, PreparationError> {
    let primary = primary.trim().to_lowercase();
    if primary.is_empty() || !assigned.contains(&primary) {
        return Err(PreparationError::Forbidden);
    }
    let mut ids = std::collections::BTreeSet::new();
    for value in additional {
        let id = value.trim().to_lowercase();
        if id.is_empty() || id == primary || ids.contains(&id) {
            return Err(PreparationError::Invalid("Xomashyo tanlovi noto‘g‘ri"));
        }
        if !assigned.contains(&id) {
            return Err(PreparationError::Forbidden);
        }
        ids.insert(id);
    }
    Ok(ids.into_iter().collect())
}

impl PostgresPreparationStore {
    pub async fn update_formula_materials(
        &self,
        owner: &str,
        variant: &str,
        additional: &[String],
    ) -> Result<Value, PreparationError> {
        let mut tx = self.formula_write_transaction(owner).await?;
        let primary: String = sqlx::query_scalar(
            "SELECT material_id FROM mini_preparation_formula_variants
             WHERE owner_ref=$1 AND id=$2 AND catalog_source_id IS NULL AND archived_at IS NULL FOR UPDATE",
        )
        .bind(owner)
        .bind(variant)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(PreparationError::Forbidden)?;
        let assigned: Vec<String> = sqlx::query_scalar(
            "SELECT lower(material_id) FROM mini_preparation_material_responsibilities
             WHERE ($2::text IS NULL OR section_id=$2) AND principal_role='tayyorlov_masteri' AND principal_ref=$1",
        )
        .bind(owner)
        .bind(crate::db::postgres_preparation::sections::current_section())
        .fetch_all(&mut *tx)
        .await?;
        let ids = checked_formula_materials(&primary, additional, &assigned)?;
        sqlx::query(
            "UPDATE mini_preparation_formula_variants SET additional_material_ids=$3
             WHERE owner_ref=$1 AND id=$2 AND additional_material_ids IS DISTINCT FROM $3",
        )
        .bind(owner)
        .bind(variant)
        .bind(&ids)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(json!({"variant_id":variant,"additional_material_ids":ids}))
    }

    pub async fn formula_variants(
        &self,
        owner: &str,
        product: &str,
        material: &str,
        saved_only: bool,
    ) -> Result<Value, PreparationError> {
        let code = product.trim();
        let material = material.trim();
        if code.is_empty() || code.chars().count() > 160 || material.chars().count() > 128 {
            return Err(PreparationError::Invalid(
                "Mahsulot yoki homashyo noto‘g‘ri",
            ));
        }
        if !saved_only {
            responsibility_material_name_tx(&self.pool, owner, material)
                .await?
                .ok_or(PreparationError::Forbidden)?;
        }
        let variants: Vec<Value> = sqlx::query_scalar(
            "SELECT jsonb_build_object('id',v.id,'name',v.name,'formula_code',v.formula_code,'product_code',v.product_code,
                'material_id',v.material_id,'formula_count',count(f.name),
                'shares_complete',count(f.name)>0 AND count(f.name)=count(f.share_percent)
                    AND COALESCE(sum(f.share_percent),0)=100)
             FROM mini_preparation_formula_variants v LEFT JOIN mini_preparation_formulas f ON f.variant_id=v.id
             WHERE v.owner_ref=$1 AND v.product_code=$2 AND v.material_id=$3 AND v.catalog_source_id IS NULL AND v.archived_at IS NULL
             GROUP BY v.id ORDER BY v.created_at,v.id",
        ).bind(owner).bind(code).bind(material).fetch_all(&self.pool).await?;
        Ok(json!({"product_code":code,"material_id":material,"variants":variants}))
    }

    pub async fn create_formula_variant(
        &self,
        owner: &str,
        input: FormulaVariantCreate,
    ) -> Result<Value, PreparationError> {
        let name = input.normalized_name()?;
        let code = input.product_code.trim();
        let material = input.material_id.trim();
        let request = input.request_id.trim();
        let mut tx = self.formula_write_transaction(owner).await?;
        responsibility_material_name(&mut tx, owner, material).await?;
        let previous: Option<(String,String,String,String,bool)> = sqlx::query_as(
            "SELECT id,product_code,material_id,COALESCE(request_name,name),archived_at IS NOT NULL FROM mini_preparation_formula_variants WHERE owner_ref=$1 AND request_id=$2",
        ).bind(owner).bind(request).fetch_optional(&mut *tx).await?;
        let id = if let Some((id, previous_code, previous_material, previous_name, archived)) = previous {
            if archived {
                return Err(PreparationError::Conflict("Formula arxivlangan. Ro‘yxatni yangilang"));
            }
            if previous_code != code || previous_material != material || previous_name != name {
                return Err(PreparationError::Conflict(
                    "Variant yaratish so‘rovi boshqa ma’lumot bilan yuborilgan",
                ));
            }
            id
        } else {
            let duplicate: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mini_preparation_formula_variants
                WHERE owner_ref=$1 AND product_code=$2 AND material_id=$3 AND archived_at IS NULL AND lower(name)=lower($4))")
                .bind(owner).bind(code).bind(material).bind(&name).fetch_one(&mut *tx).await?;
            if duplicate {
                return Err(PreparationError::Conflict(
                    "Bunday nomli shnek varianti mavjud",
                ));
            }
            sqlx::query_scalar("INSERT INTO mini_preparation_formula_variants(owner_ref,product_code,material_id,name,request_id,request_name,is_default)
                VALUES ($1,$2,$3,$4,$5,$4,NOT EXISTS(SELECT 1 FROM mini_preparation_formula_variants
                    WHERE owner_ref=$1 AND product_code=$2 AND material_id=$3 AND is_default)) RETURNING id")
                .bind(owner).bind(code).bind(material).bind(&name).bind(request).fetch_one(&mut *tx).await?
        };
        let formula_code: String = sqlx::query_scalar(
            "SELECT formula_code FROM mini_preparation_formula_variants WHERE id=$1 AND owner_ref=$2",
        ).bind(&id).bind(owner).fetch_one(&mut *tx).await?;
        tx.commit().await?;
        Ok(json!({"id":id,"name":name,"formula_code":formula_code,"product_code":code,"material_id":material}))
    }

    pub async fn delete_catalog_variant(&self, owner: &str, id: &str) -> Result<Value, PreparationError> {
        let id = id.trim();
        let mut tx = self.formula_write_transaction(owner).await?;
        let archived: bool = sqlx::query_scalar(
            "SELECT archived_at IS NOT NULL FROM mini_preparation_formula_variants
             WHERE owner_ref=$1 AND id=$2 AND catalog_source_id IS NULL FOR UPDATE",
        )
        .bind(owner)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(PreparationError::Forbidden)?;

        // Catalog revisions and matching product codes alone are not usage.
        // Older cuts and batch snapshots may have no order selection.
        let used = archived || sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM mini_preparation_order_formula_selections WHERE variant_id=$1)
                 OR EXISTS(SELECT 1 FROM mini_preparation_formula_variants WHERE catalog_source_id=$1)
                 OR EXISTS(SELECT 1 FROM mini_preparation_cutting_jobs
                           WHERE plan #>> '{preparation_formula,variant_id}'=$1)
                 OR EXISTS(SELECT 1 FROM mini_preparation_cutting_plan_edits
                           WHERE before_plan #>> '{preparation_formula,variant_id}'=$1
                              OR after_plan #>> '{preparation_formula,variant_id}'=$1)
                 OR EXISTS(SELECT 1 FROM mini_rps_batches
                           WHERE owner_ref=$2 AND payload_json #>> '{order_assignment,preparation_formula,variant_id}'=$1)
                 OR EXISTS(SELECT 1 FROM mini_rps_batch_history
                           WHERE owner_ref=$2 AND payload_json #>> '{order_assignment,preparation_formula,variant_id}'=$1)",
        )
        .bind(id)
        .bind(owner)
        .fetch_one(&mut *tx)
        .await?;

        if used && !archived {
            sqlx::query(
                "UPDATE mini_preparation_formula_variants SET archived_at=now(), is_default=false
                 WHERE owner_ref=$1 AND id=$2",
            )
            .bind(owner)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        } else if !used {
            sqlx::query("DELETE FROM mini_preparation_formulas WHERE owner_ref=$1 AND variant_id=$2")
                .bind(owner)
                .bind(id)
                .execute(&mut *tx)
                .await?;
            sqlx::query("DELETE FROM mini_preparation_formula_variants WHERE owner_ref=$1 AND id=$2")
                .bind(owner)
                .bind(id)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(json!({"variant_id":id,"archived":used,"deleted":!used}))
    }
}

#[cfg(test)]
mod material_tests {
    use super::*;

    #[test]
    fn share_and_clear_without_changing_primary() {
        let assigned = ["cpp".into(), "pe".into(), "pe-white".into()];
        let extra = ["PE-white".into(), " PE ".into()];
        assert_eq!(
            checked_formula_materials("CPP", &extra, &assigned).unwrap(),
            ["pe", "pe-white"]
        );
        assert!(checked_formula_materials("cpp", &[], &assigned).unwrap().is_empty());
    }

    #[test]
    fn reject_unassigned_primary_or_target_and_duplicate_ids() {
        let assigned = ["cpp".into(), "pe".into()];
        assert!(checked_formula_materials("other", &[], &assigned).is_err());
        for ids in [
            vec!["pe".into(), "other".into()],
            vec!["cpp".into()],
            vec!["pe".into(), "PE".into()],
            vec!["".into()],
        ] {
            assert!(checked_formula_materials("cpp", &ids, &assigned).is_err());
        }
    }
}
