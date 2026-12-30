use axum::Json;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, Method, StatusCode};
use serde::Serialize;

use crate::app::AppState;
use crate::core::authz::Capability;
use crate::core::gscale::ProgressLabelPrintRequest;
use crate::core::qolip::{
    QolipBlock, QolipCellQrInput, QolipCheckoutCreate, QolipCheckoutReturn, QolipError,
    QolipLocationMove, QolipLocationMoveBatch, QolipLocationUpsert, QolipProduct,
    QolipProductSpecBatchUpsert, QolipProductSpecDelete, QolipProductSpecUpsert,
};
use crate::core::warehouses::{WarehouseDeleteRequest, WarehouseUpsert};

mod paddons;
pub use paddons::{
    archive, archive_action, paddon_action, paddon_detail, paddon_molds, paddon_qr_print,
    paddons, storage_revision,
};
// Enrich already-authorized rows only. Preserve the original inventory identity
// used for moves, returns, and pre-existing mobile clients.
async fn with_molds(state: &AppState, rows: impl Serialize) -> Result<serde_json::Value, QolipError> {
    let mut values = serde_json::to_value(rows).map_err(|_| QolipError::StoreFailed)?;
    let entries = values.as_array_mut().ok_or(QolipError::StoreFailed)?;
    let codes = entries.iter().filter_map(|row| row["qolip_code"].as_str().map(str::to_owned)).collect::<Vec<_>>();
    let contexts = state.qolip.mold_context(&codes).await?;
    for row in entries {
        let key = row["qolip_code"].as_str().unwrap_or_default().trim().to_lowercase();
        if let Some(mold) = contexts.get(&key) { row["mold"] = mold.clone(); }
    }
    Ok(values)
}

mod support;
pub(crate) mod samples;
mod order_products;
mod product_transfer;
mod shared_sets;
mod management;
mod reworks;
mod mileage;
mod catalog;
mod catalog_delta;
mod product_information;

pub use order_products::order_products;
pub use product_transfer::product_transfer;
pub use shared_sets::shared_sets;
pub use management::{sets, create_set, rename_set, product_molds};
pub use reworks::{reworks, send_reworks, return_reworks};
pub use mileage::mileage;
pub use catalog::{catalog_cover_image, catalog_page, catalog_detail};
pub use product_information::{
    MAX_PRODUCT_INFORMATION_BODY, archive_paddon_attachment, archive_paddon_information,
    paddon_attachment, paddon_information, product_attachment, product_information,
    save_archive_paddon_information, save_paddon_information, save_product_information,
};

use self::support::*;
pub use self::support::{
    QolipBlockUpdate, QolipBlockUpsert, QolipCellQrLookupQuery, QolipCellQrPrintRequest,
    QolipCheckoutsQuery, QolipCodeQrPrintRequest, QolipErrorResponse, QolipSearchQuery,
};

#[derive(Serialize)]
struct QolipProductResponse {
    #[serde(flatten)]
    product: QolipProduct,
    #[serde(skip_serializing_if = "String::is_empty")]
    order_image_order_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    cover_image_url: String,
}

include!("qolip_parts/part_01.rs");
include!("qolip_parts/part_02.rs");
