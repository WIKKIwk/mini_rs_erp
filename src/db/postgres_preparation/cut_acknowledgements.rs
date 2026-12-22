use super::{orders::PreparationOrderCandidate, *};
use sha2::{Digest, Sha256};

fn digest(input: impl serde::Serialize) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&input).expect("cut acknowledgement"))
    )
}

impl PreparationOrderCandidate {
    // A material's repeated layers share a budget. An unrelated material or a
    // cosmetic order edit must not invalidate its historical acknowledgement.
    pub(super) fn apply_acknowledgements(
        &mut self,
        layers: &mut Vec<(String, u32)>,
        selected: Option<&str>,
        recorded: &[(String, String)],
    ) {
        let mut groups = BTreeMap::<String, Vec<u32>>::new();
        for (id, micron) in layers.iter() {
            groups.entry(id.clone()).or_default().push(*micron);
        }
        let mut hidden = std::collections::BTreeSet::new();
        for (id, mut microns) in groups {
            microns.sort_unstable();
            let key = digest((
                &self.map.id,
                &id,
                self.map.width_mm,
                self.map.base_length,
                self.map.order_kg,
                microns,
            ));
            if recorded
                .iter()
                .any(|(material, spec)| material == &id && spec == &key)
            {
                hidden.insert(id);
            } else if selected.is_none_or(|m| m == id) {
                self.cut_targets.insert(id, key);
            }
        }
        if !hidden.is_empty() {
            layers.retain(|(id, _)| !hidden.contains(id));
            self.allowed &= !self.cut_targets.is_empty();
        }
    }

    pub(crate) fn cut_key(&self) -> String {
        if self.cut_targets.is_empty() || self.progress.phase != "free" {
            return String::new();
        }
        digest((&self.map.id, &self.cut_targets))
    }
}

// All submission and edit paths take these locks before reading the catalog.
// This also serializes two different teams sharing a material assignment.
pub(super) async fn lock_orders(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[&str],
) -> Result<(), PreparationError> {
    sqlx::query("SELECT id FROM mini_production_maps WHERE id=ANY($1) ORDER BY id FOR UPDATE")
        .bind(ids)
        .fetch_all(&mut **tx)
        .await?;
    Ok(())
}

impl PostgresPreparationStore {
    pub(crate) async fn cut_ack_stamp(&self, owner: &str) -> Result<String, PreparationError> {
        Ok(sqlx::query_scalar(
            "SELECT md5(coalesce(string_agg(a.specification_key,',' ORDER BY a.specification_key),''))
             FROM mini_preparation_cut_acknowledgements a
             JOIN mini_preparation_material_responsibilities r USING(material_id)
             WHERE r.principal_ref=$1 AND r.principal_role='tayyorlov_masteri'",
        ).bind(owner).fetch_one(&self.pool).await?)
    }

    pub(crate) async fn mark_cut(
        &self,
        owner: &str,
        request_id: &str,
        material: Option<&str>,
        orders: &BTreeMap<String, String>,
    ) -> Result<(), PreparationError> {
        let mut tx = self.begin(owner, request_id).await?;
        let hash = digest((material, orders));
        let conflict = || PreparationError::Conflict("Buyurtma o‘zgardi. Ro‘yxatni yangilang.");
        let previous: Vec<(String, String)> = sqlx::query_as(
            "SELECT DISTINCT order_id, request_digest FROM mini_preparation_cut_acknowledgements
             WHERE confirmed_by=$1 AND request_id=$2",
        )
        .bind(owner)
        .bind(request_id)
        .fetch_all(&mut *tx)
        .await?;
        if !previous.is_empty() {
            if previous.len() != orders.len()
                || previous
                    .iter()
                    .any(|(id, old)| old != &hash || !orders.contains_key(id))
            {
                return Err(conflict());
            }
            return Ok(());
        }
        let ids = orders.keys().map(String::as_str).collect::<Vec<_>>();
        lock_orders(&mut tx, &ids).await?;
        sqlx::query(
            "SELECT material_id FROM mini_preparation_material_responsibilities
            WHERE principal_ref=$1 AND principal_role='tayyorlov_masteri' FOR SHARE",
        )
        .bind(owner)
        .fetch_all(&mut *tx)
        .await?;
        let catalog = Self::order_list_catalog_tx(
            &mut tx,
            owner,
            "",
            true,
            material,
            true,
            Some(super::orders::Planning { excluding: None, only_ids: Some(&ids) }),
        )
        .await?;
        if catalog.candidates.len() != ids.len() {
            return Err(PreparationError::Forbidden);
        }
        for row in catalog.candidates {
            if !row.allowed && row.cut_targets.is_empty() {
                return Err(PreparationError::Forbidden);
            }
            if !row.allowed || row.cut_key() != orders[&row.map.id] {
                return Err(conflict());
            }
            let materials = row
                .cut_targets
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>();
            // Journal progress is owner-scoped. Also guard against another
            // master's jobs, including frozen plans and mixed-material runs.
            let busy: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM mini_preparation_cutting_jobs j
                 WHERE j.control_state <> 'cancelled'
                   AND (j.plan->>'material_id'=ANY($2) OR j.plan->>'mixed_materials'='true')
                   AND j.plan->'orders' @> jsonb_build_array(jsonb_build_object('order_id',$1::text)))"
            ).bind(&row.map.id).bind(&materials).fetch_one(&mut *tx).await?;
            if busy {
                return Err(conflict());
            }
            for (material_id, spec) in row.cut_targets {
                sqlx::query(
                    "INSERT INTO mini_preparation_cut_acknowledgements
                    (order_id,material_id,specification_key,confirmed_by,request_id,request_digest)
                    VALUES ($1,$2,$3,$4,$5,$6)",
                )
                .bind(&row.map.id)
                .bind(material_id)
                .bind(spec)
                .bind(owner)
                .bind(request_id)
                .bind(&hash)
                .execute(&mut *tx)
                .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }
}
