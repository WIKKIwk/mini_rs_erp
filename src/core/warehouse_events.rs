use serde::Serialize;
use tokio::sync::broadcast;

const WAREHOUSE_EVENT_CAPACITY: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WarehouseEvent {
    pub event: String,
    pub warehouse: String,
    pub reason: String,
}

#[derive(Clone)]
pub struct WarehouseEventHub {
    tx: broadcast::Sender<WarehouseEvent>,
    inventory_tx: broadcast::Sender<()>,
    preparation_journal_tx: broadcast::Sender<String>,
    preparation_cutting_tx: broadcast::Sender<Option<i64>>,
}

impl Default for WarehouseEventHub {
    fn default() -> Self {
        Self::new()
    }
}

impl WarehouseEventHub {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(WAREHOUSE_EVENT_CAPACITY);
        let (inventory_tx, _) = broadcast::channel(WAREHOUSE_EVENT_CAPACITY);
        let (preparation_journal_tx, _) = broadcast::channel(WAREHOUSE_EVENT_CAPACITY);
        let (preparation_cutting_tx, _) = broadcast::channel(WAREHOUSE_EVENT_CAPACITY);
        Self { tx, inventory_tx, preparation_journal_tx, preparation_cutting_tx }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<WarehouseEvent> {
        self.tx.subscribe()
    }

    pub fn subscribe_inventory(&self) -> broadcast::Receiver<()> {
        self.inventory_tx.subscribe()
    }

    pub fn invalidate_inventory(&self) {
        let _ = self.inventory_tx.send(());
    }

    pub(crate) fn subscribe_preparation_cutting(&self) -> broadcast::Receiver<Option<i64>> {
        self.preparation_cutting_tx.subscribe()
    }

    pub(crate) fn invalidate_preparation_cutting(&self, team: Option<i64>) {
        let _ = self.preparation_cutting_tx.send(team);
    }

    pub(crate) fn subscribe_preparation_journal(&self) -> broadcast::Receiver<String> {
        self.preparation_journal_tx.subscribe()
    }

    pub(crate) fn invalidate_preparation_journal(&self, owner: &str) {
        let _ = self.preparation_journal_tx.send(owner.to_owned());
    }

    pub fn notify_updated(&self, warehouse: &str, reason: &str) {
        let warehouse = warehouse.trim();
        if warehouse.is_empty() {
            return;
        }
        let _ = self.tx.send(WarehouseEvent {
            event: "warehouse.updated".to_string(),
            warehouse: warehouse.to_string(),
            reason: reason.trim().to_string(),
        });
        self.invalidate_inventory();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn warehouse_event_hub_broadcasts_updates() {
        let hub = WarehouseEventHub::new();
        let mut rx = hub.subscribe();

        hub.notify_updated("Kalidor", "raw_material_stock");

        let event = rx.recv().await.expect("event");
        assert_eq!(event.event, "warehouse.updated");
        assert_eq!(event.warehouse, "Kalidor");
        assert_eq!(event.reason, "raw_material_stock");
    }
}
