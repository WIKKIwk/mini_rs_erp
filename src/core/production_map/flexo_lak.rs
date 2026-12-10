use std::{borrow::Cow, collections::BTreeMap, sync::Arc};

use crate::core::apparatus_standard::{
    ApparatusId, EquipmentCapabilityCode, ExecutionOperation, MaterialExecutionPolicy,
    ProcessTechnology, RuntimeApparatusConfiguration, ToolingExecutionPolicy,
};
use crate::core::calculate_orders::CalculateOrderTemplate;

use super::{
    ProductionMapDefinition, ProductionMapError, ProductionMapNodeKind, ProductionMapService,
};

pub(crate) const APPARATUS_ID: &str = "apparatus:default:asset-005";

/// The original route remains the default for future print output. Only a
/// batch explicitly selected in the locked edit transaction takes this edge.
pub(crate) const SELECTED_ROLLS: &str = "flexo_lak_selected_rolls";

pub(crate) const RETAINED_ROLLS: &str = "flexo_lak_retained_rolls";

pub(crate) fn history_retained(map: &ProductionMapDefinition) -> bool {
    map.edges.iter().any(|edge| edge.branch == RETAINED_ROLLS)
}

pub(crate) fn selected_roll_stage(map: &ProductionMapDefinition) -> Option<&str> {
    map.edges
        .iter()
        .find(|e| matches!(e.branch.as_str(), SELECTED_ROLLS | RETAINED_ROLLS))
        .map(|e| e.to.as_str())
}

pub(crate) fn selection_token(
    map: &ProductionMapDefinition,
    revision: i64,
    batches: &[super::OrderProgressBatch],
) -> String {
    use sha2::{Digest, Sha256};
    let mut rolls: Vec<_> = batches.iter().map(|b| (&b.batch_id, b.revision)).collect();
    rolls.sort_unstable();
    let snapshot = serde_json::to_vec(&(
        super::wip_route::production_map_fingerprint(map),
        revision,
        rolls,
    ))
    .expect("serializable Flexo lak selection");
    format!("{:x}", Sha256::digest(snapshot))
}

mod edit;
mod removal;
pub(crate) use edit::{EditStatus, plan_enable};
pub(crate) use removal::{direct_map, plan_disable, plan_reenable, retained_map};

pub(super) fn strict_queue(
    apparatus: &str,
    sequence: &[String],
    maps: &[ProductionMapDefinition],
) -> Vec<String> {
    if apparatus != APPARATUS_ID {
        return sequence.to_vec();
    }
    let lacquer: std::collections::BTreeSet<_> = maps
        .iter()
        .filter(|map| map.nodes.iter().any(|node| node.flexo_lak))
        .map(|map| map.id.as_str())
        .collect();
    sequence
        .iter()
        .filter(|id| !lacquer.contains(id.as_str()))
        .cloned()
        .collect()
}

pub(super) fn supports(apparatus: &RuntimeApparatusConfiguration) -> bool {
    apparatus.runtime.apparatus_id.as_str() == APPARATUS_ID
        && apparatus.is_active()
        && apparatus.has_coherent_source()
        && super::pechat::is_flexo_apparatus(apparatus)
}

// Only the workflow changes. Queue, capacity and resource authorization keep
// the physical machine's canonical apparatus ID.
pub(super) fn for_order<'a>(
    apparatus: &'a RuntimeApparatusConfiguration,
    map: &ProductionMapDefinition,
) -> Cow<'a, RuntimeApparatusConfiguration> {
    if !supports(apparatus) || !map.nodes.iter().any(|node| node.flexo_lak) {
        return Cow::Borrowed(apparatus);
    }
    let mut workflow = apparatus.clone();
    let profile = &mut workflow.runtime.execution_profile;
    profile.operation = ExecutionOperation::Laminate;
    profile.color_station_count = None;
    workflow
        .runtime
        .capabilities
        .insert(EquipmentCapabilityCode::Laminate, 1);
    workflow.material.policy = MaterialExecutionPolicy::NotRequired {
        item_group_ids: Vec::new(),
    };
    workflow.material.tooling = ToolingExecutionPolicy::NotRequired;
    Cow::Owned(workflow)
}

pub(super) fn is_lak_workflow(apparatus: &RuntimeApparatusConfiguration) -> bool {
    let profile = &apparatus.runtime.execution_profile;
    profile.operation == ExecutionOperation::Laminate
        && profile.technology == ProcessTechnology::Flexographic
}

pub(crate) fn validate_template_route(
    map: &ProductionMapDefinition,
    template: &CalculateOrderTemplate,
) -> Result<(), ProductionMapError> {
    if history_retained(map) {
        return Err(ProductionMapError::InvalidFlexoLakRoute);
    }
    validate_edited_template_route(map, template)
}

pub(crate) fn validate_edited_template_route(
    map: &ProductionMapDefinition,
    template: &CalculateOrderTemplate,
) -> Result<(), ProductionMapError> {
    if (map.nodes.iter().any(|node| node.flexo_lak) && !history_retained(map))
        != template
            .production_options
            .as_ref()
            .is_some_and(|options| options.flexo_lak)
    {
        return Err(ProductionMapError::InvalidFlexoLakRoute);
    }
    Ok(())
}

pub(super) fn validate_route(
    map: &ProductionMapDefinition,
    apparatus: &BTreeMap<ApparatusId, Arc<RuntimeApparatusConfiguration>>,
) -> Result<(), ProductionMapError> {
    let mut lacquer = map.nodes.iter().filter(|node| node.flexo_lak);
    let Some(lak) = lacquer.next() else {
        return Ok(());
    };
    let invalid = ProductionMapError::InvalidFlexoLakRoute;
    if lacquer.next().is_some()
        || lak.kind != ProductionMapNodeKind::Apparatus
        || lak.apparatus_id != APPARATUS_ID
        || !lak.alternative_group_id.is_empty()
        || !lak.alternative_assigned_apparatus_id.is_empty()
        || !lak
            .canonical_apparatus_id()
            .and_then(|id| apparatus.get(&id))
            .is_some_and(|a| supports(a))
        || map
            .nodes
            .iter()
            .any(|node| node.id != lak.id && node.apparatus_id == APPARATUS_ID)
    {
        return Err(invalid);
    }
    let is_metal_print = |id: &str| {
        map.nodes
            .iter()
            .find(|node| node.id == id && node.kind == ProductionMapNodeKind::Apparatus)
            .and_then(|node| node.base_apparatus_id())
            .and_then(|id| apparatus.get(&id))
            .is_some_and(|a| {
                super::pechat::is_pechat_apparatus(a)
                    && a.runtime.execution_profile.technology == ProcessTechnology::Rotogravure
            })
    };
    let partial = selected_roll_stage(map).is_some();
    let marker = if history_retained(map) {
        RETAINED_ROLLS
    } else {
        SELECTED_ROLLS
    };
    let returns: std::collections::BTreeSet<_> = map
        .edges
        .iter()
        .filter(|e| e.from == lak.id)
        .map(|e| e.to.as_str())
        .collect();
    if partial
        && (returns.is_empty()
            || map
                .edges
                .iter()
                .any(|e| (e.branch == marker) != (e.to == lak.id))
            || map.edges.iter().filter(|e| e.to == lak.id).any(|input| {
                let direct = map
                    .edges
                    .iter()
                    .filter(|e| e.from == input.from && e.to != lak.id)
                    .map(|e| e.to.as_str())
                    .collect::<std::collections::BTreeSet<_>>();
                direct != returns
            }))
    {
        return Err(invalid);
    }
    let mut incoming = map.edges.iter().filter(|edge| edge.to == lak.id).peekable();
    if incoming.peek().is_none()
        || incoming.any(|edge| !is_metal_print(&edge.from))
        || map.edges.iter().any(|edge| {
            is_metal_print(&edge.from)
                && edge.to != lak.id
                && !(partial
                    && returns.contains(edge.to.as_str())
                    && map
                        .edges
                        .iter()
                        .any(|e| e.from == edge.from && e.to == lak.id))
        })
        || map.nodes.iter().any(|node| {
            node.kind == ProductionMapNodeKind::Apparatus
                && !node.flexo_lak
                && node
                    .base_apparatus_id()
                    .and_then(|id| apparatus.get(&id))
                    .is_some_and(|a| super::pechat::is_flexo_apparatus(a))
        })
    {
        return Err(invalid);
    }
    Ok(())
}

impl ProductionMapService {
    pub(crate) async fn resolve_order_apparatus(
        &self,
        apparatus: &str,
        order_id: &str,
    ) -> Result<Arc<RuntimeApparatusConfiguration>, ProductionMapError> {
        let canonical = self.resolve_canonical_apparatus_text(apparatus).await?;
        if supports(&canonical)
            && let Some(map) = self.raw_map(order_id).await?
            && let Cow::Owned(workflow) = for_order(&canonical, &map)
        {
            return Ok(Arc::new(workflow));
        }
        Ok(canonical)
    }
}
