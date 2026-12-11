
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryAssetKind {
    RawMaterial,
    FinishedGoods,
    Qolip,
}

impl InventoryAssetKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RawMaterial => "raw_material",
            Self::FinishedGoods => "finished_goods",
            Self::Qolip => "qolip",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, InventoryMovementError> {
        let raw = raw.trim();
        if raw.eq_ignore_ascii_case("raw_material") {
            Ok(Self::RawMaterial)
        } else if raw.eq_ignore_ascii_case("finished_goods") {
            Ok(Self::FinishedGoods)
        } else if raw.eq_ignore_ascii_case("qolip") {
            Ok(Self::Qolip)
        } else {
            Err(InventoryMovementError::InvalidAssetKind)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryLocationKind {
    Warehouse,
    State,
    Transit,
}

impl InventoryLocationKind {
    pub fn parse(raw: &str) -> Result<Self, InventoryMovementError> {
        let raw = raw.trim();
        if raw.eq_ignore_ascii_case("warehouse") {
            Ok(Self::Warehouse)
        } else if raw.eq_ignore_ascii_case("state") {
            Ok(Self::State)
        } else if raw.eq_ignore_ascii_case("transit") {
            Ok(Self::Transit)
        } else {
            Err(InventoryMovementError::InvalidLocation)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryTransferStatus {
    Requested,
    Approved,
    InTransit,
    Received,
    Rejected,
    Cancelled,
}

impl InventoryTransferStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Approved => "approved",
            Self::InTransit => "in_transit",
            Self::Received => "received",
            Self::Rejected => "rejected",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, InventoryMovementError> {
        let raw = raw.trim();
        if raw.eq_ignore_ascii_case("requested") {
            Ok(Self::Requested)
        } else if raw.eq_ignore_ascii_case("approved") {
            Ok(Self::Approved)
        } else if raw.eq_ignore_ascii_case("in_transit") {
            Ok(Self::InTransit)
        } else if raw.eq_ignore_ascii_case("received") {
            Ok(Self::Received)
        } else if raw.eq_ignore_ascii_case("rejected") {
            Ok(Self::Rejected)
        } else if raw.eq_ignore_ascii_case("cancelled") {
            Ok(Self::Cancelled)
        } else {
            Err(InventoryMovementError::InvalidTransferStatus)
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Requested | Self::Approved | Self::InTransit)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryLocationApparatus {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryLocation {
    pub id: String,
    pub kind: InventoryLocationKind,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub warehouse_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub factory_location_id: String,
    pub active: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub apparatus: Vec<InventoryLocationApparatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryLocationRef {
    pub id: String,
    pub kind: InventoryLocationKind,
    pub name: String,
}

impl From<&InventoryLocation> for InventoryLocationRef {
    fn from(location: &InventoryLocation) -> Self {
        Self {
            id: location.id.clone(),
            kind: location.kind,
            name: location.name.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventoryAsset {
    #[serde(default)]
    pub is_metalayzer: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stock_use: Option<InventoryStockUse>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preparation_qr: Option<bool>,
    /// A label assigned by a saved cut, independent of preparation receipt eligibility.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split_output_qr: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paddon_code: Option<String>,
    pub kind: InventoryAssetKind,
    pub asset_ref: String,
    pub custody_warehouse_id: String,
    pub custody_warehouse: String,
    pub item_code: String,
    pub item_name: String,
    pub identifier: String,
    pub qty: f64,
    pub uom: String,
    pub status: String,
    pub physical_location: InventoryLocationRef,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub transfer_id: String,
    pub placement_version: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryStockUse {
    PreparationInput,
    PreparedRoll,
    Other,
}

impl InventoryStockUse {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PreparationInput => "preparation_input",
            Self::PreparedRoll => "prepared_roll",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawMaterialStatePlacement {
    pub barcode: String,
    pub location_id: String,
    pub location_name: String,
    /// Canonical apparatus IDs used by runtime placement validation.
    pub apparatus_ids: Vec<String>,
    /// Display snapshots retained for UI/audit only.
    pub apparatus: Vec<String>,
}

/// The small assignment badge carried by an explicitly requested inventory list.
/// Execution validation and editable details remain separate read/write paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InventoryOrderAssignment {
    #[serde(skip_serializing)]
    pub barcode: String,
    pub order_id: String,
    pub order_label: String,
    pub order_control: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventoryTransferLine {
    pub asset_kind: InventoryAssetKind,
    pub asset_ref: String,
    pub item_code: String,
    pub item_name: String,
    pub identifier: String,
    pub qty: f64,
    pub uom: String,
    pub source_physical_location_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventoryTransfer {
    pub id: String,
    pub source_warehouse_id: String,
    pub source_warehouse: String,
    pub destination_warehouse_id: String,
    pub destination_warehouse: String,
    pub status: InventoryTransferStatus,
    pub note: String,
    pub requested_by_name: String,
    pub approved_by_name: String,
    pub dispatched_by_name: String,
    pub received_by_name: String,
    pub rejected_by_name: String,
    pub cancelled_by_name: String,
    pub created_at_unix: i64,
    pub approved_at_unix: Option<i64>,
    pub dispatched_at_unix: Option<i64>,
    pub received_at_unix: Option<i64>,
    pub rejected_at_unix: Option<i64>,
    pub cancelled_at_unix: Option<i64>,
    pub lines: Vec<InventoryTransferLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_preparation_lots: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct InventoryAssetQuery {
    #[serde(default)]
    pub warehouse_id: String,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub identifier: String,
    #[serde(default)]
    pub asset_kind: Option<InventoryAssetKind>,
    #[serde(default)]
    pub stock_use: Option<InventoryStockUse>,
    #[serde(default)]
    pub include_prepared_paddons: bool,
    #[serde(skip)]
    pub packed_item_groups: Vec<String>,
    /// Legacy wire name: state locations within the actor's warehouse scope,
    /// regardless of who last placed the asset there.
    #[serde(default)]
    pub current_user_states_only: bool,
    #[serde(skip)]
    pub warehouse_only: bool,
    #[serde(default)]
    pub include_order_assignment: bool,
    #[serde(default = "default_asset_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

fn default_asset_limit() -> usize {
    100
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct InventoryTransferQuery {
    #[serde(default)]
    pub direction: String,
    #[serde(default)]
    pub status: String,
    #[serde(default = "default_transfer_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

fn default_transfer_limit() -> usize {
    100
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryAssetSelector {
    pub asset_kind: InventoryAssetKind,
    pub asset_ref: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct InventoryRelocationCreate {
    pub asset_kind: InventoryAssetKind,
    pub asset_ref: String,
    pub physical_location_id: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub idempotency_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct InventoryRelocationBatchCreate {
    pub assets: Vec<InventoryAssetSelector>,
    pub physical_location_id: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub idempotency_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct InventoryReturnBatchCreate {
    pub assets: Vec<InventoryAssetSelector>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub idempotency_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct InventoryTransferCreate {
    pub source_warehouse_id: String,
    pub destination_warehouse_id: String,
    pub assets: Vec<InventoryAssetSelector>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub idempotency_key: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct InventoryTransferAction {
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub idempotency_key: String,
}

#[derive(Debug, Clone)]
pub struct InventoryActor {
    pub principal: Principal,
    pub is_admin: bool,
    pub assigned_warehouses: BTreeSet<String>,
    pub delivery_receipt: Option<InventoryDeliveryReceipt>,
}

#[derive(Debug, Clone)]
pub struct InventoryDeliveryReceipt {
    pub order_id: String,
    pub apparatus_id: String,
    pub asset_ref: String,
    pub source_location_id: String,
    pub destination_location_id: String,
    pub delivered_by: Principal,
}

impl InventoryActor {
    pub fn delivery_receipt_payload(&self) -> serde_json::Value {
        self.delivery_receipt.as_ref().map(|receipt| serde_json::json!({
            "order_id": receipt.order_id,
            "apparatus_id": receipt.apparatus_id,
            "delivered_by": {
                "role": receipt.delivered_by.role,
                "ref": receipt.delivered_by.ref_,
                "name": receipt.delivered_by.display_name,
            },
            "received_by": {
                "role": self.principal.role,
                "ref": self.principal.ref_,
                "name": self.principal.display_name,
            },
        })).unwrap_or_else(|| serde_json::json!({}))
    }
}

impl InventoryActor {
    pub fn new(
        principal: Principal,
        is_admin: bool,
        assigned_warehouses: impl IntoIterator<Item = String>,
    ) -> Self {
        Self {
            principal,
            is_admin,
            delivery_receipt: None,
            assigned_warehouses: assigned_warehouses
                .into_iter()
                .map(|warehouse| warehouse.trim().to_ascii_lowercase())
                .filter(|warehouse| !warehouse.is_empty())
                .collect(),
        }
    }

    pub fn can_manage_warehouse(&self, warehouse: &str) -> bool {
        self.is_admin
            || self
                .assigned_warehouses
                .contains(&warehouse.trim().to_ascii_lowercase())
    }

    pub fn is_assigned_to_warehouse(&self, warehouse: &str) -> bool {
        self.assigned_warehouses
            .contains(&warehouse.trim().to_ascii_lowercase())
    }

    pub fn manages_transfer_internally(
        &self,
        source_warehouse: &str,
        destination_warehouse: &str,
    ) -> bool {
        self.is_assigned_to_warehouse(source_warehouse)
            && self.is_assigned_to_warehouse(destination_warehouse)
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum InventoryMovementError {
    #[error("asset kind is invalid")]
    InvalidAssetKind,
    #[error("asset ref is required")]
    MissingAssetRef,
    #[error("inventory asset not found")]
    AssetNotFound,
    #[error("inventory asset is not available")]
    AssetUnavailable,
    #[error("inventory asset is not physically located in the source warehouse")]
    AssetNotInSourceWarehouse,
    #[error("inventory location is invalid")]
    InvalidLocation,
    #[error("inventory location not found")]
    LocationNotFound,
    #[error("inventory location is inactive")]
    LocationInactive,
    #[error("cross-warehouse relocation requires a transfer")]
    CrossWarehouseRelocation,
    #[error("warehouse is required")]
    MissingWarehouse,
    #[error("warehouse not found")]
    WarehouseNotFound,
    #[error("destination warehouse has no assignee")]
    DestinationWarehouseUnassigned,
    #[error("preparation material is not linked to the destination warehouse")]
    MaterialWarehouseScopeMissing,
    #[error("source and destination warehouses must differ")]
    SameWarehouse,
    #[error("at least one asset is required")]
    MissingAssets,
    #[error("duplicate transfer asset")]
    DuplicateAsset,
    #[error("transfer not found")]
    TransferNotFound,
    #[error("transfer status is invalid")]
    InvalidTransferStatus,
    #[error("transfer transition is invalid")]
    InvalidTransition,
    #[error("warehouse access denied")]
    WarehouseForbidden,
    #[error("idempotency key is required")]
    MissingIdempotencyKey,
    #[error("idempotency key belongs to another operation")]
    IdempotencyConflict,
    #[error("inventory movement store failed")]
    StoreFailed,
}

include!("inventory_movement_store_port.rs");
