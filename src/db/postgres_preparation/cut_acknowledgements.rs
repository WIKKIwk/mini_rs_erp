use super::{orders::PreparationOrderCandidate, *};
use sha2::{Digest, Sha256};

fn digest(input: impl serde::Serialize) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&input).expect("cut acknowledgement"))
    )
}

pub(super) fn specification_key(
    order: &str, material: &str, width: Option<f64>, length: Option<f64>,
    kg: Option<f64>, mut microns: Vec<u32>,
) -> String {
    microns.sort_unstable();
    digest((order, material, width, length, kg, microns))
}

#[derive(sqlx::FromRow)]
pub(super) struct Acknowledgement {
    pub order_id: String,
    material_id: String,
    specification_key: String,
    acknowledgement_id: i64,
    active: bool,
    own: bool,
}

impl PreparationOrderCandidate {
    // A material's repeated layers share a budget. An unrelated material or a
    // cosmetic order edit must not invalidate its historical acknowledgement.
    pub(super) fn apply_acknowledgements(
        &mut self,
        layers: &mut Vec<(String, u32)>,
        selected: Option<&str>,
        recorded: &[Acknowledgement],
        marked: bool,
    ) {
        let mut groups = BTreeMap::<String, Vec<u32>>::new();
        for (id, micron) in layers.iter() {
            groups.entry(id.clone()).or_default().push(*micron);
        }
        let mut hidden = std::collections::BTreeSet::new();
        for (id, microns) in groups {
            let key = specification_key(
                &self.map.id,
                &id,
                self.map.width_mm,
                self.map.base_length,
                self.map.order_kg,
                microns,
            );
            let latest = recorded
                .iter()
                .find(|ack| ack.material_id == id && ack.specification_key == key);
            let active = latest.is_some_and(|ack| ack.active);
            if active {
                hidden.insert(id.clone());
            }
            if selected.is_some_and(|m| m != id)
                || marked != active
                || (marked && !latest.is_some_and(|ack| ack.own))
            {
                continue;
            }
            if let Some(ack) = latest {
                self.cut_cycles.insert(id.clone(), ack.acknowledgement_id);
            }
            self.cut_targets.insert(id, key);
        }
        if marked {
            layers.retain(|(id, _)| self.cut_targets.contains_key(id));
            self.allowed &= !self.cut_targets.is_empty();
        } else if !hidden.is_empty() {
            layers.retain(|(id, _)| !hidden.contains(id));
            self.allowed &= !self.cut_targets.is_empty();
        }
    }

    pub(crate) fn cut_key(&self) -> String {
        if self.cut_targets.is_empty() || !matches!(self.progress.phase, "free" | "marked") {
            return String::new();
        }
        // Keep first-time keys stable. A later mark/undo cycle must never
        // replay an earlier command against the same material specification.
        if self.cut_cycles.is_empty() {
            digest((&self.map.id, &self.cut_targets))
        } else {
            digest((
                &self.map.id,
                self.progress.phase,
                &self.cut_targets,
                &self.cut_cycles,
            ))
        }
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
             WHERE ($2::text IS NULL OR r.section_id=$2) AND a.reversed_at IS NULL AND r.principal_ref=$1 AND r.principal_role='tayyorlov_masteri'",
        ).bind(owner)
        .bind(crate::db::postgres_preparation::sections::current_section()).fetch_one(&self.pool).await?)
    }

    pub(crate) async fn change_cut_mark(
        &self,
        owner: &str,
        request_id: &str,
        material: Option<&str>,
        orders: &BTreeMap<String, String>,
        undo: bool,
    ) -> Result<(), PreparationError> {
        let mut tx = self.begin(owner, request_id).await?;
        let hash = digest((material, orders));
        let conflict = || PreparationError::Conflict("Buyurtma o‘zgardi. Ro‘yxatni yangilang.");
        let replay = if undo {
            "SELECT DISTINCT order_id, reversal_digest FROM mini_preparation_cut_acknowledgements
             WHERE reversed_by=$1 AND reversal_request_id=$2"
        } else {
            "SELECT DISTINCT order_id, CASE WHEN reversed_at IS NULL THEN request_digest ELSE '' END
             FROM mini_preparation_cut_acknowledgements WHERE confirmed_by=$1 AND request_id=$2"
        };
        let previous: Vec<(String, String)> = sqlx::query_as(replay)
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
            WHERE ($2::text IS NULL OR section_id=$2) AND principal_ref=$1 AND principal_role='tayyorlov_masteri' FOR SHARE",
        )
        .bind(owner)
        .bind(crate::db::postgres_preparation::sections::current_section())
        .fetch_all(&mut *tx)
        .await?;
        let catalog = Self::order_list_catalog_tx(
            &mut tx,
            owner,
            "",
            true,
            material,
            true,
            Some(super::orders::Planning {
                excluding: None,
                only_ids: Some(&ids),
                marked: undo,
            }),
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
                if undo {
                    let result = sqlx::query(
                        "UPDATE mini_preparation_cut_acknowledgements
                         SET reversed_by=$1, reversed_at=clock_timestamp(), reversal_request_id=$2, reversal_digest=$3
                         WHERE acknowledgement_id=$4 AND confirmed_by=$1 AND reversed_at IS NULL
                           AND order_id=$5 AND material_id=$6 AND specification_key=$7"
                    ).bind(owner).bind(request_id).bind(&hash).bind(row.cut_cycles[&material_id])
                        .bind(&row.map.id).bind(&material_id).bind(&spec).execute(&mut *tx).await?;
                    if result.rows_affected() != 1 {
                        return Err(conflict());
                    }
                    continue;
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversal_keys_track_only_the_selected_material_and_its_confirmation_cycle() {
        let view = |marked: bool, selected: Option<&str>, history: &[Acknowledgement]| {
            let mut row = PreparationOrderCandidate {
                map: serde_json::from_value(json!({"id":"zakaz-8768","code":"Z8768",
                    "order_number":"8768","product_code":"FILM","title":"Film","width_mm":100}))
                    .unwrap(),
                created_us: 0,
                allowed: true,
                needs_authority: false,
                progress: Default::default(),
                layers: vec![],
                microns: Default::default(),
                fallback_keys: Default::default(),
                cut_targets: Default::default(),
                cut_cycles: Default::default(),
            };
            row.progress.phase = if marked { "marked" } else { "free" };
            let mut layers = vec![("film".into(), 15), ("foil".into(), 22)];
            row.apply_acknowledgements(&mut layers, selected, history, marked);
            row
        };
        let film = Some("film");
        let before = view(false, film, &[]);
        let foil = view(false, Some("foil"), &[]).cut_key();
        let mut history = [Acknowledgement {
            order_id: before.map.id.clone(),
            material_id: "film".into(),
            specification_key: before.cut_targets["film"].clone(),
            acknowledgement_id: 1,
            active: true,
            own: true,
        }];
        let marked = view(true, None, &history);
        assert!(marked.allowed);
        assert_eq!(marked.cut_targets, before.cut_targets);
        assert!(!view(false, film, &history).allowed);
        assert_eq!(view(false, None, &history).cut_key(), foil);
        history[0].own = false;
        assert!(!view(true, None, &history).allowed);
        assert!(!view(false, film, &history).allowed);
        history[0].own = true;
        history[0].active = false;
        assert!(!view(true, film, &history).allowed);
        let restored = view(false, film, &history);
        assert!(restored.allowed);
        assert_ne!(restored.cut_key(), before.cut_key());
        assert_eq!(view(false, Some("foil"), &history).cut_key(), foil);
        history[0].active = true;
        history[0].acknowledgement_id = 2;
        assert_ne!(view(true, film, &history).cut_key(), marked.cut_key());
    }
}
