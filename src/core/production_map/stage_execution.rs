//! Operation closure is distinct from a machine finishing its own roll.
//! Candidates share an operation; only actual executions participate in closure.
#[path = "stage_execution/inputs.rs"]
mod inputs;
pub(crate) use inputs::{StageWorkInput, work_inputs, work_inputs_projected};

use std::collections::{BTreeMap, BTreeSet};

use super::*;

pub(crate) const WORK_PROTOCOL: &str = "stage_work_protocol";
pub(crate) const WORK_REPORT: &str = "stage_work_report";

pub(crate) fn report_now() -> i64 {
    super::progress::unix_seconds()
}

#[derive(Debug, Clone)]
pub enum StageAstatkaReport {
    Bosma(BosmaAstatkaReport),
    Laminate(LaminatsiyaAstatkaReport),
    Cut(RezkaAstatkaReport),
}

impl StageAstatkaReport {
    pub fn identity(&self) -> (&str, &str, &str) {
        match self {
            Self::Bosma(r) => (&r.order_id, &r.apparatus, &r.report_id),
            Self::Laminate(r) => (&r.order_id, &r.apparatus, &r.report_id),
            Self::Cut(r) => (&r.order_id, &r.apparatus, &r.report_id),
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StageWorkReport {
    pub report_id: String,
    pub sequence: u64,
    pub submitted_at_unix: i64,
    pub worker_ref: String,
    #[serde(default)]
    pub worker_role: String,
    pub worker_display_name: String,
}

pub(crate) fn work_report(session: &OrderRunSession) -> Option<StageWorkReport> {
    serde_json::from_value(session.payload_json.get(WORK_REPORT)?.clone()).ok()
}

// A manager can accept the operator's zero-output completion request without
// a production report. Keep that decision distinct from measured output.
fn approved_issue_completion(session: &OrderRunSession) -> bool {
    session
        .payload_json
        .get("completed_with_issue")
        .and_then(serde_json::Value::as_bool)
        == Some(true)
}

pub(crate) fn stamp_work_report(
    session: &mut OrderRunSession,
    report_id: &str,
    sequence: u64,
    actor: &QueueActionActor,
    now: i64,
) {
    // A retry/report edit must not change the winner of an already reported execution.
    if session.status != OrderRunStatus::Completed || work_report(session).is_some() {
        return;
    }
    session.payload_json[WORK_PROTOCOL] = serde_json::json!(1);
    session.payload_json[WORK_REPORT] = serde_json::json!(StageWorkReport {
        report_id: report_id.into(),
        sequence,
        submitted_at_unix: now,
        worker_ref: actor.ref_.clone(),
        worker_role: actor.role.clone(),
        worker_display_name: actor.display_name.clone(),
    });
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StageWorkStatus {
    pub stage_node_id: String,
    pub upstream_closed: bool,
    pub completed: bool,
    #[serde(default)]
    pub has_available_input: bool,
    pub last_apparatus: String,
    pub last_worker_ref: String,
    pub last_report_at_unix: i64,
    pub astatka_required_apparatuses: Vec<String>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct StageWorkControl {
    pub completed: bool,
    /// This machine has finished and reported its current occurrence, with no
    /// unclaimed input available. Other participants need not have finished.
    #[serde(default)]
    pub local_completed: bool,
    pub upstream_closed: bool,
    pub astatka_available: bool,
    pub astatka_required: bool,
    pub report_session_id: String,
    pub upstream_title: String,
    pub last_apparatus: String,
    pub last_worker_ref: String,
}

pub(crate) fn work_control(
    map: &ProductionMapDefinition,
    apparatus: &str,
    node: &str,
    statuses: &[StageWorkStatus],
    sessions: &[OrderRunSession],
) -> Option<StageWorkControl> {
    work_control_projected(
        &chain::ProjectionMap::reference(map),
        apparatus,
        node,
        statuses,
        sessions,
    )
}

pub(crate) fn work_control_projected(
    projection: &chain::ProjectionMap<'_>,
    apparatus: &str,
    node: &str,
    statuses: &[StageWorkStatus],
    sessions: &[OrderRunSession],
) -> Option<StageWorkControl> {
    let map = projection.map();
    let status = statuses
        .iter()
        .find(|s| chain::stage_node_ids_match_for_map(map, &s.stage_node_id, node))?;
    // Historical executions also prove shared closure. Keep their accounting
    // flow unchanged while exposing a closed operation to unused candidates.
    if !sessions
        .iter()
        .any(|s| s.payload_json.get(WORK_PROTOCOL).is_some())
        && !status.completed
    {
        return None;
    }
    let latest = sessions
        .iter()
        .filter(|s| {
            s.order_id == map.id
                && s.apparatus == apparatus
                && chain::stage_node_ids_match_for_map(map, &s.stage_node_id, node)
        })
        .max_by(|a, b| (a.started_at_unix, &a.session_id).cmp(&(b.started_at_unix, &b.session_id)));
    Some(StageWorkControl {
        completed: status.completed,
        local_completed: !status.has_available_input
            && latest.is_some_and(|s| {
                s.status == OrderRunStatus::Completed
                    && (work_report(s).is_some() || approved_issue_completion(s))
            }),
        upstream_closed: status.upstream_closed,
        astatka_available: latest.is_some_and(|s| s.status == OrderRunStatus::Completed),
        astatka_required: status
            .astatka_required_apparatuses
            .iter()
            .any(|a| a == apparatus),
        report_session_id: latest.map(|s| s.session_id.clone()).unwrap_or_default(),
        upstream_title: projection
            .previous_stages(node)
            .iter()
            .map(|s| s.station_title.clone())
            .collect::<Vec<_>>()
            .join(", "),
        last_apparatus: status.last_apparatus.clone(),
        last_worker_ref: status.last_worker_ref.clone(),
    })
}

pub(crate) fn stage_work_statuses(
    map: &ProductionMapDefinition,
    sessions: &[OrderRunSession],
    inputs: &[StageWorkInput],
    states: &BTreeMap<String, BTreeMap<String, String>>,
    events: &[ProductionStageLifecycleEvent],
) -> Vec<StageWorkStatus> {
    stage_work_statuses_projected(
        &chain::ProjectionMap::reference(map),
        sessions,
        inputs,
        states,
        events,
    )
}

pub(crate) fn stage_work_statuses_projected(
    projection: &chain::ProjectionMap<'_>,
    sessions: &[OrderRunSession],
    inputs: &[StageWorkInput],
    states: &BTreeMap<String, BTreeMap<String, String>>,
    events: &[ProductionStageLifecycleEvent],
) -> Vec<StageWorkStatus> {
    let map = projection.map();
    let stages = projection
        .stages()
        .into_iter()
        .filter(|s| s.apparatus_id.is_some())
        .collect::<Vec<_>>();
    let mut operations = BTreeMap::<String, Vec<&chain::ChainStage>>::new();
    let mut key_by_node = BTreeMap::new();
    for stage in &stages {
        let Some(node) = map.nodes.iter().find(|n| n.id == stage.node_id) else {
            continue;
        };
        let key = if node.alternative_group_id.trim().is_empty() {
            format!("node:{}", node.id)
        } else {
            format!("group:{}", node.alternative_group_id.trim())
        };
        key_by_node.insert(stage.node_id.as_str(), key.clone());
        operations.entry(key).or_default().push(stage);
    }
    // Resolve immutable session topology once per call, retaining source order.
    // The per-operation reduction below must still keep the first exact tie.
    let mut resolved_sessions = Vec::new();
    if !operations.is_empty() {
        for session in sessions.iter().filter(|s| s.order_id == map.id) {
            // Missing occurrence metadata is not evidence for either of two
            // repeated uses of the same physical machine.
            if session.stage_node_id.trim().is_empty()
                && stages
                    .iter()
                    .filter(|s| s.apparatus_id.as_deref() == Some(session.apparatus.as_str()))
                    .count()
                    != 1
            {
                continue;
            }
            let node = projection.work_stage(&session.apparatus, &session.stage_node_id);
            if let Some(node) = node {
                resolved_sessions.push((session, node.node_id));
            }
        }
    }
    let mut local_done = BTreeMap::new();
    let mut statuses = BTreeMap::new();
    let mut predecessors = BTreeMap::<String, BTreeSet<String>>::new();
    let selected_roll_stage = super::flexo_lak::selected_roll_stage(map);
    let history_retained = super::flexo_lak::history_retained(map);
    for (key, candidates) in &operations {
        let matches = |node: &str| candidates.iter().any(|s| s.node_id == node);
        let mut latest = BTreeMap::<&str, &OrderRunSession>::new();
        for &(session, ref node_id) in &resolved_sessions {
            if !matches(node_id) {
                continue;
            }
            let old = latest.entry(&session.apparatus).or_insert(session);
            if (session.started_at_unix, &session.session_id)
                > (old.started_at_unix, &old.session_id)
            {
                *old = session;
            }
        }
        let mut required = Vec::new();
        let mut last: Option<(&OrderRunSession, StageWorkReport)> = None;
        let done = if latest.is_empty() {
            let mut node_events = BTreeMap::new();
            for event in events.iter().filter(|e| matches(&e.stage_node_id)) {
                node_events.insert(&event.stage_node_id, event);
            }
            if !node_events.is_empty() {
                node_events.values().all(|e| {
                    e.action == queue_state::ApparatusQueueAction::Complete
                        && e.to_state == queue_state::ApparatusQueueOrderState::Completed
                })
            } else if candidates.len() == 1
                && stages
                    .iter()
                    .filter(|s| s.apparatus_id == candidates[0].apparatus_id)
                    .count()
                    == 1
            {
                states
                    .get(candidates[0].apparatus_id.as_deref().unwrap_or_default())
                    .and_then(|o| o.get(&map.id))
                    .is_some_and(|s| s == "completed")
            } else {
                false
            }
        } else {
            latest
                .values()
                .all(|s| s.status == OrderRunStatus::Completed)
        };
        for session in latest.values() {
            if let Some(report) = work_report(session) {
                if last
                    .as_ref()
                    .is_none_or(|(_, old)| report.sequence > old.sequence)
                {
                    last = Some((session, report));
                }
            } else if session.status == OrderRunStatus::Completed
                && session.payload_json.get(WORK_PROTOCOL).is_some()
                && !approved_issue_completion(session)
            {
                required.push(session.apparatus.clone());
            }
        }
        let mut prev = BTreeSet::new();
        for candidate in candidates {
            // A confirmed selection is finite. Further print output bypasses
            // this stage and must not keep its last lacquer report open.
            if selected_roll_stage == Some(candidate.node_id.as_str()) {
                continue;
            }
            for p in projection.previous_stages(&candidate.node_id) {
                if let Some(k) = key_by_node.get(p.node_id.as_str()).filter(|k| *k != key) {
                    prev.insert(k.clone());
                }
            }
        }
        let inputs_here = inputs
            .iter()
            .filter(|i| i.outstanding)
            .filter(|input| {
                if !input.target_node.is_empty() {
                    return matches(&input.target_node);
                }
                if !input.source_node.is_empty() {
                    return projection
                        .next_stages(&input.source_node)
                        .iter()
                        .any(|s| matches(&s.node_id));
                }
                !input.target_apparatus.is_empty()
                    && candidates
                        .iter()
                        .any(|s| s.apparatus_id.as_deref() == Some(input.target_apparatus.as_str()))
                    || (!input.source_apparatus.is_empty()
                        && candidates.iter().any(|s| {
                            projection
                                .previous_stations(s.apparatus_id.as_deref().unwrap_or_default())
                                .contains(&input.source_apparatus)
                        }))
            })
            .collect::<Vec<_>>();
        // A cancelled Start may leave just an audit event and a pending
        // queue row. A disabled lacquer stage with no session or inputs has
        // nothing left for an operator to report.
        let idle_history = history_retained
            && selected_roll_stage == Some(candidates[0].node_id.as_str())
            && latest.is_empty()
            && states.get(super::flexo_lak::APPARATUS_ID).and_then(|rows| rows.get(&map.id))
                .is_none_or(|state| state == "pending");
        local_done.insert(
            key.clone(),
            (done || idle_history) && required.is_empty() && inputs_here.is_empty(),
        );
        // Manual accounting stays available; final prompts wait until no
        // unclaimed input rolls remain for this operation.
        if inputs_here.iter().any(|i| i.available) {
            required.clear();
        }
        predecessors.insert(key.clone(), prev);
        statuses.insert(
            key.clone(),
            StageWorkStatus {
                stage_node_id: candidates[0].node_id.clone(),
                has_available_input: inputs_here.iter().any(|i| i.available),
                last_apparatus: last
                    .as_ref()
                    .map(|(s, _)| s.apparatus.clone())
                    .unwrap_or_default(),
                last_worker_ref: last
                    .as_ref()
                    .map(|(_, r)| r.worker_ref.clone())
                    .unwrap_or_default(),
                last_report_at_unix: last
                    .as_ref()
                    .map(|(_, r)| r.submitted_at_unix)
                    .unwrap_or_default(),
                astatka_required_apparatuses: required,
                ..Default::default()
            },
        );
    }
    // Monotone fixed point: a cycle or unresolved predecessor stays open.
    let mut closed = BTreeSet::new();
    for _ in 0..operations.len() {
        for key in operations.keys() {
            if local_done[key] && predecessors[key].iter().all(|p| closed.contains(p)) {
                closed.insert(key.clone());
            }
        }
    }
    for (key, status) in &mut statuses {
        status.upstream_closed = predecessors[key].iter().all(|p| closed.contains(p));
        status.completed = closed.contains(key);
        if !status.upstream_closed {
            status.astatka_required_apparatuses.clear();
        }
    }
    statuses.into_values().collect()
}

pub(crate) fn work_lifecycle(
    fallback: ProductionOrderLifecycleStatus,
    statuses: &[StageWorkStatus],
    sessions: &[OrderRunSession],
) -> ProductionOrderLifecycleStatus {
    if !sessions
        .iter()
        .any(|s| s.payload_json.get(WORK_PROTOCOL).is_some())
    {
        return fallback;
    }
    if !statuses.is_empty() && statuses.iter().all(|s| s.completed) {
        ProductionOrderLifecycleStatus::ProductionCompleted
    } else {
        ProductionOrderLifecycleStatus::InProgress
    }
}

impl ProductionMapService {
    pub(crate) async fn astatka_execution_anchor(
        &self,
        order_id: &str,
        apparatus: &str,
    ) -> Result<Option<OrderRunSession>, ProductionMapError> {
        Ok(self
            .store
            .order_run_sessions_for_order(order_id)
            .await?
            .into_iter()
            .filter(|s| s.apparatus == apparatus)
            .max_by(|a, b| {
                (a.started_at_unix, &a.session_id).cmp(&(b.started_at_unix, &b.session_id))
            }))
    }
}

#[cfg(test)]
#[path = "stage_execution_tests.rs"]
mod tests;
