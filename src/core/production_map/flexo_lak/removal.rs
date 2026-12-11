use super::*;
use crate::core::order_edit::OrderEditError;
use crate::core::production_map::{
    OrderProgressBatch, ProductionMapEdge, chain, map_edit::MapEditFacts, wip_route,
};
use std::collections::BTreeSet;

type Plan = (ProductionMapDefinition, Vec<OrderProgressBatch>);

const UNKNOWN_ROUTE: OrderEditError =
    OrderEditError::Locked("Rulonning avvalgi yo‘nalishi aniq emas. Flexo lak o‘zgartirilmadi.");

pub(crate) fn direct_map(map: &ProductionMapDefinition, stage: &str) -> ProductionMapDefinition {
    let mut direct = map.clone();
    direct.nodes.retain(|node| node.id != stage);
    direct
        .edges
        .retain(|edge| edge.from != stage && edge.to != stage);
    if selected_roll_stage(map).is_none() {
        for input in map.edges.iter().filter(|edge| edge.to == stage) {
            for output in map.edges.iter().filter(|edge| edge.from == stage) {
                direct.edges.push(ProductionMapEdge {
                    from: input.from.clone(),
                    to: output.to.clone(),
                    branch: output.branch.clone(),
                });
            }
        }
    }
    direct
}

pub(crate) fn retained_map(
    map: &ProductionMapDefinition,
    stage: &str,
    direct: ProductionMapDefinition,
) -> ProductionMapDefinition {
    let mut next = map.clone();
    for edge in direct.edges {
        if !next.edges.contains(&edge) {
            next.edges.push(edge);
        }
    }
    for edge in &mut next.edges {
        if edge.to == stage {
            edge.branch = RETAINED_ROLLS.into();
        }
    }
    next
}

fn restore_roll(
    direct: &ProductionMapDefinition,
    batch: &OrderProgressBatch,
    source: &str,
    facts: &MapEditFacts,
) -> Result<OrderProgressBatch, OrderEditError> {
    let mut roll = batch.clone();
    let successors = chain::next_work_stages_for_node(direct, source);
    let saved = roll
        .payload_json
        .as_object_mut()
        .ok_or(UNKNOWN_ROUTE)?
        .remove("flexo_lak_return_route");
    let (stage, apparatus) = if let Some(route) = saved {
        if !route["binding"].is_null() {
            roll.payload_json["wip_route_binding"] = route["binding"].clone();
        }
        (
            route["stage"].as_str().ok_or(UNKNOWN_ROUTE)?.to_owned(),
            route["apparatus"].as_str().ok_or(UNKNOWN_ROUTE)?.to_owned(),
        )
    } else {
        // Before route snapshots existed, only a single physical destination
        // (or a terminal print) proves where this QR can safely go.
        match successors.as_slice() {
            [] => (String::new(), String::new()),
            [target]
                if direct
                    .nodes
                    .iter()
                    .find(|n| n.id == target.node_id)
                    .is_some_and(|n| {
                        n.alternative_group_id.is_empty()
                            || direct
                                .nodes
                                .iter()
                                .filter(|peer| peer.alternative_group_id == n.alternative_group_id)
                                .count()
                                == 1
                    }) =>
            {
                (
                    target.node_id.clone(),
                    target.apparatus_id.clone().ok_or(UNKNOWN_ROUTE)?,
                )
            }
            _ => return Err(UNKNOWN_ROUTE),
        }
    };
    roll.payload_json["stage_node_id"] = serde_json::json!(source);
    roll.payload_json["next_stage_node_id"] = serde_json::json!(stage);
    roll.next_apparatus = apparatus;
    if stage.is_empty() {
        if !successors.is_empty() || !roll.next_apparatus.is_empty() {
            return Err(UNKNOWN_ROUTE);
        }
    } else {
        let route = wip_route::resolve_wip_input_route(direct, &roll).map_err(|_| UNKNOWN_ROUTE)?;
        if route.stage_node_id != stage {
            return Err(UNKNOWN_ROUTE);
        }
        let target = chain::linear_work_stages(direct)
            .into_iter()
            .find(|s| s.node_id == stage)
            .and_then(|s| s.apparatus_id)
            .ok_or(UNKNOWN_ROUTE)?;
        if !roll.next_apparatus.is_empty()
            && !route.consumer_apparatus_ids.contains(&roll.next_apparatus)
        {
            return Err(UNKNOWN_ROUTE);
        }
        if route
            .consumer_apparatus_ids
            .iter()
            .all(|id| facts.queue_states.get(id).is_some_and(|s| s == "completed"))
        {
            return Err(OrderEditError::Locked(
                "Rulon qaytadigan keyingi apparatda buyurtma yopilgan.",
            ));
        }
        if roll.next_apparatus.is_empty() {
            roll.next_apparatus = target;
        }
    }
    Ok(roll)
}

pub(crate) fn plan_disable(
    map: &ProductionMapDefinition,
    facts: &MapEditFacts,
    catalog: &[RuntimeApparatusConfiguration],
    handled: &BTreeSet<String>,
    original_edges: Option<&[ProductionMapEdge]>,
) -> Result<Plan, OrderEditError> {
    let stage = &map
        .nodes
        .iter()
        .find(|node| node.flexo_lak)
        .ok_or(UNKNOWN_ROUTE)?
        .id;
    let mut direct = direct_map(map, stage);
    if let Some(original) = original_edges {
        let printers = map
            .edges
            .iter()
            .filter(|e| &e.to == stage)
            .map(|e| &e.from)
            .collect::<BTreeSet<_>>();
        let destinations = map
            .edges
            .iter()
            .filter(|e| &e.from == stage)
            .map(|e| &e.to)
            .collect::<BTreeSet<_>>();
        if original.is_empty()
            || original
                .iter()
                .any(|e| !printers.contains(&e.from) || !e.branch.is_empty())
            || original.iter().map(|e| &e.to).collect::<BTreeSet<_>>() != destinations
        {
            return Err(UNKNOWN_ROUTE);
        }
        direct.edges.retain(|e| !printers.contains(&e.from));
        direct.edges.extend_from_slice(original);
    }
    let mut history = facts.locked_nodes(map, false).contains(stage);
    let (excluded, unknown_until) =
        edit::handled_rolls(facts, &BTreeSet::from([APPARATUS_ID.into()]), handled)?;
    let full = selected_roll_stage(map).is_none();
    let sources: Vec<_> = map
        .edges
        .iter()
        .filter(|e| &e.to == stage)
        .map(|edge| edge.from.as_str())
        .collect();
    let mut rerouted = Vec::new();
    let mut retained = Vec::new();
    for batch in &facts.batches {
        let route = wip_route::resolve_wip_input_route(map, batch);
        let aimed = (full
            && batch.action.records_progress_output()
            && map.nodes.iter().any(|node| {
                node.canonical_apparatus_id()
                    .is_some_and(|id| id.as_str() == batch.apparatus)
                    && batch.payload_json["stage_node_id"]
                        .as_str()
                        .is_none_or(|id| id == node.id)
                    && sources
                        .iter()
                        .any(|source| chain::stage_node_ids_match_for_map(map, source, &node.id))
            }))
            || batch.next_apparatus == APPARATUS_ID
            || batch.payload_json["next_stage_node_id"].as_str() == Some(stage)
            || route.as_ref().is_ok_and(|r| &r.stage_node_id == stage);
        if aimed {
            if wip_route::actionable_wip(batch)
                && !excluded.contains(&batch.batch_id)
                && !unknown_until.is_some_and(|t| batch.completed_at_unix <= t)
                && batch.current_apparatus == batch.apparatus
                && !batch.is_layer_remainder()
                && batch
                    .payload_json
                    .get("layer_remainder_operation_id")
                    .is_none()
                && batch.payload_json.get("wip_route_binding").is_none()
            {
                let route = route.map_err(|_| UNKNOWN_ROUTE)?;
                if &route.stage_node_id != stage {
                    return Err(UNKNOWN_ROUTE);
                }
                rerouted.push(restore_roll(
                    &direct,
                    batch,
                    &route.source_stage_node_id,
                    facts,
                )?);
                continue;
            }
            if (wip_route::actionable_wip(batch)
                || batch.wip_status == super::super::OrderProgressBatchWipStatus::InUse)
                && !route.is_ok_and(|r| &r.stage_node_id == stage)
            {
                return Err(UNKNOWN_ROUTE);
            }
            history = true;
        }
        retained.push(batch.clone());
    }
    let next = if history {
        retained_map(map, stage, direct)
    } else {
        direct
    };
    validate_route(
        &next,
        &catalog
            .iter()
            .map(|a| (a.runtime.apparatus_id.clone(), Arc::new(a.clone())))
            .collect(),
    )?;
    super::super::compile_map(&next)?;
    wip_route::validate_map_wip_routes(map, &next, &retained)?;
    Ok((next, rerouted))
}

pub(crate) fn plan_reenable(
    map: &ProductionMapDefinition,
    facts: &MapEditFacts,
    catalog: &[RuntimeApparatusConfiguration],
    handled: &BTreeSet<String>,
) -> Result<Plan, OrderEditError> {
    let stage = selected_roll_stage(map).ok_or(UNKNOWN_ROUTE)?;
    if facts
        .queue_states
        .get(APPARATUS_ID)
        .is_some_and(|state| state == "completed")
    {
        return Err(OrderEditError::Locked(
            "Flexo apparatida buyurtma allaqachon yopilgan.",
        ));
    }
    let (_, rolls) = edit::plan_selection(
        &direct_map(map, stage),
        facts,
        catalog,
        handled,
        Some(stage),
        map.edges
            .iter()
            .find(|edge| edge.to == stage)
            .map(|edge| edge.from.as_str()),
        None,
    )?;
    let mut next = map.clone();
    for edge in &mut next.edges {
        if edge.to == stage {
            edge.branch = SELECTED_ROLLS.into();
        }
    }
    for batch in &rolls {
        wip_route::resolve_wip_input_route(&next, batch)?;
    }
    Ok((next, rolls))
}
