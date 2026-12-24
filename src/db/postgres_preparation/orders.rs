//! Compact preparation orders. Planning reads share the production journal in the same snapshot.
use super::*;
use crate::core::calculate_orders::CalculateOrderTemplate;
use crate::core::formula::LayerInput;
use crate::core::production_map::ProductionMapDefinition;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Clone, PartialEq, Serialize)]
pub(crate) struct PreparationOrderMaterialLayer {
    #[serde(flatten)]
    progress: Option<super::order_progress::LayerProgress>,
    material_name: String,
    micron: Option<u32>,
}

fn material_layers(
    layers: &[(String, u32)],
    materials: &BTreeMap<String, String>,
    progress: &super::order_progress::Progress,
) -> Vec<PreparationOrderMaterialLayer> {
    layers.iter().enumerate().filter_map(|(index, (id, micron))| {
        Some(PreparationOrderMaterialLayer {
            material_name: materials.get(id)?.clone(),
            micron: (*micron > 0).then_some(*micron),
            progress: progress.layers.get(index).cloned(),
        })
    }).collect()
}

pub(super) struct Planning<'a> {
    pub excluding: Option<i64>,
    pub only_ids: Option<&'a [&'a str]>,
    pub marked: bool,
}

pub(crate) struct PreparationOrderCandidate {
    pub(crate) progress: super::order_progress::Progress,
    pub(crate) layers: Vec<PreparationOrderMaterialLayer>,
    pub(super) cut_targets: BTreeMap<String, String>,
    pub(super) cut_cycles: BTreeMap<String, i64>,
    pub map: ProductionMapDefinition,
    pub created_us: i64,
    pub fallback_keys: BTreeSet<String>,
    pub allowed: bool,
    pub microns: BTreeSet<u32>,
    /// Executed/cooperative orders need the existing scoped visibility rules.
    pub needs_authority: bool,
}

pub(crate) struct PreparationOrderCatalog {
    pub responsibilities: Value,
    pub sequence: Vec<String>,
    pub candidates: Vec<PreparationOrderCandidate>,
}

impl PostgresPreparationStore {
    /// Tuple identities detect committed label/material edits without reading
    /// or decoding map/template JSON. Production authority is separately bound
    /// to its live revision. Include every template because legacy customer
    /// fallbacks can match a product/width from outside this apparatus.
    pub(crate) async fn order_list_metadata_stamp(
        &self,
        apparatus: &str,
        all_apparatus: bool,
        with_microns: bool,
    ) -> Result<String, PreparationError> {
        Ok(sqlx::query_scalar(
            "WITH candidates AS MATERIALIZED (
                SELECT m.id,m.xmin::text AS version,m.ctid::text AS location
                FROM mini_production_maps m
                WHERE m.id LIKE 'zakaz-%' AND m.lifecycle_status IN ('released','in_progress')
                  AND ($2 OR m.id IN (SELECT map_id FROM mini_production_map_nodes
                    WHERE canonical_apparatus_id=$1 OR canonical_alternative_apparatus_id=$1))
             ) SELECT md5(jsonb_build_array(
                (SELECT COALESCE(string_agg(id||':'||version||':'||location,',' ORDER BY id),'')
                 FROM candidates),
                (SELECT COALESCE(string_agg(d.order_id||':'||d.xmin::text||':'||d.ctid::text,',' ORDER BY d.order_id),'')
                 FROM mini_order_document_numbers d WHERE d.order_id IN (SELECT id FROM candidates)),
                (SELECT COALESCE(string_agg(p.id||':'||p.xmin::text||':'||p.ctid::text,',' ORDER BY p.id),'')
                 FROM mini_order_products p WHERE p.order_id IN (SELECT id FROM candidates)),
                (SELECT COALESCE(string_agg(o.id||':'||o.xmin::text||':'||o.ctid::text,',' ORDER BY o.id),'')
                 FROM mini_orders o WHERE $3 AND o.calculation_json IS NOT NULL
                   AND o.id IN (SELECT id FROM candidates)),
                (SELECT COALESCE(string_agg(t.id||':'||t.xmin::text||':'||t.ctid::text,',' ORDER BY t.id),'')
                 FROM mini_quick_order_templates t),
                (SELECT COALESCE(string_agg(q.xmin::text||':'||q.ctid::text,','),'')
                 FROM mini_queue_sequences q WHERE q.canonical_apparatus_id=$1)
             )::text)",
        )
        .bind(apparatus)
        .bind(all_apparatus)
        .bind(with_microns)
        .fetch_one(&self.pool)
        .await?)
    }

    pub(crate) async fn order_list_catalog(
        &self,
        owner: &str,
        apparatus: &str,
        all_apparatus: bool,
        material_id: Option<&str>,
        with_microns: bool,
        planning: bool,
    ) -> Result<PreparationOrderCatalog, PreparationError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        let catalog = Self::order_list_catalog_tx(
            &mut tx, owner, apparatus, all_apparatus, material_id, with_microns,
            planning.then_some(Planning { excluding: None, only_ids: None, marked: false }),
        ).await?;
        tx.commit().await?;
        Ok(catalog)
    }

    pub(super) async fn order_list_catalog_tx(
        tx: &mut Transaction<'_, Postgres>,
        owner: &str,
        apparatus: &str,
        all_apparatus: bool,
        material_id: Option<&str>,
        with_microns: bool,
        planning: Option<Planning<'_>>,
    ) -> Result<PreparationOrderCatalog, PreparationError> {
        let only_ids = planning.as_ref().and_then(|p| p.only_ids);
        let marked = planning.as_ref().is_some_and(|p| p.marked);
        let responsibilities: Vec<Value> = sqlx::query_scalar(
            "SELECT jsonb_build_object('material_id',material_id,'material_name',material_name)
             FROM mini_preparation_material_responsibilities
             WHERE ($2::text IS NULL OR section_id=$2) AND principal_role='tayyorlov_masteri' AND principal_ref=$1
             ORDER BY lower(material_id),lower(material_name)",
        )
        .bind(owner)
        .bind(crate::db::postgres_preparation::sections::current_section())
        .fetch_all(&mut **tx)
        .await?;
        if responsibilities.is_empty() {
            return Ok(PreparationOrderCatalog {
                responsibilities: json!({"materials":[]}),
                sequence: Vec::new(),
                candidates: Vec::new(),
            });
        }
        let sequence: Option<Value> = sqlx::query_scalar(
            "SELECT order_ids FROM mini_queue_sequences WHERE canonical_apparatus_id=$1",
        )
        .bind(apparatus)
        .fetch_optional(&mut **tx)
        .await?;
        // The indexed node projection is only a candidate filter. Shared Rust
        // topology and alternative selection still decide actual membership.
        let rows = sqlx::query(
            "SELECT (extract(epoch FROM m.created_at)*1000000)::bigint AS created_us,
             jsonb_build_object(
                'id',m.id,'product_code',COALESCE(m.map_json->>'product_code',''),
                'title',COALESCE(m.map_json->>'title',''),'code',COALESCE(m.map_json->>'code',''),
                'order_number',COALESCE(m.map_json->>'order_number',''),
                'customer_name',COALESCE(m.map_json->>'customer_name',''),
                'width_mm',CASE WHEN jsonb_typeof(m.map_json->'width_mm')='number'
                    THEN m.map_json->'width_mm' ELSE NULL END,
                'order_kg',CASE WHEN jsonb_typeof(m.map_json->'order_kg')='number' THEN m.map_json->'order_kg' END,
                'base_length',CASE WHEN jsonb_typeof(m.map_json->'base_length')='number'
                    THEN m.map_json->'base_length' ELSE NULL END,
                'image_id',COALESCE(m.map_json->>'image_id',''),
                'nodes',COALESCE((SELECT jsonb_agg(jsonb_build_object(
                    'id',n->>'id','kind',n->>'kind','title',COALESCE(n->>'title',''),
                    'apparatus_id',COALESCE(n->>'apparatus_id',''),
                    'item_code',COALESCE(n->>'item_code',''),
                    'alternative_group_id',COALESCE(n->>'alternative_group_id',''),
                    'alternative_assigned_apparatus_id',COALESCE(n->>'alternative_assigned_apparatus_id','')
                 ) ORDER BY ordinal) FROM jsonb_array_elements(m.map_json->'nodes')
                   WITH ORDINALITY node(n,ordinal)),'[]'::jsonb),
                'edges',COALESCE(m.map_json->'edges','[]'::jsonb)
             ) AS summary,
             (jsonb_typeof(m.map_json->'order_kg')='number'
              AND (m.map_json->>'order_kg')::numeric>0 AND EXISTS (
                SELECT 1 FROM mini_preparation_material_responsibilities r
                WHERE ($7::text IS NULL OR r.section_id=$7) AND r.principal_role='tayyorlov_masteri' AND r.principal_ref=$1
                  AND ($4::text IS NULL OR r.material_id=$4) AND (
                  EXISTS (SELECT 1 FROM mini_order_products p
                    LEFT JOIN LATERAL jsonb_array_elements(COALESCE(p.layers_json,'[]'::jsonb)) l ON true
                    WHERE p.order_id=m.id AND (
                      lower(COALESCE(l->>'material_id',''))=lower(r.material_id)
                      OR lower(COALESCE(l->>'material',''))=lower(r.material_name)
                      OR EXISTS (SELECT 1 FROM jsonb_array_elements(COALESCE(l->'alternatives','[]'::jsonb)) alt
                        WHERE lower(COALESCE(alt->>'material_id',''))=lower(r.material_id)
                          OR lower(COALESCE(alt->>'material',''))=lower(r.material_name))
                      OR lower(COALESCE(p.first_layer_material,''))=lower(r.material_name)
                      OR lower(COALESCE(p.second_layer_material,''))=lower(r.material_name)
                      OR lower(COALESCE(p.third_layer_material,''))=lower(r.material_name)))
                  OR EXISTS (SELECT 1 FROM mini_quick_order_templates t
                    LEFT JOIN LATERAL jsonb_array_elements(COALESCE(t.payload_json->'layers','[]'::jsonb)) l ON true
                    WHERE btrim(COALESCE(t.payload_json->>'source_map_id',''))=m.id
                      AND NOT EXISTS (SELECT 1 FROM mini_order_products p WHERE p.order_id=m.id)
                      AND (lower(COALESCE(l->>'material_id',''))=lower(r.material_id)
                        OR lower(COALESCE(l->>'material',''))=lower(r.material_name)
                        OR EXISTS (SELECT 1 FROM jsonb_array_elements(COALESCE(l->'alternatives','[]'::jsonb)) alt
                          WHERE lower(COALESCE(alt->>'material_id',''))=lower(r.material_id)
                            OR lower(COALESCE(alt->>'material',''))=lower(r.material_name))
                        OR lower(COALESCE(t.payload_json->>'first_layer_material',''))=lower(r.material_name)
                        OR lower(COALESCE(t.payload_json->>'second_layer_material',''))=lower(r.material_name)
                        OR lower(COALESCE(t.payload_json->>'third_layer_material',''))=lower(r.material_name)))
                ))) AS allowed,
             (EXISTS (SELECT 1 FROM mini_order_run_sessions s WHERE s.order_id=m.id)
              OR EXISTS (SELECT 1 FROM mini_queue_states q WHERE q.order_id=m.id AND q.state<>'pending')
              OR EXISTS (SELECT 1 FROM mini_order_control_states c WHERE c.order_id=m.id AND c.state<>'active')
              OR EXISTS (SELECT 1 FROM mini_stage_order_controls c WHERE c.order_id=m.id)
              OR EXISTS (SELECT 1 FROM mini_print_preflight_holds h WHERE h.order_id=m.id
                         AND h.status IN ('held','running','passed'))
              OR EXISTS (SELECT 1 FROM mini_progress_batches b WHERE b.order_id=m.id)) AS needs_authority
             FROM mini_production_maps m
             WHERE m.id LIKE 'zakaz-%' AND m.lifecycle_status IN ('released','in_progress')
               AND ($5::text[] IS NULL OR m.id=ANY($5))
               AND (NOT $6 OR EXISTS (SELECT 1 FROM mini_preparation_cut_acknowledgements a
                   WHERE a.order_id=m.id AND a.reversed_at IS NULL AND a.confirmed_by=$1
                     AND ($4 IS NULL OR a.material_id=$4)))
               AND ($3 OR m.id IN (SELECT map_id FROM mini_production_map_nodes
                   WHERE canonical_apparatus_id=$2 OR canonical_alternative_apparatus_id=$2))
             ORDER BY CASE WHEN $3 THEN m.created_at ELSE m.updated_at END DESC,m.id ASC",
        ).bind(owner).bind(apparatus).bind(all_apparatus).bind(material_id).bind(only_ids).bind(marked)
        .bind(crate::db::postgres_preparation::sections::current_section()).fetch_all(&mut **tx).await?;
        let mut candidates = Vec::with_capacity(rows.len());
        for row in rows {
            let payload: Value = row.try_get("summary")?;
            match serde_json::from_value::<ProductionMapDefinition>(payload) {
                Ok(map) => candidates.push(PreparationOrderCandidate {
                    created_us: row.try_get("created_us")?,
                    fallback_keys: super::order_customers::fallback_keys(&map),
                    map,
                    allowed: row.try_get::<Option<bool>, _>("allowed")?.unwrap_or(false),
                    cut_targets: BTreeMap::new(),
                    cut_cycles: BTreeMap::new(),
                    microns: BTreeSet::new(),
                    progress: Default::default(),
                    layers: Vec::new(),
                    needs_authority: row.try_get("needs_authority")?,
                }),
                Err(error) => tracing::warn!(?error, "skipping invalid preparation order topology"),
            }
        }
        let mut maps = candidates
            .iter()
            .filter(|candidate| candidate.allowed)
            .map(|candidate| candidate.map.clone())
            .collect::<Vec<_>>();
        super::order_customers::fill_customers(tx, &mut maps).await?;
        for (candidate, map) in candidates
            .iter_mut()
            .filter(|candidate| candidate.allowed)
            .zip(maps)
        {
            candidate.map = map;
        }
        let mut acknowledgements = BTreeMap::<String, Vec<super::cut_acknowledgements::Acknowledgement>>::new();
        let visible = candidates.iter().filter(|c| c.allowed)
            .map(|c| c.map.id.as_str()).collect::<Vec<_>>();
        for ack in sqlx::query_as::<_, super::cut_acknowledgements::Acknowledgement>(
            "SELECT DISTINCT ON (order_id,material_id,specification_key)
                order_id, material_id, specification_key, acknowledgement_id,
                reversed_at IS NULL AS active, confirmed_by=$2 AS own
             FROM mini_preparation_cut_acknowledgements
             WHERE order_id=ANY($1) AND material_id IN
               (SELECT material_id FROM mini_preparation_material_responsibilities WHERE ($3::text IS NULL OR section_id=$3) AND principal_ref=$2)
             ORDER BY order_id,material_id,specification_key,acknowledgement_id DESC"
        ).bind(&visible).bind(owner)
        .bind(crate::db::postgres_preparation::sections::current_section()).fetch_all(&mut **tx).await? {
            acknowledgements.entry(ack.order_id.clone()).or_default().push(ack);
        }
        if with_microns || planning.is_some() || !acknowledgements.is_empty() {
            let materials = responsibilities
                .iter()
                .filter_map(|row| {
                    let id = row["material_id"].as_str()?;
                    let name = row["material_name"].as_str().unwrap_or_default();
                    Some((id, crate::core::calculate_materials::normalize_key(name)))
                })
                .collect::<Vec<_>>();
            let ids = visible;
            let mut specs = sqlx::query_as::<_, (String, VecLayerSpecs)>(
                include_str!("order_microns.sql"),
            )
            .bind(&ids)
            .fetch_all(&mut **tx)
            .await?
            .into_iter()
            .collect::<BTreeMap<_, _>>();
            let names = responsibilities.iter().filter_map(|row| Some((
                row["material_id"].as_str()?.to_owned(), row["material_name"].as_str()?.to_owned(),
            ))).collect();
            let allocations = if let Some(plan) = planning {
                super::order_progress::allocations(tx, owner, &ids, plan.excluding).await?
            } else {
                BTreeMap::new()
            };
            for candidate in &mut candidates {
                let mut layers = specs.remove(&candidate.map.id)
                    .map(|specs| planned_layers(specs.0, &materials)).unwrap_or_default();
                let recorded = acknowledgements.remove(&candidate.map.id).unwrap_or_default();
                candidate.apply_acknowledgements(&mut layers, material_id, &recorded, marked);
                candidate.microns = layers.iter()
                    .filter(|(id, micron)| *micron > 0 && material_id.is_none_or(|selected| selected == id))
                    .map(|(_, micron)| *micron).collect();
                candidate.progress = super::order_progress::calculate(
                    &layers, candidate.map.base_length,
                    allocations.get(&candidate.map.id).map(Vec::as_slice).unwrap_or_default(), material_id,
                );
                candidate.allowed &= !candidate.progress.filled_by_opening;
                if marked {
                    // Never offer a reversal for a material already in real production.
                    candidate.allowed &= !candidate.progress.layers.iter()
                        .any(|layer| layer.ready_m > 0.0 || layer.queued_m > 0.0);
                    candidate.progress.phase = "marked";
                }
                candidate.layers = material_layers(&layers, &names, &candidate.progress);
            }
        }
        Ok(PreparationOrderCatalog {
            responsibilities: json!({"materials":responsibilities}),
            sequence: sequence
                .and_then(|value| serde_json::from_value(value).ok())
                .unwrap_or_default(),
            candidates,
        })
    }

    pub(crate) async fn order_list_detail_allowed(
        &self,
        owner: &str,
        id: &str,
    ) -> Result<bool, PreparationError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        let active: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM mini_production_maps m WHERE m.id=$1
              AND m.lifecycle_status IN ('released','in_progress')
              AND jsonb_typeof(m.map_json->'order_kg')='number'
              AND (m.map_json->>'order_kg')::numeric>0)",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        let mut allowed = active && super::order_matches_responsibility(&mut tx, owner, id).await?;
        if allowed && Self::acknowledged_layers(&mut tx, owner, id).await?.is_some_and(|c| !c.allowed) {
            allowed = false;
        }
        tx.commit().await?;
        Ok(allowed)
    }

    async fn acknowledged_layers(
        tx: &mut Transaction<'_, Postgres>, owner: &str, id: &str,
    ) -> Result<Option<PreparationOrderCandidate>, PreparationError> {
        if !sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM mini_preparation_cut_acknowledgements WHERE order_id=$1)"
        ).bind(id).fetch_one(&mut **tx).await? {
            return Ok(None);
        }
        let mut catalog = Self::order_list_catalog_tx(tx, owner, "", true, None, true,
            Some(Planning { excluding: None, only_ids: Some(&[id]), marked: false })).await?;
        Ok(catalog.candidates.pop())
    }

    pub(crate) async fn order_detail_material_layers(
        &self,
        owner: &str,
        order_id: &str,
        mut layers: Vec<LayerInput>,
        length: Option<f64>,
    ) -> Result<Vec<PreparationOrderMaterialLayer>, PreparationError> {
        if layers.is_empty() {
            layers = self.legacy_order_material_layers(order_id).await?;
        }

        let mut planned = Vec::new();
        for layer in layers {
            let mut id = layer.planned_material_id();
            if id.is_empty() {
                let name = layer.planned_material();
                if name.is_empty() {
                    continue;
                }
                let Some((resolved, _)) = calculate_material_id_by_name(&self.pool, &name).await?
                else {
                    continue;
                };
                id = resolved;
            }
            let micron = layer
                .planned_micron_text()
                .parse::<u32>()
                .ok()
                .filter(|&value| value > 0);
            planned.push((id.to_lowercase(), micron));
        }
        let assigned: BTreeMap<String, String> = sqlx::query_as(
            "SELECT lower(material_id), material_name
             FROM mini_preparation_material_responsibilities
             WHERE ($2::text IS NULL OR section_id=$2) AND principal_role = 'tayyorlov_masteri' AND principal_ref = $1",
        )
        .bind(owner)
        .bind(crate::db::postgres_preparation::sections::current_section())
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .collect();
        let layers = planned.into_iter()
            .filter(|(id, _)| assigned.contains_key(id))
            .map(|(id, micron)| (id, micron.unwrap_or_default()))
            .collect::<Vec<_>>();
        let mut tx = self.pool.begin().await?;
        if let Some(candidate) = Self::acknowledged_layers(&mut tx, owner, order_id).await? {
            tx.commit().await?;
            return Ok(candidate.layers);
        }
        let allocations = super::order_progress::allocations(&mut tx, owner, &[order_id], None).await?;
        tx.commit().await?;
        let progress = super::order_progress::calculate(
            &layers, length, allocations.get(order_id).map(Vec::as_slice).unwrap_or_default(), None,
        );
        Ok(material_layers(&layers, &assigned, &progress))
    }

    async fn legacy_order_material_layers(
        &self,
        order_id: &str,
    ) -> Result<Vec<LayerInput>, PreparationError> {
        // Products sharing a specification use the same physical film layers.
        let product_specs = sqlx::query_scalar::<_, sqlx::types::Json<Vec<LayerInput>>>(
            "SELECT DISTINCT CASE WHEN layers_json <> '[]'::jsonb THEN layers_json
               ELSE jsonb_build_array(
                 jsonb_build_object('material', first_layer_material, 'micron', first_layer_micron),
                 jsonb_build_object('material', second_layer_material, 'micron', second_layer_micron),
                 jsonb_build_object('material', third_layer_material, 'micron', third_layer_micron)
               ) END AS spec
             FROM mini_order_products WHERE order_id = $1 ORDER BY spec",
        )
        .bind(order_id)
        .fetch_all(&self.pool)
        .await?;
        if !product_specs.is_empty() {
            return Ok(product_specs.into_iter().flat_map(|spec| spec.0).collect());
        }

        let templates = sqlx::query_scalar::<_, sqlx::types::Json<CalculateOrderTemplate>>(
            "SELECT payload_json FROM mini_quick_order_templates
             WHERE btrim(COALESCE(payload_json->>'source_map_id','')) = $1",
        )
        .bind(order_id)
        .fetch_all(&self.pool)
        .await?;
        let mut specs = templates
            .into_iter()
            .map(|template| template.0.effective_layers())
            .filter(|layers| !layers.is_empty());
        let layers = specs.next().unwrap_or_default();
        if specs.all(|other| other == layers) {
            Ok(layers)
        } else {
            Ok(Vec::new())
        }
    }

    pub(crate) async fn fill_order_customer(
        &self,
        map: &mut ProductionMapDefinition,
    ) -> Result<(), PreparationError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        super::order_customers::fill_customers(&mut tx, std::slice::from_mut(map)).await?;
        tx.commit().await?;
        Ok(())
    }
}

pub(super) type VecLayerSpecs = sqlx::types::Json<Vec<Vec<Value>>>;

pub(super) fn planned_layers(
    specs: Vec<Vec<Value>>,
    materials: &[(&str, String)],
) -> Vec<(String, u32)> {
    specs
        .into_iter()
        .flatten()
        .filter_map(|mut raw| {
            // Some older exports wrote the primary thickness as a JSON number.
            if let Some(micron) = raw.get("micron").and_then(Value::as_u64) {
                raw["micron"] = json!(micron.to_string());
            }
            let layer: LayerInput = serde_json::from_value(raw).ok()?;
            let id = layer.planned_material_id();
            let material = if id.is_empty() {
                let name = crate::core::calculate_materials::normalize_key(&layer.planned_material());
                materials.iter().find(|(_, key)| !name.is_empty() && key == &name)
            } else {
                materials.iter().find(|(allowed, _)| id.eq_ignore_ascii_case(allowed))
            }?;
            let micron = layer.planned_micron_text().parse::<u32>().unwrap_or_default();
            Some((material.0.to_owned(), micron))
        })
        .collect()
}

pub(crate) struct OrderChanges {
    pub snapshot: String,
    // None replaces a cold/expired index. Some also contains deleted and newly
    // invisible IDs, which must be retired even when the query returns no row.
    pub changed: Option<BTreeSet<String>>,
    pub catalog: Option<PreparationOrderCatalog>,
    pub numbers: BTreeMap<String, String>,
}

impl PostgresPreparationStore {
    pub(crate) async fn preparation_order_changes(
        &self,
        owner: &str,
        material: Option<&str>,
        previous: Option<&str>,
        legacy_customers: &BTreeMap<String, BTreeSet<String>>,
        marked: bool,
    ) -> Result<OrderChanges, PreparationError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx).await?;
        let (snapshot, retained, dirty): (String, Option<bool>, bool) = sqlx::query_as(
            "SELECT pg_current_snapshot()::text,
             pg_snapshot_xmin($1::text::pg_snapshot) >= mini_preparation_change_floor(),
             EXISTS (SELECT 1 FROM mini_preparation_order_changes
                WHERE writer >= pg_snapshot_xmin($1::text::pg_snapshot)
                AND NOT pg_visible_in_snapshot(writer,$1::text::pg_snapshot))",
        ).bind(previous).fetch_one(&mut *tx).await?;
        let mut changed = None;
        if retained == Some(true) {
            let mut ids = BTreeSet::new();
            let mut reset = false;
            if dirty {
                let changes = sqlx::query_as::<_, (String, Option<String>)>(
                    include_str!("order_changes.sql"),
                ).bind(previous).bind(owner).fetch_all(&mut *tx).await?;
                let mut labels = BTreeSet::new();
                for (kind, id) in changes {
                    match kind.as_str() {
                        "reset" => reset = true,
                        "label" => labels.extend(id),
                        _ => ids.extend(id.filter(|id| id.starts_with("zakaz-"))),
                    }
                }
                if !labels.is_empty() {
                    ids.extend(legacy_customers.iter().filter(|(_, keys)| !keys.is_disjoint(&labels))
                        .map(|(id, _)| id.clone()));
                }
            }
            if !reset {
                changed = Some(ids);
            }
        }
        let mut numbers = BTreeMap::new();
        let catalog = if changed.as_ref().is_some_and(BTreeSet::is_empty) {
            None
        } else {
            let ids = changed.as_ref().map(|ids| ids.iter().map(String::as_str).collect::<Vec<_>>());
            let catalog = Self::order_list_catalog_tx(&mut tx, owner, "", true, material, true,
                Some(Planning { excluding: None, only_ids: ids.as_deref(), marked })).await?;
            #[cfg(test)]
            self.list_calculations.fetch_add(catalog.candidates.len(), std::sync::atomic::Ordering::Relaxed);
            let visible = catalog.candidates.iter().filter(|c| c.allowed)
                .map(|c| c.map.id.as_str()).collect::<Vec<_>>();
            if !visible.is_empty() {
                numbers = sqlx::query_as::<_, (String,String)>(
                    "SELECT order_id, number FROM mini_order_document_numbers WHERE order_id=ANY($1)"
                ).bind(&visible).fetch_all(&mut *tx).await?.into_iter().collect();
            }
            Some(catalog)
        };
        tx.commit().await?;
        Ok(OrderChanges { snapshot, changed, catalog, numbers })
    }
}
