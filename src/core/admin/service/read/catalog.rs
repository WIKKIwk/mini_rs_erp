use super::super::helpers::*;
use super::super::*;

use std::collections::HashSet;

use crate::core::admin::models::{AdminItemGroup, AdminWarehouse};

impl AdminService {
    pub async fn item_uoms(&self) -> Result<Vec<String>, AdminPortError> {
        let mut catalog_uoms = self.read_port()?.item_uoms().await?;
        catalog_uoms.sort_by_key(|value| value.trim().to_lowercase());

        let default_uom = self.settings().await?.default_uom;
        let default_uom = if default_uom.trim().is_empty() {
            "Kg"
        } else {
            default_uom.trim()
        };
        let mut seen = HashSet::new();
        let mut result = Vec::new();
        for value in std::iter::once(default_uom.to_string()).chain(catalog_uoms) {
            let value = value.trim();
            if !value.is_empty() && seen.insert(value.to_lowercase()) {
                result.push(value.to_string());
            }
        }
        Ok(result)
    }

    pub async fn item_detail(&self, item_code: &str) -> Result<AdminItemDetail, AdminPortError> {
        let item_code = item_code.trim();
        if item_code.is_empty() {
            return Err(AdminPortError::InvalidInput(
                "item code is required".to_string(),
            ));
        }
        self.read_port()?.item_detail(item_code).await
    }

    pub async fn item_cover_image_ids(
        &self,
        items: &[SupplierItem],
    ) -> Result<Vec<(String, String)>, AdminPortError> {
        if items.is_empty() {
            return Ok(Vec::new());
        }
        let catalog = self.read_port()?;
        let groups = catalog.item_group_tree().await?;
        let codes = items
            .iter()
            .filter(|item| {
                !item
                    .item_group
                    .trim()
                    .eq_ignore_ascii_case(crate::core::combo::COMBO_ITEM_GROUP)
                    && crate::core::admin::item_customer_policy::item_group_requires_customer(
                        &item.item_group,
                        &groups,
                    )
            })
            .map(|item| item.code.clone())
            .collect::<Vec<_>>();
        if codes.is_empty() {
            return Ok(Vec::new());
        }
        catalog.item_cover_image_ids(&codes).await
    }

    pub(crate) async fn manual_item_cover_bytes(
        &self,
        image_id: &str,
    ) -> Result<Option<Vec<u8>>, AdminPortError> {
        self.read_port()?.manual_item_cover_bytes(image_id).await
    }

    pub async fn items_page_by_group(
        &self,
        group: &str,
        query: &str,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<SupplierItem>, AdminPortError> {
        self.read_port()?
            .items_page_by_group(group, query, limit, offset)
            .await
    }

    pub async fn items_page_in_groups(
        &self,
        groups: &[String],
        query: &str,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<SupplierItem>, AdminPortError> {
        self.read_port()?
            .items_page_in_groups(groups, query, limit, offset)
            .await
    }

    pub async fn items_by_codes(
        &self,
        item_codes: &[String],
    ) -> Result<Vec<SupplierItem>, AdminPortError> {
        self.read_port()?.items_by_codes(item_codes).await
    }

    pub async fn item_groups(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<String>, AdminPortError> {
        let groups = self.read_port()?.item_groups(query, limit).await?;
        if groups.is_empty() && query.trim().is_empty() {
            Ok(vec!["All Item Groups".to_string()])
        } else {
            Ok(dedupe_strings(groups))
        }
    }

    pub async fn warehouses(
        &self,
        query: &str,
        parent: &str,
        limit: usize,
    ) -> Result<Vec<AdminWarehouse>, AdminPortError> {
        self.read_port()?
            .warehouses(query, normalize_warehouse_parent(parent), limit)
            .await
    }

    pub async fn item_group_tree(&self) -> Result<Vec<AdminItemGroup>, AdminPortError> {
        let groups = self.read_port()?.item_group_tree().await?;
        if groups.is_empty() {
            Ok(vec![AdminItemGroup {
                name: "All Item Groups".to_string(),
                item_group_name: "All Item Groups".to_string(),
                parent_item_group: String::new(),
                is_group: true,
            }])
        } else {
            Ok(groups)
        }
    }
}

fn normalize_warehouse_parent(parent: &str) -> &str {
    if parent.trim().eq_ignore_ascii_case("Aparat") {
        "aparat - A"
    } else {
        parent
    }
}
