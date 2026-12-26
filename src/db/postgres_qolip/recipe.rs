use super::super::reworks::storage_error;
use super::*;
use crate::core::qolip::{QolipProductSpec, QolipRecipe};

pub(in crate::db::postgres_qolip) async fn save_recipe(
    pool: &PgPool,
    input: &QolipRecipe,
    principal: &Principal,
    allowed: Option<&[String]>,
) -> Result<Vec<QolipProductSpec>, QolipError> {
    let mut tx = pool.begin().await.map_err(storage_error)?;
    lock_composition(&mut tx).await?;
    let set = read_sets(&mut tx, allowed, Some(&input.set_id))
        .await?
        .pop()
        .ok_or(QolipError::SetChanged)?;
    let members = set.snapshot.members;
    if set.snapshot.fingerprint != input.fingerprint
        || input
            .colors
            .keys()
            .any(|c| !members.iter().any(|m| &m.qolip_code == c))
    {
        return Err(QolipError::SetChanged);
    }
    for m in &members {
        owner(&m.warehouse, allowed)?;
        if input
            .colors
            .get(&m.qolip_code)
            .is_some_and(String::is_empty)
            && !m.color.is_empty()
        {
            return Err(QolipError::InvalidColor);
        }
    }
    let (item, name, group) = sqlx::query_as::<_, (String, String, String)>(
        "SELECT code, name, item_group FROM mini_items WHERE code=$1 FOR KEY SHARE",
    )
    .bind(&input.item_code)
    .fetch_optional(&mut *tx)
    .await
    .map_err(storage_error)?
    .ok_or(QolipError::MissingItem)?;
    reject_product_in_use(&mut tx, &item).await?;
    let codes = members
        .iter()
        .map(|m| m.qolip_code.clone())
        .collect::<Vec<_>>();
    lock_codes(&mut tx, &codes).await?;
    let blocked = sqlx::query_scalar::<_, bool>(concat!(
        "SELECT EXISTS (SELECT 1 FROM (",
        include_str!("unavailable_molds.sql"),
        ") b WHERE code_key = ANY($1))"
    ))
    .bind(
        codes
            .iter()
            .map(|c| c.trim().to_lowercase())
            .collect::<Vec<_>>(),
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(storage_error)?;
    if blocked {
        return Err(QolipError::QolipInUse);
    }
    let current = sqlx::query_as::<_,(String,String,bool)>(
        "SELECT s.qolip_code, COALESCE(s.payload_json->'ink_by_product'->>e.item_code_key, s.payload_json->>'color',''),e.is_extension
         FROM mini_qolip_effective_product_molds e JOIN mini_qolip_product_specs s ON s.qolip_code=e.qolip_code
         WHERE s.qolip_set_id=$1 AND e.item_code=$2")
        .bind(&input.set_id).bind(&item).fetch_all(&mut *tx).await.map_err(storage_error)?;
    // Keep individually attached extensions as extensions. Promoting them to
    // a base set would silently change the other alternatives for this SKU.
    let extensions = !current.is_empty() && current.iter().all(|row| row.2);
    if current
        .into_iter()
        .map(|(k, v, _)| (k, v))
        .collect::<BTreeMap<_, _>>()
        != input.previous
    {
        return Err(QolipError::SetChanged);
    }
    if !extensions {
        sqlx::query("INSERT INTO mini_qolip_set_products(set_id,item_code,created_by_role,created_by_ref,created_by_name)
            VALUES ($1,$2,$3,$4,$5) ON CONFLICT DO NOTHING")
            .bind(&input.set_id).bind(&item).bind(role_code(&principal.role)).bind(&principal.ref_).bind(&principal.display_name)
            .execute(&mut *tx).await.map_err(storage_error)?;
    }
    let mut result = Vec::new();
    for mut m in members {
        let code = &m.qolip_code;
        let ink = input.colors.get(code);
        if ink.is_none() || extensions {
            write_override(
                &mut tx,
                &item,
                code,
                if ink.is_some() { "include" } else { "exclude" },
                principal,
            )
            .await?;
        } else {
            sqlx::query("DELETE FROM mini_qolip_product_overrides WHERE item_code_key=lower(btrim($1)) AND qolip_code=$2")
                .bind(&item).bind(code).execute(&mut *tx).await.map_err(storage_error)?;
        }
        // Store only overrides. Physical color, QR and checkout records are immutable here.
        sqlx::query("UPDATE mini_qolip_product_specs SET payload_json=jsonb_set(payload_json,'{ink_by_product}',
           (COALESCE(payload_json->'ink_by_product','{}'::jsonb) - lower(btrim($2))) ||
           CASE WHEN $3::text IS NULL THEN '{}'::jsonb ELSE jsonb_build_object(lower(btrim($2)), $3::text) END),updated_at=now()
           WHERE qolip_code=$1")
           .bind(code).bind(&item).bind(ink.filter(|v| **v!=m.color)).execute(&mut *tx).await.map_err(storage_error)?;
        if let Some(color) = ink {
            m.item_code = item.clone();
            m.item_name = name.clone();
            m.item_group = group.clone();
            m.color = color.clone();
            m.is_extension = extensions;
            result.push(m);
        }
    }
    let effective=sqlx::query_scalar::<_,String>("SELECT e.qolip_code FROM mini_qolip_effective_product_molds e
        JOIN mini_qolip_product_specs s ON s.qolip_code=e.qolip_code WHERE e.item_code=$1 AND s.qolip_set_id=$2")
        .bind(&item).bind(&input.set_id).fetch_all(&mut *tx).await.map_err(storage_error)?;
    if effective.len() != input.colors.len()
        || effective.iter().any(|c| !input.colors.contains_key(c))
    {
        return Err(QolipError::SetChanged);
    }
    audit(
        &mut tx,
        principal,
        "set_recipe",
        &item,
        serde_json::json!({"set_id":input.set_id,"before":input.previous,"after":input.colors}),
    )
    .await?;
    tx.commit().await.map_err(storage_error)?;
    Ok(result)
}
