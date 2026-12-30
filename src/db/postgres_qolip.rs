use async_trait::async_trait;
use sqlx::PgPool;

use crate::core::auth::models::Principal;
use crate::core::qolip::product_information::{
    InformationTarget, PaddonInformationTarget, ProductAttachment, ProductInformation, ProductInformationEdit,
    ProductInformationStatus,
};
use crate::core::qolip::{
    QolipBlock, QolipCellQr, QolipCheckout, QolipError, QolipLocation, QolipLocationMove,
    QolipProduct, QolipProductSpec, QolipStorePort,
};

pub(crate) mod paddons;
mod catalog;
pub(crate) mod samples;
mod catalog_page;
mod cell_qr;
mod checkouts;
mod locations;
mod order_products;
mod product_by_code;
mod product_information;
mod product_transfer;
mod shared_sets;
mod management;
pub(crate) mod reworks;
pub(crate) mod mileage;
mod catalog_locations;
mod rows;

use self::catalog::{
    delete_product_specs, load_all_blocks, load_assigned_blocks, load_assigned_warehouses,
    load_catalog_image_refs, load_product_spec, load_product_spec_by_qolip_code,
    load_product_specs, load_products, rename_block as rename_qolip_block, save_product_spec,
    save_product_specs,
};
use self::cell_qr::{load_cell_qr_by_payload, save_cell_qr};
use self::checkouts::{
    load_checkout_by_id, load_checkouts, load_open_checkout_by_qolip_code,
    load_open_checkouts_for_worker, return_checkout_to_location, save_checkout,
};
pub(crate) use self::checkouts::{return_stopped_session_checkouts_tx, save_checkout_tx};
use self::locations::{
    load_location_by_id, load_location_by_qolip_code, load_locations, move_location_to_cell,
    move_locations_to_cells, save_location,
};

#[derive(Clone)]
pub struct PostgresQolipStore {
    pool: PgPool,
}

impl PostgresQolipStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl QolipStorePort for PostgresQolipStore {
    async fn unavailable_molds(
        &self,
        codes: &[String],
    ) -> Result<std::collections::BTreeMap<String, String>, QolipError> {
        if codes.is_empty() {
            return Ok(std::collections::BTreeMap::new());
        }
        let keys: Vec<_> = codes.iter().map(|code| code.trim().to_lowercase()).collect();
        let rows = sqlx::query_as::<_, (String, String)>(concat!(
            "SELECT code_key, reason FROM (",
            include_str!("postgres_qolip/unavailable_molds.sql"),
            ") unavailable WHERE code_key = ANY($1)"
        ))
        .bind(keys)
        .fetch_all(&self.pool)
        .await
        .map_err(reworks::storage_error)?;
        Ok(rows.into_iter().collect())
    }

    async fn placement_products(
        &self,
        query: &str,
        limit: usize,
        warehouse: &str,
    ) -> Result<Vec<QolipProduct>, QolipError> {
        let allowed = [warehouse.to_owned()];
        catalog::load_products_inner(
            &self.pool, query, Some(limit as i64), true, Some(&allowed), None, true,
        ).await
    }
    async fn qolip_storage_states(&self, codes: &[String]) -> Result<std::collections::BTreeMap<String, String>, QolipError> {
        let rows = sqlx::query_as::<_, (String, String)>(
            "SELECT code_key, state FROM (
                SELECT lower(btrim(code)) AS code_key,
                       COALESCE(NULLIF(public.mini_qolip_storage_state(code), ''),
                           CASE WHEN EXISTS (
                               SELECT 1 FROM mini_qolip_locations l
                               WHERE lower(btrim(l.qolip_code))=lower(btrim(code))
                                 AND btrim(l.inventory_transfer_id) <> ''
                           ) THEN 'transfer' END) AS state
                FROM unnest($1::text[]) AS requested(code)
             ) storage WHERE state IS NOT NULL",
        )
        .bind(codes)
        .fetch_all(&self.pool)
        .await
        .map_err(reworks::storage_error)?;
        Ok(rows.into_iter().collect())
    }
    async fn storage_read(&self,kind:&str,query:&crate::core::qolip::QolipStorageQuery,allowed:Option<&[String]>) -> Result<serde_json::Value,crate::core::qolip::QolipStorageError> { paddons::read(&self.pool,kind,query,allowed).await }
    async fn storage_action(&self,input:&crate::core::qolip::QolipStorageAction,archive:bool,principal:&Principal,allowed:Option<&[String]>) -> Result<serde_json::Value,crate::core::qolip::QolipStorageError> { paddons::action(&self.pool,input,archive,principal,allowed).await }

    async fn active_rework_codes(&self, codes: &[String]) -> Result<Vec<String>, QolipError> { reworks::active_codes(&self.pool, codes).await }
    async fn reworks(&self, status: &str, allowed: Option<&[String]>) -> Result<Vec<crate::core::qolip::QolipRework>, QolipError> { reworks::list(&self.pool, status, allowed).await }
    async fn send_reworks(&self, input: &crate::core::qolip::QolipReworkSend, principal: &Principal, allowed: Option<&[String]>) -> Result<Vec<crate::core::qolip::QolipRework>, QolipError> { reworks::send(&self.pool, input, principal, allowed).await }
    async fn return_reworks(&self, input: &crate::core::qolip::QolipReworkReturn, principal: &Principal, allowed: Option<&[String]>) -> Result<Vec<crate::core::qolip::QolipRework>, QolipError> { reworks::receive(&self.pool, input, principal, allowed).await }
    async fn mileage(&self, code: &str) -> Result<crate::core::qolip::QolipMileage, QolipError> { mileage::read(&self.pool, code).await }

    async fn catalog_codes_for_molds(&self, codes: &[String]) -> Result<Vec<String>, QolipError> {
        let codes = codes.iter().map(|code| code.trim().to_lowercase()).collect::<Vec<_>>();
        sqlx::query_scalar::<_, String>(r#"
            SELECT DISTINCT item_code FROM (
                SELECT item_code FROM mini_qolip_effective_product_molds WHERE lower(qolip_code) = ANY($1)
                UNION SELECT item_code FROM mini_qolip_locations WHERE lower(qolip_code) = ANY($1)
                UNION SELECT item_code FROM mini_qolip_checkouts WHERE lower(qolip_code) = ANY($1) AND lower(status) = 'open'
            ) affected WHERE btrim(item_code) <> ''
        "#).bind(codes).fetch_all(&self.pool).await.map_err(|_| QolipError::StoreFailed)
    }
    async fn catalog_page(
        &self, query: &str, limit: usize,
        after: Option<&crate::core::qolip::QolipCatalogPosition>,
        allowed: Option<&[String]>,
    ) -> Result<Vec<crate::core::qolip::QolipCatalogEntry>, QolipError> {
        catalog_page::load(&self.pool, query, limit, after, allowed).await
    }

    async fn catalog_detail(
        &self, item_code: &str, allowed: Option<&[String]>,
    ) -> Result<Vec<QolipProduct>, QolipError> {
        catalog::load_products_inner(&self.pool, "", None, true, allowed, Some(item_code), false).await
    }

    async fn product_information_statuses(
        &self,
        codes: &[String],
    ) -> Result<std::collections::HashMap<String, ProductInformationStatus>, QolipError> {
        product_information::statuses(&self.pool, codes).await
    }

    async fn information(&self, target: InformationTarget<'_>) -> Result<ProductInformation, QolipError> {
        product_information::read(&self.pool, target).await
    }

    async fn save_information(
        &self,
        target: InformationTarget<'_>,
        edit: ProductInformationEdit,
        principal: &Principal,
    ) -> Result<Option<ProductInformation>, QolipError> {
        product_information::save(&self.pool, target, edit, principal).await
    }

    async fn information_attachment(
        &self,
        target: InformationTarget<'_>,
        revision: i64,
    ) -> Result<Option<ProductAttachment>, QolipError> {
        product_information::attachment(&self.pool, target, revision).await
    }

    async fn ensure_paddon_information_access(
        &self,
        target: PaddonInformationTarget<'_>,
        allowed: Option<&[String]>,
    ) -> Result<(), crate::core::qolip::QolipStorageError> {
        paddons::ensure_paddon_information_access(&self.pool, target, allowed).await
    }

    async fn next_set_id(&self) -> Result<String, QolipError> {
        sqlx::query_scalar("SELECT public.mini_qolip_next_set_id()")
            .fetch_one(&self.pool)
            .await
            .map_err(|_| QolipError::StoreFailed)
    }
    async fn managed_sets(&self, allowed: Option<&[String]>) -> Result<Vec<crate::core::qolip::QolipManagedSet>, QolipError> {
        management::list(&self.pool, allowed).await
    }
    async fn rename_set(&self, input: &crate::core::qolip::QolipSetRename, principal: &Principal, allowed: Option<&[String]>) -> Result<crate::core::qolip::QolipManagedSet, QolipError> {
        management::rename_set(&self.pool, input, principal, allowed).await
    }
    async fn create_set(&self, input: &crate::core::qolip::QolipSetCreate, principal: &Principal, allowed: &[String]) -> Result<crate::core::qolip::QolipManagedSet, QolipError> {
        management::create_set(&self.pool, input, principal, allowed).await
    }
    async fn edit_set(&self, input: &crate::core::qolip::QolipSetEdit, principal: &Principal, allowed: Option<&[String]>) -> Result<crate::core::qolip::QolipManagedSet, QolipError> {
        management::edit_set(&self.pool, input, principal, allowed).await
    }
    async fn edit_product_molds(&self, input: &crate::core::qolip::QolipProductMoldEdits, principal: &Principal, allowed: Option<&[String]>) -> Result<(), QolipError> {
        management::edit_products(&self.pool, input, principal, allowed).await
    }
    async fn product_by_code(&self, item_code: &str) -> Result<Option<QolipProduct>, QolipError> {
        product_by_code::load(&self.pool, item_code).await
    }
    async fn resolve_shared_set(&self, identifier: &str) -> Result<Option<crate::core::qolip::QolipSetSnapshot>, QolipError> {
        shared_sets::resolve(&self.pool, identifier).await
    }
    async fn linked_product_specs(&self, item_code: &str) -> Result<Vec<QolipProductSpec>, QolipError> {
        shared_sets::linked_specs(&self.pool, item_code).await
    }
    async fn save_recipe(&self, input: &crate::core::qolip::QolipRecipe, principal: &Principal, allowed: Option<&[String]>) -> Result<Vec<QolipProductSpec>, QolipError> {
        management::save_recipe(&self.pool, input, principal, allowed).await
    }

    async fn reuse_shared_set(&self, set_id: &str, item_code: &str, fingerprint: &str, principal: &Principal, allowed: &[String]) -> Result<crate::core::qolip::QolipSetSnapshot, QolipError> {
        shared_sets::reuse(&self.pool, set_id, item_code, fingerprint, principal, allowed).await
    }
    async fn transfer_product_specs(
        &self,
        input: &crate::core::qolip::QolipProductTransfer,
        principal: &Principal,
        allowed_warehouses: &[String],
    ) -> Result<Vec<QolipProductSpec>, QolipError> {
        product_transfer::transfer(&self.pool, input, principal, allowed_warehouses).await
    }
    async fn order_products(&self, item_codes: &[String]) -> Result<Vec<QolipProduct>, QolipError> {
        order_products::load(&self.pool, item_codes).await
    }
    async fn order_product_readiness(&self, item_codes: &[String], warehouses: &[String]) -> Result<std::collections::BTreeMap<String, bool>, QolipError> {
        order_products::readiness(&self.pool, item_codes, warehouses).await
    }

    async fn assigned_warehouses(&self, principal: &Principal) -> Result<Vec<String>, QolipError> {
        load_assigned_warehouses(&self.pool, principal).await
    }

    async fn assigned_blocks(&self, principal: &Principal) -> Result<Vec<QolipBlock>, QolipError> {
        load_assigned_blocks(&self.pool, principal).await
    }

    async fn all_blocks(&self) -> Result<Vec<QolipBlock>, QolipError> {
        load_all_blocks(&self.pool).await
    }

    async fn rename_block(
        &self,
        block: &str,
        new_block: &str,
        warehouse: &str,
    ) -> Result<QolipBlock, QolipError> {
        rename_qolip_block(&self.pool, block, new_block, warehouse).await
    }

    async fn products(
        &self,
        query: &str,
        limit: usize,
        with_qolip_only: bool,
        allowed_warehouses: Option<&[String]>,
    ) -> Result<Vec<QolipProduct>, QolipError> {
        load_products(&self.pool, query, limit, with_qolip_only, allowed_warehouses).await
    }

    async fn catalog_image_refs(
        &self,
        item_codes: &[String],
    ) -> Result<Vec<(String, String, String)>, QolipError> {
        load_catalog_image_refs(&self.pool, item_codes).await
    }

    async fn product_spec(&self, item_code: &str) -> Result<Option<QolipProductSpec>, QolipError> {
        load_product_spec(&self.pool, item_code).await
    }

    async fn product_specs(&self, item_code: &str) -> Result<Vec<QolipProductSpec>, QolipError> {
        load_product_specs(&self.pool, item_code).await
    }

    async fn product_spec_by_qolip_code(
        &self,
        qolip_code: &str,
    ) -> Result<Option<QolipProductSpec>, QolipError> {
        load_product_spec_by_qolip_code(&self.pool, qolip_code).await
    }

    async fn active_product_spec_by_qolip_code(
        &self,
        qolip_code: &str,
    ) -> Result<Option<QolipProductSpec>, QolipError> {
        catalog::load_active_product_spec_by_qolip_code(&self.pool, qolip_code).await
    }

    async fn put_product_spec(
        &self,
        spec: QolipProductSpec,
    ) -> Result<QolipProductSpec, QolipError> {
        save_product_spec(&self.pool, spec).await
    }

    async fn put_product_specs(
        &self,
        specs: Vec<QolipProductSpec>,
    ) -> Result<Vec<QolipProductSpec>, QolipError> {
        save_product_specs(&self.pool, specs).await
    }

    async fn rename_product_spec(
        &self,
        previous_qolip_code: &str,
        spec: QolipProductSpec,
    ) -> Result<QolipProductSpec, QolipError> {
        catalog::rename_product_spec(&self.pool, previous_qolip_code, spec).await
    }

    async fn delete_product_specs(&self, qolip_codes: &[String]) -> Result<usize, QolipError> {
        delete_product_specs(&self.pool, qolip_codes).await
    }

    async fn locations(&self, block: &str) -> Result<Vec<QolipLocation>, QolipError> {
        load_locations(&self.pool, block).await
    }

    async fn put_location(&self, location: QolipLocation) -> Result<QolipLocation, QolipError> {
        save_location(&self.pool, location).await
    }

    async fn get_or_create_cell_qr(&self, cell: QolipCellQr) -> Result<QolipCellQr, QolipError> {
        save_cell_qr(&self.pool, cell).await
    }

    async fn location_by_id(&self, location_id: &str) -> Result<Option<QolipLocation>, QolipError> {
        load_location_by_id(&self.pool, location_id).await
    }

    async fn location_by_qolip_code(
        &self,
        qolip_code: &str,
    ) -> Result<Option<QolipLocation>, QolipError> {
        load_location_by_qolip_code(&self.pool, qolip_code).await
    }

    async fn issue_checkout(&self, checkout: QolipCheckout) -> Result<QolipCheckout, QolipError> {
        save_checkout(&self.pool, checkout).await
    }

    async fn open_checkout_by_qolip_code(
        &self,
        qolip_code: &str,
    ) -> Result<Option<QolipCheckout>, QolipError> {
        load_open_checkout_by_qolip_code(&self.pool, qolip_code).await
    }

    async fn checkouts(
        &self,
        block: Option<&str>,
        allowed_blocks: Option<&[String]>,
        status: &str,
        limit: usize,
    ) -> Result<Vec<QolipCheckout>, QolipError> {
        load_checkouts(&self.pool, block, allowed_blocks, status, limit).await
    }

    async fn return_holds(
        &self,
        code: &str,
    ) -> Result<crate::core::qolip::QolipReturnHolds, QolipError> {
        crate::db::postgres_production_map::qolip_return_holds(&self.pool, code).await
    }

    async fn mold_context(&self, codes: &[String]) -> Result<std::collections::BTreeMap<String, serde_json::Value>, QolipError> {
        let rows = sqlx::query_as::<_, (String, serde_json::Value)>(concat!(
            "WITH unavailable AS (", include_str!("postgres_qolip/unavailable_molds.sql"),
            "), ", include_str!("postgres_qolip/mold_context.sql")
        ))
            .bind(codes).fetch_all(&self.pool).await.map_err(reworks::storage_error)?;
        Ok(rows.into_iter().collect())
    }

    async fn checkout_product_names(
        &self,
        mold_codes: &[String],
    ) -> Result<std::collections::BTreeMap<String, Vec<String>>, QolipError> {
        checkouts::load_checkout_product_names(&self.pool, mold_codes).await
    }

    async fn open_checkouts_for_worker(
        &self,
        worker_refs: &[String],
        worker_name: &str,
        limit: usize,
    ) -> Result<Vec<QolipCheckout>, QolipError> {
        load_open_checkouts_for_worker(&self.pool, worker_refs, worker_name, limit).await
    }

    async fn checkout_by_id(&self, checkout_id: &str) -> Result<Option<QolipCheckout>, QolipError> {
        load_checkout_by_id(&self.pool, checkout_id).await
    }

    async fn return_checkout(
        &self,
        checkout_id: &str,
        row_letter: &str,
        column_number: Option<i32>,
    ) -> Result<QolipCheckout, QolipError> {
        return_checkout_to_location(&self.pool, checkout_id, row_letter, column_number).await
    }

    async fn move_location(
        &self,
        location_id: &str,
        block: &str,
        warehouse: &str,
        row_letter: &str,
        column_number: i32,
        quantity: i32,
    ) -> Result<QolipLocation, QolipError> {
        move_location_to_cell(
            &self.pool,
            location_id,
            block,
            warehouse,
            row_letter,
            column_number,
            quantity,
        )
        .await
    }

    async fn move_locations(
        &self,
        moves: &[QolipLocationMove],
    ) -> Result<Vec<QolipLocation>, QolipError> {
        move_locations_to_cells(&self.pool, moves).await
    }

    async fn cell_qr_by_payload(
        &self,
        qr_payload: &str,
    ) -> Result<Option<QolipCellQr>, QolipError> {
        load_cell_qr_by_payload(&self.pool, qr_payload).await
    }
}
