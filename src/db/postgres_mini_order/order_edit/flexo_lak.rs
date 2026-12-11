use super::*;
use crate::core::apparatus_standard::RuntimeApparatusConfiguration;
use crate::core::production_map::automatic::{OrderProductionOptions, PrintMethod};
use crate::core::production_map::flexo_lak::{
    APPARATUS_ID, EditStatus, MapEdit, history_retained, plan_disable, plan_enable, plan_reenable,
    plan_selection, selected_roll_stage,
};
use crate::db::postgres_production_map as maps_db;

pub(in crate::db::postgres_mini_order) async fn edit_flexo_lak(
    pool: &PgPool,
    id: &str,
    catalog: &[RuntimeApparatusConfiguration],
    enabled: bool,
    confirmation_token: Option<&str>,
    actor: Option<&QueueActionActor>,
    edit: Option<&MapEdit>,
) -> Result<EditStatus, Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET LOCAL lock_timeout = '5s'")
        .execute(&mut *tx)
        .await?;
    maps_db::lock_flexo_lak_edit_tx(&mut tx, id, APPARATUS_ID).await?;
    let current = load_source(&mut tx, id).await?;
    let placement = edit.and_then(|edit| edit.after_node_id.as_deref());
    if let Some(edit) = edit {
        if crate::core::production_map::wip_route::production_map_fingerprint(&current.map)
            != edit.expected_revision
        {
            return Err(Error::Conflict);
        }
        if enabled != placement.is_some() {
            return Err(Error::Locked("Flexo lak ulanadigan bosqichni tanlang"));
        }
    }
    let retained = history_retained(&current.map);
    let was_enabled = current.map.nodes.iter().any(|node| node.flexo_lak) && !retained;
    if was_enabled == enabled && placement.is_none() {
        let partial_count = if enabled && selected_roll_stage(&current.map).is_some() {
            sqlx::query_scalar::<_, i32>(
                "SELECT jsonb_array_length(entry->'roll_ids')
                FROM mini_orders, jsonb_array_elements(calculation_edit_log) WITH ORDINALITY log(entry, n)
                WHERE id=$1 AND entry->>'change'='flexo_lak_selected_rolls' ORDER BY n DESC LIMIT 1",
            )
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?.map(|count| count as usize)
        } else {
            None
        };
        return Ok(EditStatus {
            partial_count,
            confirmation_token: None,
            enabled,
            history_retained: retained,
            selected_rolls_only: enabled && selected_roll_stage(&current.map).is_some(),
            blocked_reason: None,
            source: actor.map(|_| current),
        });
    }
    let mut template = current.template.clone();
    let options = template
        .production_options
        .get_or_insert_with(|| OrderProductionOptions {
            print_method: if template.status.trim().eq_ignore_ascii_case("flexo") {
                PrintMethod::Flexo
            } else {
                PrintMethod::Metal
            },
            cold_glue: false,
            flexo_lak: false,
            diameter_mm: None,
        });
    let (lifecycle, queue_position, has_opening_wip, held) = sqlx::query_as::<_, (String, String, bool, bool)>(
        "SELECT lifecycle_status, updated_at::text,
            EXISTS (SELECT 1 FROM mini_opening_wip_intakes WHERE order_id = $1),
            EXISTS (SELECT 1 FROM mini_order_control_states WHERE order_id = $1 AND (state <> 'active' OR early_close IS NOT NULL))
         FROM mini_production_maps WHERE id = $1 FOR UPDATE",
    ).bind(id).fetch_one(&mut *tx).await?;
    let mut before_placement = None;
    let plan = if options.print_method != PrintMethod::Metal {
        Err(Error::Locked(
            "Flexo lak faqat Temir bosmali buyurtmaga qo‘shiladi",
        ))
    } else if has_opening_wip {
        Err(Error::Locked(
            "Buyurtmada boshlang‘ich rulonlar bor. Ularning yo‘nalishini o‘zgartirishdan oldin tekshirish kerak",
        ))
    } else if held || !matches!(lifecycle.as_str(), "released" | "in_progress") {
        Err(Error::Locked(
            "Buyurtma faol holatda emas. Flexo lakni o‘zgartirib bo‘lmaydi",
        ))
    } else {
        let mut facts = maps_db::flexo_lak_edit_facts(&mut tx, id).await?;
        let handled = sqlx::query_scalar::<_, String>(
            "SELECT batch_id FROM mini_scanned_wip_inputs WHERE order_id=$1 AND source_kind='progress_batch'
             UNION SELECT input.id FROM (
                 SELECT canonical_apparatus_id, payload_json FROM mini_queue_action_events WHERE order_id=$1
                 UNION ALL SELECT canonical_apparatus_id, payload_json FROM mini_order_progress_events WHERE order_id=$1
             ) history CROSS JOIN LATERAL (VALUES
                 (payload_json->>'input_progress_batch_id'),
                 (payload_json->>'input_batch_id'),
                 (payload_json->>'merge_from_input_batch_id'),
                 (payload_json->>'merge_to_input_batch_id'),
                 (payload_json #>> '{wip_input_expected_batch,batch_id}')
             ) input(id)
             JOIN mini_progress_batches output ON output.batch_id=input.id AND output.order_id=$1
                 AND output.canonical_apparatus_id <> history.canonical_apparatus_id
             UNION SELECT b.batch_id FROM mini_progress_batches b WHERE b.order_id=$1 AND (
               EXISTS (SELECT 1 FROM mini_paddon_items p WHERE p.progress_batch_id=b.batch_id)
               OR EXISTS (SELECT 1 FROM mini_finished_goods_stock s WHERE s.order_id=b.order_id
                          AND (s.id='finished:' || b.batch_id OR s.payload_json->>'batch_id'=b.batch_id)))"
        ).bind(id).fetch_all(&mut *tx).await?.into_iter().collect();
        let original_edges = if (!enabled || was_enabled && placement.is_some())
            && selected_roll_stage(&current.map).is_none()
        {
            sqlx::query_scalar::<_, Option<sqlx::types::Json<Vec<crate::core::production_map::ProductionMapEdge>>>>(
                    "SELECT entry->'direct_edges' FROM mini_orders,
                     jsonb_array_elements(calculation_edit_log) WITH ORDINALITY log(entry, n)
                     WHERE id=$1 AND entry->>'change' IN ('flexo_lak_enabled','flexo_lak_selected_rolls','flexo_lak_disabled')
                     ORDER BY n DESC LIMIT 1",
                ).bind(id).fetch_optional(&mut *tx).await?.flatten().map(|edges| edges.0)
        } else {
            None
        };
        if !enabled {
            plan_disable(
                &current.map,
                &facts,
                catalog,
                &handled,
                original_edges.as_deref(),
            )
        } else if let Some(after) = placement {
            place_on_map(
                &current.map,
                &mut facts,
                catalog,
                &handled,
                after,
                original_edges.as_deref(),
                &mut before_placement,
            )
        } else if retained {
            plan_reenable(&current.map, &facts, catalog, &handled)
        } else {
            plan_enable(&current.map, &facts, catalog, &handled)
        }
    };
    let mut status = EditStatus {
        enabled: was_enabled,
        history_retained: retained,
        selected_rolls_only: false,
        blocked_reason: None,
        source: None,
        partial_count: None,
        confirmation_token: None,
    };
    let (map, batches) = match plan {
        Ok(plan) => plan,
        Err(e) if actor.is_none() => {
            status.blocked_reason = Some(e.to_string());
            return Ok(status);
        }
        Err(e) => return Err(e),
    };
    let partial = selected_roll_stage(&map).is_some();
    status.history_retained = history_retained(&map);
    status.selected_rolls_only = enabled && partial;
    if edit.is_some() || partial || !enabled {
        status.partial_count = Some(batches.len());
        let token = crate::core::production_map::flexo_lak::selection_token(
            &current.map,
            current.revision,
            &batches,
        );
        let token = if edit.is_some() {
            format!(
                "map:{}:{token}",
                crate::core::production_map::wip_route::production_map_fingerprint(&map)
            )
        } else if enabled {
            token
        } else {
            format!("disable:{}:{token}", status.history_retained)
        };
        // Return the fresh preview on the first attempt or a stale confirmation.
        // Neither path writes anything, even if the new count is identical.
        if confirmation_token != Some(&token) || actor.is_none() {
            status.confirmation_token = Some(token);
            return Ok(status);
        }
    } else if confirmation_token.is_some() {
        return Err(Error::Conflict);
    }
    let Some(actor) = actor else {
        return Ok(status);
    };
    options.flexo_lak = enabled;
    crate::core::production_map::flexo_lak::validate_edited_template_route(&map, &template)?;

    // The order lock serializes roll claims and output writes. Route changes
    // touch waiting rows only, and the saved map and queue commit with them.
    maps_db::save_flexo_lak_batches_tx(&mut tx, &batches).await?;
    maps_db::save_flexo_lak_map_tx(&mut tx, &map, &batches).await?;
    sqlx::query("UPDATE mini_production_maps SET updated_at = $2::text::timestamptz WHERE id = $1")
        .bind(id)
        .bind(queue_position)
        .execute(&mut *tx)
        .await?;
    let payload = serde_json::to_value(&template).map_err(|_| Error::Store)?;
    let mut audit = serde_json::json!({
        "actor": actor, "before": current.template, "after": template,
        "revision": current.revision + 1, "change": "flexo_lak_enabled",
    });
    if enabled && !partial {
        let before = before_placement.as_ref().unwrap_or(&current.map);
        let printers = map
            .edges
            .iter()
            .filter(|e| map.nodes.iter().any(|n| n.flexo_lak && n.id == e.to))
            .map(|e| &e.from)
            .collect::<BTreeSet<_>>();
        audit["direct_edges"] = serde_json::json!(
            before
                .edges
                .iter()
                .filter(|e| printers.contains(&e.from))
                .collect::<Vec<_>>()
        );
    }
    if partial || !enabled {
        audit["change"] = serde_json::json!(if enabled {
            "flexo_lak_selected_rolls"
        } else {
            "flexo_lak_disabled"
        });
        audit["roll_ids"] =
            serde_json::json!(batches.iter().map(|b| &b.batch_id).collect::<Vec<_>>());
    }
    sqlx::query("UPDATE mini_orders SET calculation_json = $2, calculation_revision = calculation_revision + 1,
        calculation_edit_log = calculation_edit_log || jsonb_build_array($3::jsonb || jsonb_build_object('at', now())) WHERE id = $1")
        .bind(id).bind(payload).bind(audit).execute(&mut *tx).await?;
    if enabled && !was_enabled && !retained {
        append_to_flexo_queue(&mut tx, id).await?;
    } else if !enabled && !status.history_retained {
        let remaining = sqlx::query_scalar::<_, sqlx::types::Json<Vec<String>>>(
            "SELECT order_ids - $2::text FROM mini_queue_sequences
             WHERE canonical_apparatus_id=$1 AND order_ids ? $2",
        )
        .bind(APPARATUS_ID)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(sequence) = remaining {
            maps_db::save_flexo_lak_sequence_tx(&mut tx, APPARATUS_ID, &sequence.0).await?;
        }
        sqlx::query("DELETE FROM mini_queue_states WHERE canonical_apparatus_id=$1 AND order_id=$2 AND state='pending'")
            .bind(APPARATUS_ID).bind(id).execute(&mut *tx).await?;
    }
    let source = load_source(&mut tx, id).await?;
    tx.commit().await?;
    Ok(EditStatus {
        enabled,
        blocked_reason: None,
        source: Some(source),
        ..status
    })
}

fn place_on_map(
    current: &ProductionMapDefinition,
    facts: &mut crate::core::production_map::map_edit::MapEditFacts,
    catalog: &[RuntimeApparatusConfiguration],
    handled: &BTreeSet<String>,
    after: &str,
    original_edges: Option<&[crate::core::production_map::ProductionMapEdge]>,
    before_placement: &mut Option<ProductionMapDefinition>,
) -> Result<
    (
        ProductionMapDefinition,
        Vec<crate::core::production_map::OrderProgressBatch>,
    ),
    Error,
> {
    let Some(lak) = current.nodes.iter().find(|node| node.flexo_lak) else {
        return plan_selection(current, facts, catalog, handled, None, Some(after), None);
    };
    let same_position = current.edges.iter().any(|edge| {
        edge.to == lak.id
            && crate::core::production_map::chain::stage_node_ids_match_for_map(
                current, &edge.from, after,
            )
    });
    if same_position {
        return if history_retained(current) {
            plan_reenable(current, facts, catalog, handled)
        } else {
            Err(Error::Locked("Flexo lak shu joyda ulangan"))
        };
    }
    if history_retained(current) {
        return Err(Error::Locked(
            "Ishlangan Flexo lak bosqichining joyini o‘zgartirib bo‘lmaydi",
        ));
    }
    let (direct, restored) = plan_disable(current, facts, catalog, handled, original_edges)?;
    if history_retained(&direct) {
        return Err(Error::Locked(
            "Ishlangan Flexo lak bosqichining joyini o‘zgartirib bo‘lmaydi",
        ));
    }
    let mut changed: BTreeMap<_, _> = restored
        .into_iter()
        .map(|b| (b.batch_id.clone(), b))
        .collect();
    for batch in &mut facts.batches {
        if let Some(restored) = changed.get(&batch.batch_id) {
            *batch = restored.clone();
        }
    }
    let (next, routed) = plan_selection(
        &direct,
        facts,
        catalog,
        handled,
        None,
        Some(after),
        Some(&lak.id),
    )?;
    *before_placement = Some(direct);
    changed.extend(routed.into_iter().map(|b| (b.batch_id.clone(), b)));
    Ok((next, changed.into_values().collect()))
}

async fn append_to_flexo_queue(tx: &mut Transaction<'_, Postgres>, id: &str) -> Result<(), Error> {
    let maps = sqlx::query_scalar::<_, sqlx::types::Json<ProductionMapDefinition>>(
        "SELECT m.map_json FROM mini_production_maps m
         WHERE EXISTS (SELECT 1 FROM mini_production_map_nodes n
            WHERE n.map_id = m.id AND n.canonical_apparatus_id = $1)
         ORDER BY m.updated_at DESC, m.id",
    )
    .bind(APPARATUS_ID)
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .map(|map| map.0)
    .collect::<Vec<_>>();
    let stored = sqlx::query_scalar::<_, sqlx::types::Json<Vec<String>>>(
        "SELECT order_ids FROM mini_queue_sequences WHERE canonical_apparatus_id = $1",
    )
    .bind(APPARATUS_ID)
    .fetch_optional(&mut **tx)
    .await?;
    let mut stored = BTreeMap::from([(
        APPARATUS_ID.into(),
        stored.map(|ids| ids.0).unwrap_or_default(),
    )]);
    let existing = ProductionMapService::effective_apparatus_sequences_for_maps(
        &maps,
        &stored,
        &BTreeSet::new(),
    )
    .remove(APPARATUS_ID)
    .unwrap_or_default();
    let sequence = stored.get_mut(APPARATUS_ID).expect("Flexo sequence");
    for order in existing {
        if !sequence.contains(&order) {
            sequence.push(order);
        }
    }
    sequence.retain(|order| order != id);
    sequence.push(id.into());
    maps_db::save_flexo_lak_sequence_tx(tx, APPARATUS_ID, sequence).await?;
    Ok(())
}
