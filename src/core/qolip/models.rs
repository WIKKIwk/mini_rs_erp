use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QolipBlock {
    pub name: String,
    pub warehouse: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QolipProduct {
    #[serde(default)]
    pub is_extension: bool,
    #[serde(default)]
    pub qolip_set_id: String,
    #[serde(default)]
    pub warehouse: String,
    pub code: String,
    pub name: String,
    pub item_group: String,
    #[serde(default)]
    pub customer_names: Vec<String>,
    pub qolip_code: String,
    #[serde(default)]
    pub first_qolip_code: String,
    pub size: i32,
    #[serde(default)]
    pub color: String,
    pub has_qolip_spec: bool,
    #[serde(default)]
    pub is_in_use: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unavailable_reason: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub in_use_source: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QolipProductSpec {
    #[serde(default)]
    pub is_extension: bool,
    #[serde(default)]
    pub qolip_set_id: String,
    #[serde(default)]
    pub warehouse: String,
    pub item_code: String,
    pub item_name: String,
    pub item_group: String,
    pub qolip_code: String,
    pub size: i32,
    #[serde(default)]
    pub color: String,
    pub created_by_role: String,
    pub created_by_ref: String,
    pub created_by_name: String,
}

impl QolipProductSpec {
    pub fn set_id(&self) -> String {
        if !self.qolip_set_id.trim().is_empty() {
            return self.qolip_set_id.trim().to_string();
        }
        let item = self.item_code.trim().to_lowercase();
        format!("legacy:{}:{}:{}", item.chars().count(), item, self.warehouse.trim().to_lowercase())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QolipProductSpecUpsert {
    #[serde(default)]
    pub warehouse: String,
    #[serde(default)]
    pub item_code: String,
    #[serde(default)]
    pub item_name: String,
    #[serde(default)]
    pub item_group: String,
    #[serde(default)]
    pub qolip_code: String,
    #[serde(default)]
    pub previous_qolip_code: String,
    #[serde(default)]
    pub size: i32,
    #[serde(default)]
    pub color: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QolipProductSpecBatchUpsert {
    #[serde(default)]
    pub specs: Vec<QolipProductSpecUpsert>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QolipProductSpecDelete {
    #[serde(default)]
    pub qolip_codes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QolipProductTransfer {
    #[serde(default)]
    pub request_id: String,
    #[serde(default)]
    pub from_item_code: String,
    #[serde(default)]
    pub to_item_code: String,
    #[serde(default)]
    pub qolip_codes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QolipLocation {
    pub id: String,
    pub block: String,
    pub warehouse: String,
    pub item_code: String,
    pub item_name: String,
    pub qolip_code: String,
    pub size: i32,
    pub quantity: i32,
    pub row_letter: String,
    pub column_number: Option<i32>,
    pub location_label: String,
    pub created_by_role: String,
    pub created_by_ref: String,
    pub created_by_name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QolipCellQr {
    pub id: String,
    pub block: String,
    pub warehouse: String,
    pub row_letter: String,
    pub column_number: i32,
    pub location_label: String,
    pub qr_payload: String,
    pub created_by_role: String,
    pub created_by_ref: String,
    pub created_by_name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QolipCellQrInput {
    #[serde(default)]
    pub block: String,
    #[serde(default)]
    pub warehouse: String,
    #[serde(default)]
    pub row_letter: String,
    #[serde(default)]
    pub column_number: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QolipCheckout {
    pub id: String,
    pub location_id: String,
    pub block: String,
    pub warehouse: String,
    pub item_code: String,
    pub item_name: String,
    #[serde(default)]
    pub item_group: String,
    pub qolip_code: String,
    pub size: i32,
    pub quantity: i32,
    pub row_letter: String,
    pub column_number: Option<i32>,
    pub location_label: String,
    pub issued_to_ref: String,
    pub issued_to_name: String,
    pub status: String,
    pub issued_by_role: String,
    pub issued_by_ref: String,
    pub issued_by_name: String,
    pub issued_at: String,
}

#[derive(Debug, Default, Serialize)]
pub struct QolipReturnHolds {
    pub apparatus_names: Vec<String>,
    pub blocked: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QolipOrderStartPreparation {
    pub spec: QolipProductSpec,
    pub checkout: Option<QolipCheckout>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QolipCheckoutCreate {
    #[serde(default)]
    pub location_id: String,
    #[serde(default)]
    pub quantity: i32,
    #[serde(default)]
    pub worker_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QolipCheckoutReturn {
    #[serde(default)]
    pub checkout_id: String,
    #[serde(default)]
    pub row_letter: String,
    #[serde(default)]
    pub column_number: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QolipLocationMove {
    #[serde(default)]
    pub location_id: String,
    #[serde(default)]
    pub block: String,
    #[serde(default)]
    pub warehouse: String,
    #[serde(default)]
    pub quantity: i32,
    #[serde(default)]
    pub row_letter: String,
    #[serde(default)]
    pub column_number: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QolipLocationMoveBatch {
    #[serde(default)]
    pub moves: Vec<QolipLocationMove>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QolipLocationUpsert {
    #[serde(default)]
    pub block: String,
    #[serde(default)]
    pub warehouse: String,
    #[serde(default)]
    pub item_code: String,
    #[serde(default)]
    pub item_name: String,
    #[serde(default)]
    pub item_group: String,
    #[serde(default)]
    pub qolip_code: String,
    #[serde(default)]
    pub size: i32,
    #[serde(default)]
    pub quantity: i32,
    #[serde(default)]
    pub row_letter: String,
    #[serde(default)]
    pub column_number: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum QolipError {
    #[error("set name must contain 1 to 160 characters")]
    InvalidSetName,
    #[error("set name already exists")]
    SetNameConflict,
    #[error("qolip set changed; confirm the current complete set")]
    SetChanged,
    #[error("qolip identifier resolves to more than one set")]
    SetAmbiguous,
    #[error("qolip access denied")]
    AccessDenied,
    #[error("qolip product transfer conflicts with current state")]
    ProductTransferConflict,
    #[error("block is required")]
    MissingBlock,
    #[error("item is required")]
    MissingItem,
    #[error("product not found")]
    ProductNotFound,
    #[error("item group is required")]
    MissingItemGroup,
    #[error("qolip code is required")]
    MissingQolipCode,
    #[error("qolip code not found")]
    QolipCodeNotFound,
    #[error("qolip code does not match item")]
    QolipCodeMismatch,
    #[error("combo_qolip_required")]
    ComboQolipRequired,
    #[error("qolip code already exists")]
    QolipCodeConflict,
    #[error("all 100 Panton colors are already assigned")]
    PantonLimitExceeded,
    #[error("qolip history prevents changing its identity")]
    QolipHistoryLocked,
    #[error("qolip is stored in a paddon")]
    QolipInPaddon,
    #[error("qolip is archived")]
    QolipArchived,
    #[error("qolip is in peredelka")]
    QolipInRework,
    #[error("qolip is in an inventory transfer")]
    QolipInTransfer,
    #[error("qolip peredelka transition conflicts with current state")]
    ReworkConflict,
    #[error("qolip peredelka request id was reused with different input")]
    ReworkRequestConflict,
    #[error("qolip is in use")]
    QolipInUse,
    #[error("qolip must be checked out to a worker before order start")]
    CheckoutRequired,
    #[error("qolip is checked out to another worker")]
    CheckoutAssignedToAnotherWorker,
    #[error("size is required")]
    InvalidSize,
    #[error("a mold color is required")]
    InvalidColor,
    #[error("quantity is required")]
    InvalidQuantity,
    #[error("location is invalid")]
    InvalidLocation,
    #[error("location not found")]
    LocationNotFound,
    #[error("worker is required")]
    MissingWorker,
    #[error("worker not found")]
    WorkerNotFound,
    #[error("insufficient stock")]
    InsufficientStock,
    #[error("checkout not found")]
    CheckoutNotFound,
    #[error("checkout not returnable")]
    CheckoutNotReturnable,
    #[error("cell qr not found")]
    CellQrNotFound,
    #[error("location identity mismatch")]
    LocationIdentityMismatch,
    #[error("qolip store failed")]
    StoreFailed,
}
