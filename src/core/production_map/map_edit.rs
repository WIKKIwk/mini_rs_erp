use std::collections::{BTreeMap, BTreeSet};

use super::{
    OrderControlRecord, OrderControlState, OrderProgressBatch, OrderRunSession, OrderRunStatus,
    ProductionMapDefinition, ProductionMapError, ProductionMapNodeKind, chain,
    queue_state::ApparatusQueueOrderState as QueueState,
};

#[derive(Default)]
pub struct MapEditFacts {
    pub(crate) queue_states: BTreeMap<String, String>,
    pub(crate) sessions: Vec<OrderRunSession>,
    pub(crate) batches: Vec<OrderProgressBatch>,
    pub(crate) controls: Vec<OrderControlRecord>,
}

impl MapEditFacts {
    pub(crate) fn locked_nodes(
        &self,
        map: &ProductionMapDefinition,
        allow_preflight_edit: bool,
    ) -> BTreeSet<String> {
        locked_nodes(map, self, allow_preflight_edit)
    }
}

fn locked_nodes(
    map: &ProductionMapDefinition,
    facts: &MapEditFacts,
    allow_preflight_edit: bool,
) -> BTreeSet<String> {
    let MapEditFacts {
        queue_states,
        sessions,
        batches,
        controls,
    } = facts;
    let apparatus_by_node = map
        .nodes
        .iter()
        .filter(|node| node.kind == ProductionMapNodeKind::Apparatus)
        .filter_map(|node| {
            node.canonical_apparatus_id()
                .map(|id| (node.id.as_str(), id))
        })
        .collect::<BTreeMap<_, _>>();
    let exact_node = |apparatus: &str, node: &str| {
        apparatus_by_node
            .get(node.trim())
            .is_some_and(|id| id.as_str() == apparatus.trim())
    };
    let mut locked = BTreeSet::new();
    let mut lock_evidence = |apparatus: &str, node: &str| {
        if exact_node(apparatus, node) {
            locked.insert(node.trim().to_string());
        } else {
            // Older records can identify only the machine. Every occurrence
            // on it remains protected until a concrete stage can be proven.
            locked.extend(apparatus_by_node.iter().filter_map(|(node, id)| {
                (id.as_str() == apparatus.trim()).then(|| (*node).to_string())
            }));
        }
    };
    let sessions_by_id: BTreeMap<_, _> = sessions
        .iter()
        .map(|session| (session.session_id.as_str(), session))
        .collect();
    let session_node = |id: &str, apparatus: &str| {
        sessions_by_id
            .get(id)
            .filter(|session| session.apparatus.trim() == apparatus.trim())
            .map_or("", |session| session.stage_node_id.as_str())
    };
    for session in sessions {
        lock_evidence(&session.apparatus, &session.stage_node_id);
    }
    for batch in batches {
        let producer_node = batch
            .payload_json
            .get("stage_node_id")
            .and_then(serde_json::Value::as_str)
            .filter(|node| !node.trim().is_empty())
            .unwrap_or_else(|| session_node(&batch.session_id, &batch.apparatus));
        lock_evidence(&batch.apparatus, producer_node);
        lock_evidence(
            &batch.used_by_apparatus,
            session_node(&batch.used_by_session_id, &batch.used_by_apparatus),
        );
        lock_evidence(
            &batch.processed_by_apparatus,
            session_node(
                &batch.processed_by_session_id,
                &batch.processed_by_apparatus,
            ),
        );
        if ![
            &batch.apparatus,
            &batch.used_by_apparatus,
            &batch.processed_by_apparatus,
        ]
        .iter()
        .any(|id| id.trim() == batch.current_apparatus.trim())
        {
            lock_evidence(&batch.current_apparatus, "");
        }
    }
    for (apparatus, raw_state) in queue_states {
        let state = QueueState::parse(raw_state);
        if state == Some(QueueState::Pending)
            || (allow_preflight_edit && state == Some(QueueState::PrintPreflight))
        {
            continue;
        }
        // Apparatus-level state adds a fallback only when it cannot be
        // accounted for by history for a specific occurrence.
        let has_exact_session = sessions.iter().any(|session| {
            apparatus == session.apparatus.trim()
                && exact_node(apparatus, &session.stage_node_id)
                && matches!(
                    (state, session.status),
                    (
                        Some(QueueState::InProgress),
                        OrderRunStatus::Active | OrderRunStatus::RollDetached
                    ) | (
                        Some(QueueState::Paused),
                        OrderRunStatus::Paused | OrderRunStatus::RollDetached
                    ) | (Some(QueueState::Frozen), OrderRunStatus::Frozen)
                        | (Some(QueueState::Completed), OrderRunStatus::Completed)
                )
        });
        if !has_exact_session {
            lock_evidence(apparatus, "");
        }
    }
    locked.extend(
        controls
            .iter()
            .filter(|record| record.order_id == map.id && record.state != OrderControlState::Active)
            .map(|record| record.stage_node_id.clone()),
    );
    let groups: BTreeSet<_> = map
        .nodes
        .iter()
        .filter(|node| locked.contains(&node.id))
        .map(|node| node.alternative_group_id.trim())
        .filter(|id| !id.is_empty())
        .collect();
    locked.extend(
        map.nodes
            .iter()
            .filter(|node| groups.contains(node.alternative_group_id.trim()))
            .map(|node| node.id.clone()),
    );
    locked
}

pub(crate) fn validate_locked_stages(
    previous: &ProductionMapDefinition,
    next: &ProductionMapDefinition,
    locked: &BTreeSet<String>,
    controls: &[OrderControlRecord],
) -> Result<(), ProductionMapError> {
    for control in controls {
        if control.order_id != previous.id || control.state == OrderControlState::Active {
            continue;
        }
        let apparatus = control
            .freeze_request
            .as_ref()
            .map(|r| r.target_apparatus.as_str())
            .unwrap_or_default();
        if !chain::linear_work_stages(next).iter().any(|stage| {
            stage.node_id == control.stage_node_id
                && stage.apparatus_id.as_deref() == Some(apparatus)
        }) {
            return Err(ProductionMapError::StartedProductionMapStageLocked);
        }
    }
    if locked.is_empty() {
        return Ok(());
    }
    let node_changed = locked.iter().any(|id| {
        previous.nodes.iter().find(|node| node.id == *id)
            != next.nodes.iter().find(|node| node.id == *id)
    });
    // An incoming edge is part of the executed route. The outgoing edges
    // can still change when the remainder of the route is valid.
    let incoming_before: Vec<_> = previous
        .edges
        .iter()
        .filter(|edge| locked.contains(&edge.to))
        .collect();
    let incoming_after: Vec<_> = next
        .edges
        .iter()
        .filter(|edge| locked.contains(&edge.to))
        .collect();
    let incoming_changed = incoming_before.len() != incoming_after.len()
        || incoming_before
            .iter()
            .any(|edge| !incoming_after.contains(edge));
    if previous.products != next.products || node_changed || incoming_changed {
        return Err(ProductionMapError::StartedProductionMapStageLocked);
    }
    Ok(())
}
