#[path = "capacity/memory_store.rs"]
mod capacity;
#[path = "catalog/memory_store.rs"]
mod maps;
#[path = "materials/memory_store.rs"]
mod materials;
mod queue;
#[path = "progress_session/runs.rs"]
mod runs;
mod state;
mod temporary_pause;
mod transfers;
mod warehouse_wip;

use super::*;

use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

use async_trait::async_trait;

use crate::core::apparatus_standard::ApparatusId;

pub use state::MemoryProductionMapStore;

include!("memory_store_parts/maps.rs");

include!("memory_store_parts/progress_batches_for_audit.rs");

include!("memory_store_parts/opening_wip_by_idempotency_key.rs");

include!("memory_store_parts/receive_finished_goods_batch.rs");

#[cfg(test)]
impl MemoryProductionMapStore {
    // Model audit input in source order, including malformed IDs that normal writes merge.
    pub(super) async fn seed_audit_rows(
        &self,
        sessions: impl IntoIterator<Item = OrderRunSession>,
        batches: impl IntoIterator<Item = OrderProgressBatch>,
    ) {
        let mut runs = self.order_run_sessions.write().await;
        for (i, session) in sessions.into_iter().enumerate() {
            runs.insert(format!("{i:08}"), session);
        }
        drop(runs);
        let mut rows = self.order_progress_batches.write().await;
        for (i, batch) in batches.into_iter().enumerate() {
            rows.insert(format!("{i:08}"), batch);
        }
    }
}
