use async_trait::async_trait;

use super::models::{
    CreateMaterialReceiptDraftInput, MaterialReceiptDraft, RawMaterialStockDeleteInput,
    RawMaterialStockEntry, RawMaterialStockUpdateInput, ScaleDriverPrintRequest,
    ScaleDriverPrintResponse,
};

#[async_trait]
pub trait MaterialReceiptStorePort: Send + Sync {
    async fn create_material_receipt_draft(
        &self,
        input: CreateMaterialReceiptDraftInput,
    ) -> Result<MaterialReceiptDraft, GscalePortError>;

    async fn material_receipt_by_barcode(
        &self,
        _barcode: &str,
    ) -> Result<Option<MaterialReceiptDraft>, GscalePortError> {
        Ok(None)
    }

    async fn raw_material_stock_by_barcode(
        &self,
        _barcode: &str,
    ) -> Result<Option<RawMaterialStockEntry>, GscalePortError> {
        Ok(None)
    }

    /// Keys are the caller's trimmed barcodes, including their original spelling.
    async fn raw_material_stock_by_barcodes(
        &self,
        barcodes: &[String],
    ) -> Result<std::collections::BTreeMap<String, RawMaterialStockEntry>, GscalePortError> {
        let mut result = std::collections::BTreeMap::new();
        for barcode in barcodes {
            if let Some(stock) = self.raw_material_stock_by_barcode(barcode).await? {
                result.insert(barcode.clone(), stock);
            }
        }
        Ok(result)
    }

    /// Mark a roll without changing its quantity, reservation or stock status.
    async fn mark_raw_material_metalayzer(
        &self,
        _barcode: &str,
        _warehouses: &[String],
    ) -> Result<RawMaterialStockEntry, GscalePortError> {
        Err(GscalePortError::NotConfigured(
            "metalayzer is not configured".to_string(),
        ))
    }

    /// List marked stock only within the principal's assigned warehouses.
    async fn metalayzer_materials(
        &self,
        _warehouses: &[String],
        _after_id: &str,
        _limit: usize,
    ) -> Result<Vec<RawMaterialStockEntry>, GscalePortError> {
        Err(GscalePortError::NotConfigured(
            "metalayzer is not configured".to_string(),
        ))
    }

    async fn raw_material_stock(
        &self,
        _warehouse: &str,
        _limit: usize,
    ) -> Result<Vec<RawMaterialStockEntry>, GscalePortError> {
        Ok(Vec::new())
    }

    async fn update_raw_material_stock(
        &self,
        _input: RawMaterialStockUpdateInput,
    ) -> Result<RawMaterialStockEntry, GscalePortError> {
        Err(GscalePortError::NotConfigured(
            "raw material stock update is not configured".to_string(),
        ))
    }

    async fn soft_delete_raw_material_stock(
        &self,
        _input: RawMaterialStockDeleteInput,
    ) -> Result<RawMaterialStockEntry, GscalePortError> {
        Err(GscalePortError::NotConfigured(
            "raw material stock delete is not configured".to_string(),
        ))
    }

    async fn mark_raw_material_stock_in_use(
        &self,
        _barcodes: &[String],
        _order_id: &str,
    ) -> Result<Vec<RawMaterialStockEntry>, GscalePortError> {
        Ok(Vec::new())
    }

    async fn mark_raw_material_stock_consumed(
        &self,
        _barcodes: &[String],
        _order_id: &str,
    ) -> Result<Vec<RawMaterialStockEntry>, GscalePortError> {
        Ok(Vec::new())
    }

    async fn submit_stock_entry_draft(&self, name: &str) -> Result<(), GscalePortError>;

    async fn delete_stock_entry_draft(&self, name: &str) -> Result<(), GscalePortError>;
}

#[async_trait]
pub trait ScaleDriverPort: Send + Sync {
    async fn print_material_receipt(
        &self,
        request: ScaleDriverPrintRequest,
    ) -> Result<ScaleDriverPrintResponse, GscalePortError>;
}

pub trait EpcSource: Send + Sync {
    fn next_epc(&self) -> String;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GscalePortError {
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("not configured: {0}")]
    NotConfigured(String),
    #[error("store write failed: {0}")]
    StoreWrite(String),
    #[error("driver request failed: {0}")]
    Driver(String),
}
