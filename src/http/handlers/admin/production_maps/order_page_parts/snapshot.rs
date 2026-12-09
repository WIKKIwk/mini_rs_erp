use crate::core::production_map::ProductionMapStorePort;
use crate::db::{
    order_page_snapshot::PageTransaction,
    postgres::canonical_apparatus_service,
    postgres_calculate_order::PostgresCalculateOrderStore,
    postgres_mini_order::PostgresMiniOrderSink,
    postgres_production_map::{
        PostgresProductionMapStore, pending_orders::PostgresPendingOrderStore,
    },
};

pub(super) struct OrderReadSnapshot {
    state: AppState,
    tx: PageTransaction,
    wire_epoch: String,
    wire_revision: u64,
    pub(super) stamp: (String, u64),
}

fn page_db_error(error: sqlx::Error) -> AdminError {
    tracing::error!(%error, "order page snapshot failed");
    production_map_error(ProductionMapError::StoreFailed)
}

impl OrderReadSnapshot {
    pub(super) async fn open(
        state: &AppState,
        view: &str,
        projection: &str,
    ) -> Result<Option<Self>, AdminError> {
        let Some(db) = state.order_page_db.as_ref().filter(|_| {
            view == "orders" && (projection.is_empty() || projection == ORDERS_LIST_PROJECTION)
        }) else {
            return Ok(None);
        };
        let tx = db.begin().await.map_err(page_db_error)?;
        // Capture the process clock before the first SQL snapshot, so a later
        // notification can never label older data with a newer public revision.
        let wire_epoch = state.production_maps.snapshot_epoch().to_string();
        let wire_revision = state.production_maps.snapshot_revision();
        let store = std::sync::Arc::new(PostgresProductionMapStore::new(tx.pool().clone()));
        let stamp = store
            .order_page_stamp()
            .await
            .map_err(production_map_error)?
            .ok_or_else(|| production_map_error(ProductionMapError::StoreFailed))?;
        let mut scoped = state.clone();
        scoped.apparatus = canonical_apparatus_service(tx.pool().clone());
        scoped.production_maps = state
            .production_maps
            .order_page_reader(&stamp.0, stamp.1, &state.apparatus)
            .await
            .with_page_sources(store, scoped.apparatus.clone());
        if scoped.pending_orders.is_some() {
            scoped.pending_orders = Some(std::sync::Arc::new(PostgresPendingOrderStore(
                tx.pool().clone(),
            )));
        }
        scoped.calculate_orders =
            std::sync::Arc::new(PostgresCalculateOrderStore::new(tx.pool().clone()));
        scoped.production_orders =
            std::sync::Arc::new(PostgresMiniOrderSink::new(tx.pool().clone()));
        Ok(Some(Self {
            state: scoped,
            stamp,
            wire_epoch,
            wire_revision,
            tx,
        }))
    }

    pub(super) async fn page(
        &self,
        principal: &Principal,
        query: OrderPageQuery,
        last: bool,
    ) -> Result<Option<serde_json::Value>, AdminError> {
        let result = read_page_at(
            &self.state,
            principal,
            query,
            Some((&self.wire_epoch, self.wire_revision)),
            last.then_some(&self.tx),
        )
        .await;
        if last
            && let Err((status, _)) = &result
            && status.is_client_error()
        {
            // Invalid/stale cursors are expected. Reuse their healthy read-only
            // session so ten simultaneous retries do not reconnect together.
            self.finish().await?;
        }
        result
    }

    pub(super) async fn finish(&self) -> Result<(), AdminError> {
        self.tx.finish().await.map_err(page_db_error)
    }
}

async fn finish_page_reads(tx: Option<&PageTransaction>) -> Result<(), AdminError> {
    if let Some(tx) = tx {
        tx.finish().await.map_err(page_db_error)?;
    }
    Ok(())
}
