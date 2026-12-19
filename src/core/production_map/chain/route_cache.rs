//! Only static graph traversal is shared across snapshot revisions. Each
//! projection still borrows its own current map and owns its WIP results.
use super::{AdjacentCache, ChainStage, ProductionMapDefinition};
use crate::core::production_map::{ProductionMapEdge, ProductionMapNode};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

// Keep large/legacy graphs on the ordinary single-projection path.
pub(super) const MAX_MAPS: usize = 1024;
const MAX_NODES: usize = 64;
const MAX_EDGES: usize = 128;

#[derive(Default)]
pub(super) struct Topology {
    pub(super) queue_stations: OnceLock<Vec<String>>,
    pub(super) stages: OnceLock<Vec<ChainStage>>,
    pub(super) adjacent: Mutex<AdjacentCache>,
}

struct Entry {
    nodes: Vec<ProductionMapNode>,
    edges: Vec<ProductionMapEdge>,
    topology: Arc<Topology>,
}

#[derive(Default)]
struct Entries {
    maps: HashMap<String, Entry>,
    insertion_order: VecDeque<String>,
}

#[derive(Default)]
pub(crate) struct RouteCache(Mutex<Entries>);

impl RouteCache {
    pub(super) fn topology(&self, map: &ProductionMapDefinition) -> Arc<Topology> {
        if map.id.is_empty() || map.nodes.len() > MAX_NODES || map.edges.len() > MAX_EDGES {
            return Arc::default();
        }
        // An ID only locates a candidate. Verify all ordered nodes and edges,
        // including aliases, display names, assignments and Flexo branches.
        // An old reader can replace an entry, but cannot give a newer reader
        // the wrong topology. No traversal or await holds the index lock.
        let mut entries = self.0.lock().unwrap();
        if let Some(entry) = entries.maps.get(&map.id) {
            if entry.nodes == map.nodes && entry.edges == map.edges {
                return entry.topology.clone();
            }
        } else {
            if entries.maps.len() == MAX_MAPS {
                let oldest = entries.insertion_order.pop_front().unwrap();
                entries.maps.remove(&oldest);
            }
            entries.insertion_order.push_back(map.id.clone());
        }
        let topology = Arc::<Topology>::default();
        entries.maps.insert(
            map.id.clone(),
            Entry {
                nodes: map.nodes.clone(),
                edges: map.edges.clone(),
                topology: topology.clone(),
            },
        );
        topology
    }
}
