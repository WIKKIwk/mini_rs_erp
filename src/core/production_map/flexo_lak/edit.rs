use super::*;
use crate::core::order_edit::OrderEditError;
use crate::core::production_map::{
    OrderProgressBatch, ProductionMapEdge, ProductionMapNode, chain,
    map_edit::{MapEditFacts, validate_locked_stages},
    wip_route,
};
use std::collections::BTreeSet;

#[derive(serde::Serialize)]
pub struct EditStatus {
    pub partial_count: Option<usize>,
    pub confirmation_token: Option<String>,
    pub enabled: bool,
    pub history_retained: bool,
    pub selected_rolls_only: bool,
    pub blocked_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<crate::core::order_edit::OrderEditSource>,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapEdit {
    pub expected_revision: String,
    pub after_node_id: Option<String>,
}

pub(crate) fn plan_enable(
    previous: &ProductionMapDefinition,
    facts: &MapEditFacts,
    catalog: &[RuntimeApparatusConfiguration],
    handled: &BTreeSet<String>,
) -> Result<(ProductionMapDefinition, Vec<OrderProgressBatch>), OrderEditError> {
    plan_selection(previous, facts, catalog, handled, None, None, None)
}

pub(crate) fn plan_selection(
    previous: &ProductionMapDefinition,
    facts: &MapEditFacts,
    catalog: &[RuntimeApparatusConfiguration],
    handled: &BTreeSet<String>,
    existing_stage: Option<&str>,
    after_node: Option<&str>,
    replaced_stage: Option<&str>,
) -> Result<(ProductionMapDefinition, Vec<OrderProgressBatch>), OrderEditError> {
    let invalid = |reason: &'static str| OrderEditError::Locked(reason);
    let configurations: BTreeMap<_, _> = catalog
        .iter()
        .map(|a| (a.runtime.apparatus_id.clone(), a))
        .collect();
    let Some(flexo) = catalog.iter().find(|a| supports(a)) else {
        return Err(invalid("Flexo apparati faol yoki sozlangan holatda emas"));
    };
    let sources: BTreeSet<_> = previous
        .nodes
        .iter()
        .filter(|node| {
            node.kind == ProductionMapNodeKind::Apparatus
                && !node.flexo_lak
                && if let Some(after) = after_node {
                    chain::stage_node_ids_match_for_map(previous, after, &node.id)
                } else {
                    node.base_apparatus_id()
                        .and_then(|id| configurations.get(&id))
                        .is_some_and(|a| is_metal_print(a))
                }
        })
        .map(|node| node.id.as_str())
        .collect();
    if sources.is_empty() {
        return Err(invalid("Flexo lak ulanadigan bosqich topilmadi"));
    }
    let source_groups: BTreeSet<_> = previous
        .nodes
        .iter()
        .filter(|node| sources.contains(node.id.as_str()))
        .map(|node| {
            if node.alternative_group_id.is_empty() {
                (false, node.id.as_str())
            } else {
                (true, node.alternative_group_id.as_str())
            }
        })
        .collect();
    if source_groups.len() != 1 {
        return Err(invalid("Flexo lakni ulash uchun bitta yo‘nalishni tanlang"));
    }
    let outgoing: Vec<_> = previous
        .edges
        .iter()
        .filter(|edge| sources.contains(edge.from.as_str()))
        .collect();
    let destinations: BTreeSet<_> = outgoing.iter().map(|edge| edge.to.as_str()).collect();
    if destinations.is_empty() || outgoing.iter().any(|edge| !edge.branch.is_empty()) {
        return Err(invalid(
            "Tanlangan bosqichdan keyingi yo‘nalish aniq emas. Mapni tekshiring",
        ));
    }
    if previous.edges.iter().any(|edge| {
        destinations.contains(edge.to.as_str()) && !sources.contains(edge.from.as_str())
    }) {
        return Err(invalid(
            "Keyingi bosqichga boshqa yo‘l ham ulangan. Flexo lakni bu joyga ulab bo‘lmaydi",
        ));
    }
    let mut downstream = BTreeSet::new();
    let mut pending: Vec<_> = destinations.iter().copied().collect();
    while let Some(id) = pending.pop() {
        if downstream.insert(id) {
            pending.extend(
                previous
                    .edges
                    .iter()
                    .filter(|edge| edge.from == id)
                    .map(|edge| edge.to.as_str()),
            );
        }
    }
    if downstream.iter().any(|id| sources.contains(id)) {
        return Err(invalid("Flexo lak uchun yo‘nalish aniq emas"));
    }
    if facts.controls.iter().any(|c| {
        downstream.contains(c.stage_node_id.as_str())
            && (c.state != super::super::OrderControlState::Active || c.early_close.is_some())
    }) {
        return Err(invalid("Keyingi bosqich to‘xtatilgan yoki yopilgan."));
    }
    let locked = facts.locked_nodes(previous, false);
    let producer_ids: BTreeSet<_> = previous
        .nodes
        .iter()
        .filter(|node| sources.contains(node.id.as_str()))
        .flat_map(|node| {
            [node.base_apparatus_id(), node.canonical_apparatus_id()]
                .into_iter()
                .flatten()
        })
        .collect();

    let from_source = |batch: &OrderProgressBatch| {
        if !producer_ids.iter().any(|id| id.as_str() == batch.apparatus) {
            return false;
        }
        let stage = batch.payload_json["stage_node_id"]
            .as_str()
            .unwrap_or_default();
        stage.is_empty() || sources.contains(stage)
    };
    let partial = existing_stage.is_some()
        || downstream.iter().any(|id| locked.contains(*id))
        || facts.batches.iter().any(|b| {
            from_source(b) && (handled.contains(&b.batch_id) || !wip_route::actionable_wip(b))
        });
    let (excluded, unattributed_until) = if partial {
        let mut downstream_apparatuses: BTreeSet<_> = previous
            .nodes
            .iter()
            .filter(|n| downstream.contains(n.id.as_str()))
            .filter_map(ProductionMapNode::canonical_apparatus_id)
            .map(|id| id.to_string())
            .collect();
        if existing_stage.is_some() {
            downstream_apparatuses.insert(APPARATUS_ID.into());
        }
        handled_rolls(facts, &downstream_apparatuses, handled)?
    } else {
        (BTreeSet::new(), None)
    };

    let mut next = previous.clone();
    let mut stage_id = "flexo_lak".to_string();
    let mut index = 1;
    while replaced_stage == Some(stage_id.as_str())
        || next.nodes.iter().any(|node| node.id == stage_id)
    {
        stage_id = format!("flexo_lak_{index}");
        index += 1;
    }
    if let Some(id) = existing_stage {
        stage_id = id.to_owned();
    }
    let last = next
        .nodes
        .iter()
        .filter(|node| sources.contains(node.id.as_str()))
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .expect("printing node");
    let (mut x, y) = (
        last.x
            + if partial || after_node.is_some() {
                350.0
            } else {
                0.0
            },
        last.y + 132.0,
    );
    if after_node.is_some() {
        while next
            .nodes
            .iter()
            .any(|node| (node.x - x).abs() < 330.0 && (node.y - y).abs() < 95.0)
        {
            x += 350.0;
        }
    }
    let first_downstream_y = next
        .nodes
        .iter()
        .filter(|node| downstream.contains(node.id.as_str()))
        .map(|node| node.y)
        .min_by(f64::total_cmp)
        .unwrap_or(y + 164.0);
    let shift = (y + 164.0 - first_downstream_y).max(0.0);
    for node in &mut next.nodes {
        if !partial && after_node.is_none() && downstream.contains(node.id.as_str()) {
            node.y += shift;
        }
    }
    let stage: ProductionMapNode = serde_json::from_value(serde_json::json!({
        "id":stage_id, "kind":"apparatus", "apparatus_id":APPARATUS_ID,
        "title":"Flexo lak", "flexo_lak":true, "x":x, "y":y,
    }))
    .map_err(|_| OrderEditError::Store)?;
    let index = next
        .nodes
        .iter()
        .rposition(|node| sources.contains(node.id.as_str()))
        .unwrap()
        + 1;
    next.nodes.insert(index, stage);
    if !partial {
        next.edges
            .retain(|edge| !sources.contains(edge.from.as_str()));
    }
    // Alternative presses may share one representative edge. Keep exactly
    // those original branches for the partial route.
    let lacquer_inputs: BTreeSet<_> = if partial {
        outgoing.iter().map(|edge| edge.from.as_str()).collect()
    } else {
        sources.clone()
    };
    next.edges
        .extend(lacquer_inputs.iter().map(|id| ProductionMapEdge {
            from: (*id).to_string(),
            to: stage_id.clone(),
            branch: if partial {
                SELECTED_ROLLS.into()
            } else {
                String::new()
            },
        }));
    // Validate all executed nodes and incoming edges before adding only the
    // new lacquer return edges. Existing direct paths and coordinates stay pinned.
    if partial {
        validate_locked_stages(previous, &next, &locked, &facts.controls)?;
    }
    next.edges
        .extend(destinations.iter().map(|id| ProductionMapEdge {
            from: stage_id.clone(),
            to: (*id).to_string(),
            branch: String::new(),
        }));
    let owned = catalog
        .iter()
        .map(|a| (a.runtime.apparatus_id.clone(), Arc::new(a.clone())))
        .collect();
    validate_route(&next, &owned)?;
    let cut_ids = catalog
        .iter()
        .filter(|a| a.runtime.execution_profile.operation == ExecutionOperation::Cut)
        .map(|a| a.runtime.apparatus_id.clone())
        .collect();
    let widths = super::super::automatic::stage_input_widths(&next, &stage_id, &cut_ids);
    if widths.is_empty()
        || widths.iter().any(|width| {
            !width.is_finite()
                || *width <= 0.0
                || !super::super::pechat::apparatus_profile_can_handle_order(
                    flexo,
                    None,
                    Some(*width),
                )
        })
    {
        return Err(invalid(
            "Rulon eni Flexo apparatiga mos kelmaydi yoki aniqlanmagan",
        ));
    }
    super::super::compile_map(&next)?;
    let successors = super::super::chain::next_work_stages_for_node(&next, &stage_id);
    if partial
        && (successors.is_empty()
            || successors.iter().all(|s| {
                s.apparatus_id
                    .as_ref()
                    .and_then(|a| facts.queue_states.get(a))
                    .is_some_and(|state| state == "completed")
            }))
    {
        return Err(invalid(
            "Keyingi apparat yopilgan yoki aniqlanmagan. Flexo lakdan chiqqan rulonni unga yuborib bo‘lmaydi.",
        ));
    }
    if successors.iter().skip(1).any(|stage| {
        !super::super::chain::stage_node_ids_match_for_map(
            &next,
            &successors[0].node_id,
            &stage.node_id,
        )
    }) {
        return Err(invalid(
            "Flexo lakdan keyingi yo‘nalish bir nechta mustaqil bosqichga ajraladi. Mapni tekshiring",
        ));
    }
    if !partial {
        validate_locked_stages(previous, &next, &locked, &facts.controls)?;
    }

    let mut rerouted = Vec::new();
    for batch in &facts.batches {
        if !from_source(batch) || !batch.action.records_progress_output() {
            continue;
        }
        if partial
            && (batch.next_apparatus == APPARATUS_ID
                || excluded.contains(&batch.batch_id)
                || !wip_route::actionable_wip(batch)
                || unattributed_until.is_some_and(|t| batch.completed_at_unix <= t)
                || batch.is_layer_remainder()
                || batch
                    .payload_json
                    .get("layer_remainder_operation_id")
                    .is_some()
                || batch.current_apparatus != batch.apparatus
                || batch.qr_payload.trim().is_empty()
                || !batch.produced_qty.is_finite()
                || batch.produced_qty <= 0.0
                || batch.payload_json.get("wip_route_binding").is_some())
        {
            continue;
        }
        if !wip_route::actionable_wip(batch) {
            return Err(invalid(
                "Rulon allaqachon olingan yoki ishlatilgan. Flexo lakni qo‘shib bo‘lmaydi",
            ));
        }
        let mut updated = batch.clone();
        let source = if let Ok(route) = wip_route::resolve_wip_input_route(previous, batch) {
            route.source_stage_node_id
        } else if partial {
            continue;
        } else if batch.next_apparatus.is_empty()
            && batch.payload_json["next_stage_node_id"]
                .as_str()
                .unwrap_or("")
                .is_empty()
            && successors.is_empty()
            && batch.payload_json.get("wip_route_binding").is_none()
        {
            batch.payload_json["stage_node_id"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        } else {
            return Err(invalid(
                "Rulonning avvalgi yo‘nalishi aniqlanmadi. QR tarixini tekshiring",
            ));
        };
        if !sources.contains(source.as_str()) {
            return Err(invalid("Rulonning qaysi bosqichdan chiqqani aniqlanmadi"));
        }
        let original_route = wip_route::resolve_wip_input_route(previous, batch).ok();
        updated.payload_json["flexo_lak_return_route"] = serde_json::json!({
            "stage": original_route.as_ref().map(|route| route.stage_node_id.as_str()).unwrap_or(""),
            "apparatus": batch.next_apparatus,
            "binding": batch.payload_json.get("wip_route_binding"),
        });
        updated.next_apparatus = APPARATUS_ID.into();
        updated.payload_json["stage_node_id"] = serde_json::json!(source);
        updated.payload_json["next_stage_node_id"] = serde_json::json!(stage_id);
        if let Some(payload) = updated.payload_json.as_object_mut() {
            payload.remove("wip_route_binding");
        }
        wip_route::resolve_wip_input_route(&next, &updated)?;
        rerouted.push(updated);
    }
    if partial && rerouted.is_empty() {
        return Err(invalid(
            "Keyingi bosqich uchun hali ishga olinmagan, Flexo lakka yuborish mumkin bo‘lgan rulon qolmagan.",
        ));
    }
    let selected_ids: BTreeSet<_> = rerouted.iter().map(|batch| &batch.batch_id).collect();
    let retained: Vec<_> = facts
        .batches
        .iter()
        .filter(|batch| !selected_ids.contains(&batch.batch_id))
        .cloned()
        .collect();
    wip_route::validate_map_wip_routes(previous, &next, &retained)?;
    Ok((next, rerouted))
}

pub(super) fn handled_rolls(
    facts: &MapEditFacts,
    downstream_apparatuses: &BTreeSet<String>,
    handled: &BTreeSet<String>,
) -> Result<(BTreeSet<String>, Option<i64>), OrderEditError> {
    let mut excluded = handled.clone();
    let mut unattributed_until = None;
    // A returned/spliced roll can be waiting again while its original input
    // remains part of an execution. Keep that history on the direct route.
    for session in &facts.sessions {
        if !downstream_apparatuses.contains(&session.apparatus) {
            continue;
        }
        let links = super::super::order_run_input_links_from_payload(&session.payload_json)
            .map_err(|_| OrderEditError::Locked("Apparatga olingan rulonlar tarixi aniqlanmadi"))?;
        let current = session.payload_json["input_progress_batch_id"]
            .as_str()
            .unwrap_or("");
        if links.is_empty() && current.is_empty() {
            let at = session.updated_at_unix.max(session.started_at_unix);
            let cutoff = if at > 0 { at } else { i64::MAX };
            unattributed_until = Some(unattributed_until.unwrap_or(0).max(cutoff));
        }
        excluded.insert(current.to_owned());
        excluded.extend(links.into_iter().map(|l| l.input_batch_id));
    }
    for child in &facts.batches {
        excluded.insert(child.parent_batch_id.clone());
        for link in super::super::progress_batch_input_links_from_payload(&child.payload_json)
            .map_err(|_| OrderEditError::Locked("Rulonning kelib chiqish tarixi aniqlanmadi"))?
        {
            excluded.insert(link.input_batch_id);
        }
        if let Some(ids) = child.payload_json["source_input_batch_ids"].as_array() {
            excluded.extend(ids.iter().filter_map(|id| id.as_str()).map(str::to_owned));
        }
    }
    Ok((excluded, unattributed_until))
}
