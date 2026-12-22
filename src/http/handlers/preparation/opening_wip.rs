use super::cutting_work::{CuttingRollLabel, cutting_master, print_roll};
use super::*;
use crate::core::gscale::models::MaterialReceiptPrintResponse;
use crate::db::postgres_preparation::opening_wip::OpeningRoll;

pub(crate) async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    store(&state)?
        .opening_page(&master.ref_)
        .await
        .map(Json)
        .map_err(error)
}

pub(crate) async fn receive(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(roll): Json<OpeningRoll>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let saved = store(&state)?
        .receive_opening(&master, roll)
        .await
        .map_err(error)?;
    if let Some(warehouse) = saved["warehouse"].as_str() {
        state
            .warehouse_events
            .notify_updated(warehouse, "raw_material_stock");
    }
    state
        .warehouse_events
        .invalidate_preparation_journal(&master.ref_);
    Ok(Json(saved))
}

#[derive(Deserialize)]
pub(crate) struct Cancel {
    barcode: String,
}

pub(crate) async fn cancel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<Cancel>,
) -> Result<Json<Value>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let warehouse = store(&state)?
        .cancel_opening(&master, &input.barcode)
        .await
        .map_err(error)?;
    state
        .warehouse_events
        .notify_updated(&warehouse, "raw_material_stock");
    state
        .warehouse_events
        .invalidate_preparation_journal(&master.ref_);
    Ok(Json(json!({"ok":true})))
}

pub(crate) async fn label(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CuttingRollLabel>,
) -> Result<Json<MaterialReceiptPrintResponse>, ApiError> {
    let master = cutting_master(&state, &headers).await?;
    let label = store(&state)?
        .opening_label(&master.ref_, &input.barcode)
        .await
        .map_err(error)?;
    print_roll(state, label, input).await
}
