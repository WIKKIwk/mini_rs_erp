//! Incremental order-local work for the snapshot builder only.
//! The queue control cache uses the returned Arc as an input identity. Allocate
//! fresh work on every miss, even when its contents happen to be identical.
use super::service_queue_support::QueueBatchIndex;
use super::*;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

const MAX_ORDERS: usize = 1024;
const MAX_HISTORY_ROWS: usize = 2048;

#[derive(Clone)]
pub(in crate::core::production_map) struct SnapshotStageWork {
    pub(in crate::core::production_map) work: Arc<Vec<StageWorkStatus>>,
    pub(in crate::core::production_map) index: Option<Arc<QueueBatchIndex>>,
}

struct Entry {
    map: ProductionMapDefinition,
    sessions: Vec<OrderRunSession>,
    batches: Option<Arc<Vec<OrderProgressBatch>>>,
    opening: Vec<OpeningWipRecord>,
    states: Vec<(String, String)>,
    snapshot: SnapshotStageWork,
}

#[derive(Default)]
struct Entries {
    orders: HashMap<String, Arc<Entry>>,
    fifo: VecDeque<String>,
}

#[derive(Default)]
pub(super) struct StageSnapshotCache(Mutex<Entries>);

impl ProductionMapService {
    pub(in crate::core::production_map) fn snapshot_stage_work(
        &self,
        projection: &chain::ProjectionMap<'_>,
        sessions: &[OrderRunSession],
        batches: Option<&Arc<Vec<OrderProgressBatch>>>,
        opening: &[OpeningWipRecord],
        all_states: &ApparatusQueueStateMap,
    ) -> SnapshotStageWork {
        let map = projection.map();
        let rows = batches.map(|v| v.as_slice()).unwrap_or_default();
        let compute = || {
            let inputs = stage_execution::work_inputs_projected(projection, rows, opening);
            Arc::new(stage_execution::stage_work_statuses_projected(
                projection,
                sessions,
                &inputs,
                all_states,
                &[],
            ))
        };
        if !projection.is_cached()
            || map.id.trim().is_empty()
            || map.nodes.len() > 64
            || map.edges.len() > 128
            || sessions.len()
                + rows.len()
                + opening.len()
                + opening.iter().map(|r| r.batches.len()).sum::<usize>()
                > MAX_HISTORY_ROWS
        {
            return SnapshotStageWork {
                work: compute(),
                index: None,
            };
        }

        // This reducer only reads states[station][map.id], including Flexo.
        // Compare all stations and preserve absent rows and raw state strings.
        let states = || {
            all_states
                .iter()
                .filter_map(|(station, orders)| orders.get(&map.id).map(|state| (station, state)))
        };
        let cache = &self.snapshot_cache.stage_work.0;
        let previous = cache.lock().unwrap().orders.get(&map.id).cloned();
        // PostgreSQL shares immutable histories across revisions. Other stores
        // may return equivalent rows in a new allocation. Compare those in full.
        let same_history = previous.as_ref().filter(|old| {
            old.map == *map
                && match (old.batches.as_ref(), batches) {
                    (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
                    (None, None) => true,
                    _ => false,
                }
        });
        if let Some(old) = same_history
            && old.sessions == sessions
            && old.opening == opening
            && states().eq(old.states.iter().map(|(station, state)| (station, state)))
        {
            return old.snapshot.clone();
        }

        // Compute without holding the index lock. Late readers may replace
        // the candidate, but every lookup checks its own complete inputs.
        let work = compute();
        // Sessions, opening stock and queue states affect stage work, but
        // never the routes of these historical batches.
        let index = match same_history {
            Some(old) => old.snapshot.index.clone(),
            None if rows.is_empty() => None,
            None => QueueBatchIndex::build(projection, rows).map(Arc::new),
        };
        let snapshot = SnapshotStageWork { work, index };
        let entry = Arc::new(Entry {
            map: map.clone(),
            sessions: sessions.to_vec(),
            batches: batches.cloned(),
            opening: opening.to_vec(),
            states: states().map(|(k, v)| (k.clone(), v.clone())).collect(),
            snapshot: snapshot.clone(),
        });
        let mut entries = cache.lock().unwrap();
        if !entries.orders.contains_key(&map.id) {
            if entries.orders.len() == MAX_ORDERS {
                let oldest = entries.fifo.pop_front().unwrap();
                entries.orders.remove(&oldest);
            }
            entries.fifo.push_back(map.id.clone());
        }
        entries.orders.insert(map.id.clone(), entry);
        snapshot
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_snapshot_is_bounded_and_reference_reads_bypass_it() {
        let service = ProductionMapService::new_for_test(Arc::new(MemoryProductionMapStore::new()));
        let mut map: ProductionMapDefinition = serde_json::from_value(serde_json::json!({
            "id": "first", "product_code":"test", "title":"test", "nodes":[], "edges":[]
        }))
        .unwrap();
        let read = |view: &chain::ProjectionMap<'_>| {
            service
                .snapshot_stage_work(view, &[], None, &[], &BTreeMap::new())
                .work
        };
        let first = read(&service.snapshot_projection(&map));
        assert!(!Arc::ptr_eq(
            &first,
            &read(&chain::ProjectionMap::reference(&map))
        ));
        assert!(Arc::ptr_eq(
            &first,
            &read(&service.snapshot_projection(&map))
        ));
        for n in 0..MAX_ORDERS {
            map.id = n.to_string();
            read(&service.snapshot_projection(&map));
        }
        let entries = service.snapshot_cache.stage_work.0.lock().unwrap();
        assert_eq!(entries.orders.len(), MAX_ORDERS);
        assert_eq!(entries.fifo.len(), MAX_ORDERS);
        assert!(!entries.orders.contains_key("first"));
    }
}
