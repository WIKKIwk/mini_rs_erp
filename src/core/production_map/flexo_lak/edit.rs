use super::*;
use crate::core::order_edit::OrderEditError;
use crate::core::production_map::{
    OrderProgressBatch, ProductionMapEdge, ProductionMapNode,
    map_edit::{MapEditFacts, validate_locked_stages},
    wip_route,
};
use std::collections::BTreeSet;

#[derive(serde::Serialize)]
pub struct EditStatus {
    pub enabled: bool,
    pub blocked_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<crate::core::order_edit::OrderEditSource>,
}

pub(crate) fn plan_enable(
    previous: &ProductionMapDefinition,
    facts: &MapEditFacts,
    catalog: &[RuntimeApparatusConfiguration],
) -> Result<(ProductionMapDefinition, Vec<OrderProgressBatch>), OrderEditError> {
    let invalid = |reason: &'static str| OrderEditError::Locked(reason);
    let configurations: BTreeMap<_, _> = catalog
        .iter()
        .map(|a| (a.runtime.apparatus_id.clone(), a))
        .collect();
    let Some(flexo) = catalog.iter().find(|a| supports(a)) else {
        return Err(invalid("Flexo apparati faol yoki sozlangan holatda emas"));
    };
    if !previous.width_mm.is_some_and(|width| {
        width.is_finite()
            && width > 0.0
            && super::super::pechat::apparatus_profile_can_handle_order(flexo, None, Some(width))
    }) {
        return Err(invalid(
            "Bosma rulonining eni Flexo apparatiga mos kelmaydi yoki aniqlanmagan",
        ));
    }
    let printers: BTreeSet<_> = previous
        .nodes
        .iter()
        .filter(|node| {
            node.kind == ProductionMapNodeKind::Apparatus
                && node
                    .base_apparatus_id()
                    .and_then(|id| configurations.get(&id))
                    .is_some_and(|a| {
                        a.runtime.execution_profile.operation == ExecutionOperation::Print
                            && a.runtime.execution_profile.technology
                                == ProcessTechnology::Rotogravure
                    })
        })
        .map(|node| node.id.as_str())
        .collect();
    if printers.is_empty() {
        return Err(invalid(
            "Mapda Temir bosma topilmadi. Flexo lakni qo‘shib bo‘lmaydi",
        ));
    }
    let print_groups: BTreeSet<_> = previous
        .nodes
        .iter()
        .filter(|node| printers.contains(node.id.as_str()))
        .map(|node| {
            if node.alternative_group_id.is_empty() {
                (false, node.id.as_str())
            } else {
                (true, node.alternative_group_id.as_str())
            }
        })
        .collect();
    if print_groups.len() != 1 {
        return Err(invalid(
            "Mapda bir nechta mustaqil Temir bosma yo‘nalishi bor. Flexo lakni xavfsiz ulab bo‘lmaydi",
        ));
    }
    let outgoing: Vec<_> = previous
        .edges
        .iter()
        .filter(|edge| printers.contains(edge.from.as_str()))
        .collect();
    let destinations: BTreeSet<_> = outgoing.iter().map(|edge| edge.to.as_str()).collect();
    if destinations.is_empty() || outgoing.iter().any(|edge| !edge.branch.is_empty()) {
        return Err(invalid(
            "Temir bosmadan keyingi yo‘nalish aniq emas. Mapni tekshiring",
        ));
    }
    if previous.edges.iter().any(|edge| {
        destinations.contains(edge.to.as_str()) && !printers.contains(edge.from.as_str())
    }) {
        return Err(invalid(
            "Bosmadan keyingi bosqich boshqa yo‘ldan ham oziqlanadi. Flexo lakni xavfsiz ulab bo‘lmaydi",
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
    if downstream.iter().any(|id| printers.contains(id)) {
        return Err(invalid(
            "Mapda ketma-ket bir nechta Temir bosma bosqichi bor. Flexo lak uchun yo‘nalish aniq emas",
        ));
    }
    let locked = facts.locked_nodes(previous, false);
    if downstream.iter().any(|id| locked.contains(*id)) {
        return Err(invalid(
            "Bosmadan keyingi jarayon allaqachon boshlangan. Flexo lakni yoqib bo‘lmaydi",
        ));
    }
    let producer_ids: BTreeSet<_> = previous
        .nodes
        .iter()
        .filter(|node| printers.contains(node.id.as_str()))
        .filter_map(ProductionMapNode::base_apparatus_id)
        .collect();

    let mut next = previous.clone();
    let mut stage_id = "flexo_lak".to_string();
    let mut index = 1;
    while next.nodes.iter().any(|node| node.id == stage_id) {
        stage_id = format!("flexo_lak_{index}");
        index += 1;
    }
    let last = next
        .nodes
        .iter()
        .filter(|node| printers.contains(node.id.as_str()))
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .expect("printing node");
    let (x, y) = (last.x, last.y + 164.0);
    let first_downstream_y = next
        .nodes
        .iter()
        .filter(|node| downstream.contains(node.id.as_str()))
        .map(|node| node.y)
        .min_by(f64::total_cmp)
        .unwrap_or(y + 164.0);
    let shift = (y + 164.0 - first_downstream_y).max(0.0);
    for node in &mut next.nodes {
        if downstream.contains(node.id.as_str()) {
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
        .rposition(|node| printers.contains(node.id.as_str()))
        .unwrap()
        + 1;
    next.nodes.insert(index, stage);
    next.edges
        .retain(|edge| !printers.contains(edge.from.as_str()));
    next.edges
        .extend(printers.iter().map(|id| ProductionMapEdge {
            from: (*id).to_string(),
            to: stage_id.clone(),
            branch: String::new(),
        }));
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
    super::super::compile_map(&next)?;
    let successors = super::super::chain::next_work_stages_for_node(&next, &stage_id);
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
    validate_locked_stages(previous, &next, &locked, &facts.controls)?;

    let mut rerouted = Vec::new();
    for batch in &facts.batches {
        let Some(apparatus) = ApparatusId::new(batch.apparatus.clone()).ok() else {
            continue;
        };
        if !producer_ids.contains(&apparatus) {
            continue;
        }
        if !wip_route::actionable_wip(batch) {
            return Err(invalid(
                "Bosmadan chiqqan rulon allaqachon olingan yoki ishlatilgan. Flexo lakni qo‘shib bo‘lmaydi",
            ));
        }
        let mut updated = batch.clone();
        let source = if let Ok(route) = wip_route::resolve_wip_input_route(previous, batch) {
            route.source_stage_node_id
        } else if batch.next_apparatus.is_empty()
            && batch.payload_json.get("wip_route_binding").is_none()
        {
            batch.payload_json["stage_node_id"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        } else {
            return Err(invalid(
                "Bosma rulonining avvalgi yo‘nalishi aniqlanmadi. QR tarixini tekshiring",
            ));
        };
        if !printers.contains(source.as_str()) {
            return Err(invalid(
                "Bosma rulonining qaysi bosqichdan chiqqani aniqlanmadi",
            ));
        }
        updated.next_apparatus = APPARATUS_ID.into();
        updated.payload_json["stage_node_id"] = serde_json::json!(source);
        updated.payload_json["next_stage_node_id"] = serde_json::json!(stage_id);
        if let Some(payload) = updated.payload_json.as_object_mut() {
            payload.remove("wip_route_binding");
        }
        wip_route::resolve_wip_input_route(&next, &updated)?;
        rerouted.push(updated);
    }
    let retained: Vec<_> = facts
        .batches
        .iter()
        .filter(|batch| {
            !rerouted
                .iter()
                .any(|updated| updated.batch_id == batch.batch_id)
        })
        .cloned()
        .collect();
    wip_route::validate_map_wip_routes(previous, &next, &retained)?;
    Ok((next, rerouted))
}
