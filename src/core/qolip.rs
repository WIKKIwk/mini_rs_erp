mod memory_store;
mod models;
mod catalog;
pub(crate) mod normalize;
mod normalize_qr;
mod ports;
pub mod product_information;
mod service;
mod shared_sets;
mod set_ids;
mod management;
mod reworks;
pub(crate) mod mileage;
#[cfg(test)]
mod service_tests;
#[cfg(test)]
mod rework_tests;

pub use memory_store::MemoryQolipStore;
pub use catalog::{QolipCatalogEntry, QolipCatalogPosition};
pub use models::{
    QolipBlock, QolipCellQr, QolipCellQrInput, QolipCheckout, QolipCheckoutCreate,
    QolipCheckoutReturn, QolipError, QolipLocation, QolipLocationMove, QolipLocationMoveBatch,
    QolipLocationUpsert, QolipOrderStartPreparation, QolipProduct, QolipProductSpec,
    QolipProductSpecBatchUpsert, QolipProductSpecDelete, QolipProductSpecUpsert,
    QolipProductTransfer, QolipReturnHolds,
};
pub use normalize::role_code;
pub use normalize_qr::qolip_scan_code_from_qr;
pub use ports::QolipStorePort;
pub use service::{QolipService, selected_product_specs};
pub use shared_sets::{QolipSetProduct, QolipSetReuse, QolipSetSnapshot};
pub use management::{QolipRecipe, QolipManagedSet, QolipMoldDraft, QolipSetCreate, QolipSetEdit, QolipSetRename, QolipProductMoldEdit, QolipProductMoldEdits};
pub(crate) use shared_sets::candidate_codes;
pub use reworks::{QolipRework, QolipReworkSend, QolipReworkReturn};
pub use mileage::{QolipMileage, QolipMileageCycle};

pub mod paddons;
pub use paddons::{QolipStorageAction,QolipStorageQuery,QolipStorageError};
