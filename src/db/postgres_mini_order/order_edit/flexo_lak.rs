use super::*;
use crate::core::apparatus_standard::RuntimeApparatusConfiguration;
use crate::core::production_map::automatic::{OrderProductionOptions, PrintMethod};
use crate::core::production_map::flexo_lak::{APPARATUS_ID, EditStatus, plan_enable};
use crate::db::postgres_production_map as maps_db;

pub(in crate::db::postgres_mini_order) async fn edit_flexo_lak(
    pool: &PgPool,
    id: &str,
    catalog: &[RuntimeApparatusConfiguration],
    actor: Option<&QueueActionActor>,
) -> Result<EditStatus, Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET LOCAL lock_timeout = '5s'")
        .execute(&mut *tx)
        .await?;
    maps_db::lock_flexo_lak_edit_tx(&mut tx, id, APPARATUS_ID).await?;
    let current = load_source(&mut tx, id).await?;
    if current.map.nodes.iter().any(|node| node.flexo_lak) {
        return Ok(EditStatus {
            enabled: true,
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
            EXISTS (SELECT 1 FROM mini_order_control_states WHERE order_id = $1 AND state <> 'active')
         FROM mini_production_maps WHERE id = $1 FOR UPDATE",
    ).bind(id).fetch_one(&mut *tx).await?;
    let plan = if options.print_method != PrintMethod::Metal {
        Err(Error::Locked(
            "Flexo lak faqat Temir bosmali buyurtmaga qo‘shiladi",
        ))
    } else if has_opening_wip {
        Err(Error::Locked(
            "Buyurtmada boshlang‘ich rulonlar bor. Ularning yo‘nalishini o‘zgartirishdan oldin tekshirish kerak",
        ))
    } else {
        let facts = maps_db::flexo_lak_edit_facts(&mut tx, id).await?;
        plan_enable(&current.map, &facts, catalog).and_then(|plan| {
            if held || !matches!(lifecycle.as_str(), "released" | "in_progress") {
                return Err(Error::Locked(
                    "Buyurtma faol holatda emas. Flexo lakni qo‘shib bo‘lmaydi",
                ));
            }
            Ok(plan)
        })
    };

    let Some(actor) = actor else {
        return Ok(EditStatus {
            enabled: false,
            blocked_reason: plan.err().map(|e| e.to_string()),
            source: None,
        });
    };
    let (map, batches) = plan?;
    options.flexo_lak = true;
    crate::core::production_map::flexo_lak::validate_template_route(&map, &template)?;

    // The order lock serializes roll claims and output writes. Route changes
    // touch waiting rows only, and the saved map and queue commit with them.
    maps_db::save_flexo_lak_batches_tx(&mut tx, &batches).await?;
    maps_db::save_edited_map_tx(&mut tx, &map).await?;
    sqlx::query("UPDATE mini_production_maps SET updated_at = $2::text::timestamptz WHERE id = $1")
        .bind(id)
        .bind(queue_position)
        .execute(&mut *tx)
        .await?;
    let payload = serde_json::to_value(&template).map_err(|_| Error::Store)?;
    let audit = serde_json::json!({
        "actor": actor, "before": current.template, "after": template,
        "revision": current.revision + 1, "change": "flexo_lak_enabled",
    });
    sqlx::query("UPDATE mini_orders SET calculation_json = $2, calculation_revision = calculation_revision + 1,
        calculation_edit_log = calculation_edit_log || jsonb_build_array($3::jsonb || jsonb_build_object('at', now())) WHERE id = $1")
        .bind(id).bind(payload).bind(audit).execute(&mut *tx).await?;
    append_to_flexo_queue(&mut tx, id).await?;
    let source = load_source(&mut tx, id).await?;
    tx.commit().await?;
    Ok(EditStatus {
        enabled: true,
        blocked_reason: None,
        source: Some(source),
    })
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
