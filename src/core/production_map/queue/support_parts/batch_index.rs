// Read-only queue facts for one exact map and its ordered batch history.
// Never infer permissions from these facts or use them for write validation.
#[derive(Default)]
pub(super) struct QueueBatchIndex {
    consumers: BTreeMap<String, ConsumerStages>,
    kadr: BTreeMap<String, usize>,
}

struct ConsumerStages {
    first: String,
    actionable: BTreeSet<String>,
}

fn positive_kadr_count(batch: &OrderProgressBatch) -> Option<usize> {
    batch
        .payload_json
        .get("contained_kadr_count")
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .filter(|value| *value > 0)
}

impl QueueBatchIndex {
    pub(super) fn build(
        projection: &chain::ProjectionMap<'_>,
        batches: &[OrderProgressBatch],
    ) -> Option<Self> {
        // In addition to the stage cache's history limit, bound retained keys
        // and fan-out. An oversized index falls back to the original scans.
        let mut budget: usize = 64 * 1024;
        let mut index = Self::default();
        for batch in batches {
            // Kadr is historical, independent of consumption and routing success.
            if let Some(count) = positive_kadr_count(batch) {
                let stage = progress_batch_next_stage_node_id(batch);
                if !index.kadr.contains_key(stage) {
                    budget = budget.checked_sub(stage.len() + 64)?;
                    index.kadr.insert(stage.to_owned(), count);
                }
            }
            if batch.wip_status != OrderProgressBatchWipStatus::Waiting
                || batch.order_id.trim() != projection.map().id.trim()
            {
                continue;
            }
            let Ok(route) = projection.route(batch) else {
                continue;
            };
            // Re-entry uses the first waiting route, even for a claimed roll.
            // Scan eligibility is stricter and can refer to a later route.
            let actionable = super::wip_route::actionable_wip(batch);
            for id in route.consumer_apparatus_ids {
                if !index.consumers.contains_key(&id) {
                    budget = budget.checked_sub(id.len() + route.stage_node_id.len() + 96)?;
                }
                let stages = index.consumers.entry(id).or_insert_with(|| ConsumerStages {
                    first: route.stage_node_id.clone(),
                    actionable: BTreeSet::new(),
                });
                if actionable && !stages.actionable.contains(&route.stage_node_id) {
                    budget = budget.checked_sub(route.stage_node_id.len() + 64)?;
                    stages.actionable.insert(route.stage_node_id.clone());
                }
            }
        }
        Some(index)
    }

    fn reentry(&self, apparatus: &str) -> Option<String> {
        self.consumers
            .get(apparatus)
            .map(|stages| stages.first.clone())
    }

    fn stage(
        &self,
        map: &ProductionMapDefinition,
        has_previous: bool,
        apparatus: &str,
        stage: &str,
    ) -> QueueControlStageProjection {
        QueueControlStageProjection {
            has_waiting_previous_stage_wip: has_previous
                && self.consumers.get(apparatus).is_some_and(|stages| {
                    stages
                        .actionable
                        .iter()
                        .any(|id| chain::stage_node_ids_match_for_map(map, id, stage))
                }),
            input_contained_kadr_count: self.kadr.get(stage).copied(),
        }
    }
}
