use super::control_cache::{Common, Row, Station, Work};

struct ControlPlan<'a> {
    rows: BTreeMap<String, Row>,
    controls: BTreeMap<String, ApparatusQueueOrderActionControl>,
    pending: Vec<&'a String>,
}

impl StationQueueSnapshot<'_> {
    // Resolve priority, active competitors and schedule gates against the
    // current queue. Never infer eligibility from the changed order alone.
    fn control_plan<'a>(
        &self,
        previous: Option<&Station>,
        capacity: &ExecutionCapacity<'_>,
        orders: impl Iterator<Item = &'a String>,
        reusable: impl Fn(&str) -> bool,
    ) -> ControlPlan<'a> {
        let mut rows = BTreeMap::new();
        let mut controls = BTreeMap::new();
        let mut pending = Vec::new();
        for id in orders {
            let Some(snapshot) = self.stage_work_by_order.get(id).filter(|_| reusable(id)) else {
                pending.push(id);
                continue;
            };
            let row = Row {
                work: Work(snapshot.work.clone()),
                control: self.order_controls.get(id).cloned(),
                stages: self
                    .stage_controls
                    .iter()
                    .filter(|c| c.order_id == *id)
                    .cloned()
                    .collect(),
                materials: self
                    .material_assignments_by_order
                    .get(id)
                    .cloned()
                    .unwrap_or_default(),
                state: self.effective_states.get(id).copied(),
                active_or_idle: self.active_order_id.is_none_or(|a| a == id),
                first: self.actionable_order_id == Some(id.as_str()),
                capacity: capacity.check(id),
            };
            if let Some(old) = previous.filter(|old| old.rows.get(id) == Some(&row)) {
                // A validated absence (for example a corrupt lineage) is a hit too.
                if let Some(control) = old.controls.get(id) {
                    controls.insert(id.clone(), control.clone());
                }
            } else {
                pending.push(id);
            }
            rows.insert(id.clone(), row);
        }
        ControlPlan {
            rows,
            controls,
            pending,
        }
    }
}

// Reuse the stage cache's exact input identity only for unique, normalized
// map IDs and histories indexed by their actual order.
fn normalized_control_inputs(
    projections: &[chain::ProjectionMap<'_>],
    distinct: usize,
    sessions: &BTreeMap<String, Vec<OrderRunSession>>,
) -> bool {
    distinct == projections.len()
        && projections
            .iter()
            .all(|p| p.is_cached() && p.map().id == p.map().id.trim())
        && sessions
            .iter()
            .all(|(id, history)| history.iter().all(|session| session.order_id.trim() == id))
}
