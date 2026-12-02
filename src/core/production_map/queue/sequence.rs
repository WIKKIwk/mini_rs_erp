use std::collections::{BTreeMap, BTreeSet};

use super::state::ApparatusQueueOrderState;

pub fn effective_apparatus_sequence(
    stored_sequence: &[String],
    visible_order_ids: &[String],
) -> Vec<String> {
    effective_apparatus_sequence_excluding(stored_sequence, visible_order_ids, &BTreeSet::new())
}

pub fn effective_apparatus_sequence_excluding<'a>(
    stored_sequence: &'a [String],
    visible_order_ids: &'a [String],
    excluded_order_ids: &'a BTreeSet<String>,
) -> Vec<String> {
    let excluded = excluded_order_ids
        .iter()
        .map(|id| id.trim())
        .filter(|id| !id.is_empty())
        .collect::<BTreeSet<_>>();
    let visible = visible_order_ids
        .iter()
        .map(|id| id.trim())
        .filter(|id| !id.is_empty() && !excluded.contains(id))
        .collect::<BTreeSet<_>>();
    if visible.is_empty() {
        return Vec::new();
    }
    let mut result = Vec::with_capacity(visible.len());
    let mut seen = BTreeSet::new();
    for id in stored_sequence {
        let id = id.trim();
        if !id.is_empty() && visible.contains(id) && seen.insert(id) {
            result.push(id.to_string());
        }
    }
    // Production maps are loaded newest-first. Orders that are not yet part
    // of a saved sequence must therefore be appended oldest-first so a new
    // order cannot jump ahead of the existing queue.
    for id in visible_order_ids.iter().rev() {
        let id = id.trim();
        if !id.is_empty() && !excluded.contains(id) && seen.insert(id) {
            result.push(id.to_string());
        }
    }
    result
}

pub fn first_actionable_order_id<'a>(
    sequence: &'a [String],
    states: &BTreeMap<String, ApparatusQueueOrderState>,
) -> Option<&'a str> {
    let mut first_waiting = None;
    for id in sequence {
        let id = id.trim();
        if id.is_empty() {
            continue;
        }
        match states
            .get(id)
            .copied()
            .unwrap_or(ApparatusQueueOrderState::Pending)
        {
            ApparatusQueueOrderState::InProgress | ApparatusQueueOrderState::PrintPreflight => {
                return Some(id);
            }
            ApparatusQueueOrderState::Pending | ApparatusQueueOrderState::Paused => {
                first_waiting.get_or_insert(id);
            }
            ApparatusQueueOrderState::Frozen | ApparatusQueueOrderState::Completed => {}
        }
    }
    first_waiting
}

/// A peer can change strict priority only by re-entering a completed stage
/// before a visible order that could otherwise be the first actionable order.
pub(super) fn add_reentry_predecessors(
    sequence: &[String],
    states: &BTreeMap<String, ApparatusQueueOrderState>,
    outputs: &BTreeSet<String>,
    peers: &mut BTreeSet<String>,
) {
    let head = first_actionable_order_id(sequence, states);
    if head
        .and_then(|id| states.get(id))
        .is_some_and(|state| state.is_active())
    {
        return;
    }
    let end = head
        .and_then(|id| sequence.iter().position(|order| order == id))
        .map_or(sequence.len(), |position| position + 1);
    let mut visible_candidate = false;
    for id in sequence[..end].iter().rev() {
        let completed = states.get(id) == Some(&ApparatusQueueOrderState::Completed);
        if outputs.contains(id) {
            visible_candidate |= completed || head == Some(id.as_str());
        } else if completed && visible_candidate {
            peers.insert(id.clone());
        }
    }
}
