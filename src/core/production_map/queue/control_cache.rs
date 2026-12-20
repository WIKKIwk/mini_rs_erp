//! The queue still resolves current membership, priority and capacity on every
//! read. Only reuse the expensive station controls after checking those gates.
use super::super::*;
use crate::core::apparatus_standard::RuntimeApparatusConfiguration;
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

const MAX_ROWS: usize = 4096;
const MAX_STATIONS: usize = 128;

// The stage cache allocates a new Arc whenever *any input* changes (including
// maps, sessions, batches, opening WIP or upstream states), even if the derived
// stage statuses compare equal. Keep that allocation alive to prevent ABA.
pub(super) struct Work(pub(super) Arc<Vec<StageWorkStatus>>);

impl PartialEq for Work {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(PartialEq)]
pub(super) struct Row {
    pub work: Work,
    pub control: Option<OrderControlRecord>,
    pub stages: Vec<OrderControlRecord>,
    pub materials: Vec<RawMaterialAssignment>,
    pub state: Option<queue_state::ApparatusQueueOrderState>,
    pub active_or_idle: bool,
    pub first: bool,
    pub capacity: Result<(), ProductionMapError>,
}

#[derive(PartialEq)]
pub(super) struct Common {
    pub config: Arc<RuntimeApparatusConfiguration>,
    pub preflight: Option<PrintPreflightHold>,
    pub qolip: QolipStartSettings,
    pub cancel_start: bool,
    pub temporary_pause: bool,
}

pub(super) struct Station {
    pub common: Common,
    pub rows: BTreeMap<String, Row>,
    pub controls: BTreeMap<String, ApparatusQueueOrderActionControl>,
}

#[derive(Default)]
struct Entries {
    stations: BTreeMap<String, Arc<Station>>,
    order: VecDeque<String>,
    rows: usize,
}

#[derive(Default)]
pub(in crate::core::production_map) struct ControlCache(Mutex<Entries>);

impl ControlCache {
    pub(super) fn previous(&self, id: &str) -> Option<Arc<Station>> {
        self.0.lock().unwrap().stations.get(id).cloned()
    }

    pub(super) fn save_controls(
        &self,
        id: &str,
        common: Common,
        rows: BTreeMap<String, Row>,
        output: &BTreeMap<String, ApparatusQueueOrderActionControl>,
    ) {
        if rows.is_empty() || rows.len() > MAX_ROWS {
            return;
        }
        // Do not retain controls that require an independent live store check.
        let controls = output
            .iter()
            .filter(|(id, _)| rows.contains_key(*id))
            .map(|(id, c)| (id.clone(), c.clone()))
            .collect();
        self.save(
            id,
            Station {
                common,
                rows,
                controls,
            },
        );
    }

    // A concurrent reader can populate an older candidate. Readers always
    // compare their own input keys, and no lock is held across a store call.
    fn save(&self, id: &str, station: Station) {
        let count = station.rows.len();
        let mut entries = self.0.lock().unwrap();
        if let Some(old) = entries.stations.remove(id) {
            entries.rows -= old.rows.len();
            entries.order.retain(|key| key != id);
        }
        while entries.rows + count > MAX_ROWS || entries.stations.len() >= MAX_STATIONS {
            let oldest = entries.order.pop_front().unwrap();
            entries.rows -= entries.stations.remove(&oldest).unwrap().rows.len();
        }
        entries.rows += count;
        entries.order.push_back(id.to_owned());
        entries.stations.insert(id.to_owned(), Arc::new(station));
    }
}
