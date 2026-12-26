impl QolipService {
    pub fn new(store: Arc<dyn QolipStorePort>) -> Self {
        Self {
            store,
            storage_epoch: rand::random(),
            storage_revision: tokio::sync::watch::channel(0).0,
        }
    }

    pub async fn assigned_blocks(
        &self,
        principal: &Principal,
    ) -> Result<Vec<QolipBlock>, QolipError> {
        let mut blocks = self.store.assigned_blocks(principal).await?;
        let assigned_warehouses = self.store.assigned_warehouses(principal).await?;
        if assigned_warehouses.is_empty() {
            return Ok(blocks);
        }
        let assigned_keys = assigned_warehouses
            .iter()
            .map(|warehouse| warehouse.trim().to_lowercase())
            .filter(|warehouse| !warehouse.is_empty())
            .collect::<std::collections::BTreeSet<_>>();
        if assigned_keys.is_empty() {
            return Ok(blocks);
        }
        let mut seen = blocks
            .iter()
            .map(|block| block.name.trim().to_lowercase())
            .collect::<std::collections::BTreeSet<_>>();
        for block in self.store.all_blocks().await? {
            let name_key = block.name.trim().to_lowercase();
            if assigned_keys.contains(&name_key) && seen.insert(name_key) {
                blocks.push(block);
            }
        }
        blocks.sort_by_key(|block| block.name.to_lowercase());
        Ok(blocks)
    }

    pub async fn blocks_for_principal(
        &self,
        principal: &Principal,
        is_admin: bool,
    ) -> Result<Vec<QolipBlock>, QolipError> {
        if is_admin {
            self.store.all_blocks().await
        } else {
            self.assigned_blocks(principal).await
        }
    }

    pub async fn rename_block(
        &self,
        block: &str,
        new_block: &str,
        warehouse: &str,
    ) -> Result<QolipBlock, QolipError> {
        let block = block.trim();
        let new_block = new_block.trim();
        let warehouse = warehouse.trim();
        if block.is_empty() || new_block.is_empty() {
            return Err(QolipError::MissingBlock);
        }
        self.store.rename_block(block, new_block, warehouse).await
    }

    pub async fn warehouses_for_principal(
        &self,
        principal: &Principal,
        is_admin: bool,
    ) -> Result<Vec<String>, QolipError> {
        if is_admin {
            let blocks = self.store.all_blocks().await?;
            let mut warehouses = blocks
                .into_iter()
                .map(|block| block.warehouse.trim().to_string())
                .filter(|warehouse| !warehouse.is_empty())
                .collect::<Vec<_>>();
            warehouses.sort_by_key(|warehouse| warehouse.to_lowercase());
            warehouses.dedup_by(|left, right| left.eq_ignore_ascii_case(right));
            Ok(warehouses)
        } else {
            let assigned = self.store.assigned_warehouses(principal).await?;
            let blocks = self.store.all_blocks().await?;
            let mut warehouses = assigned.into_iter().map(|name| {
                blocks.iter().find(|block| block.name.trim().eq_ignore_ascii_case(name.trim()))
                    .map(|block| block.warehouse.clone()).unwrap_or(name)
            }).collect::<Vec<_>>();
            warehouses.retain(|name| !name.trim().is_empty());
            warehouses.sort_by_key(|name| name.to_lowercase());
            warehouses.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
            Ok(warehouses)
        }
    }

    pub async fn assigned_warehouses(
        &self,
        principal: &Principal,
    ) -> Result<Vec<String>, QolipError> {
        self.store.assigned_warehouses(principal).await
    }

    pub async fn products(
        &self,
        query: &str,
        limit: usize,
        with_qolip_only: bool,
    ) -> Result<Vec<QolipProduct>, QolipError> {
        self.store
            .products(query, limit.clamp(1, 20_000), with_qolip_only, None)
            .await
    }

    pub async fn catalog_image_refs(
        &self,
        item_codes: &[String],
    ) -> Result<Vec<(String, String, String)>, QolipError> {
        self.store.catalog_image_refs(item_codes).await
    }

    /// Qoliplar joylashtirilganidan qat'i nazar, saqlangan egasi bo'yicha ajratiladi.
    pub async fn products_for_principal(
        &self,
        principal: &Principal,
        is_admin: bool,
        query: &str,
        limit: usize,
        with_qolip_only: bool,
    ) -> Result<Vec<QolipProduct>, QolipError> {
        if is_admin {
            return self.products(query, limit, with_qolip_only).await;
        }
        let allowed = self.warehouses_for_principal(principal, false).await?;
        self.store
            .products(
                query,
                limit.clamp(1, 20_000),
                with_qolip_only,
                Some(&allowed),
            )
            .await
    }

    pub async fn upsert_product_spec(
        &self,
        mut input: QolipProductSpecUpsert,
        principal: &Principal,
    ) -> Result<QolipProductSpec, QolipError> {
        let previous_qolip_code = trim_owned(std::mem::take(&mut input.previous_qolip_code));
        let mut normalized = normalize_product_spec(input, principal)?;
        if !previous_qolip_code.is_empty() {
            if let Some(existing) = self.store.product_spec_by_qolip_code(&previous_qolip_code).await? {
                if !existing.warehouse.trim().is_empty() {
                    normalized.warehouse = existing.warehouse.clone();
                }
                // Editing through a compatible product never reassigns the physical mold.
                normalized.qolip_set_id = existing.set_id();
                normalized.is_extension = existing.is_extension;
                normalized.item_code = existing.item_code.clone();
                normalized.item_name = existing.item_name.clone();
                normalized.item_group = existing.item_group.clone();
                normalized.created_by_role = existing.created_by_role;
                normalized.created_by_ref = existing.created_by_ref;
                normalized.created_by_name = existing.created_by_name;
            }
            return match self
                .store
                .rename_product_spec(&previous_qolip_code, normalized.clone())
                .await
            {
                Ok(spec) => Ok(spec),
                Err(QolipError::QolipCodeNotFound)
                    if previous_qolip_code.eq_ignore_ascii_case(&normalized.qolip_code) =>
                {
                    normalized.qolip_set_id = self.store.next_set_id().await?;
                    self.store.put_product_spec(normalized).await
                }
                Err(error) => Err(error),
            };
        }
        normalized.qolip_set_id = self.store.next_set_id().await?;
        self.store.put_product_spec(normalized).await
    }

    pub async fn upsert_product_specs(
        &self,
        inputs: Vec<QolipProductSpecUpsert>,
        principal: &Principal,
    ) -> Result<Vec<QolipProductSpec>, QolipError> {
        if inputs.is_empty() {
            return Err(QolipError::MissingQolipCode);
        }
        let mut seen_codes = std::collections::BTreeSet::new();
        let mut normalized = Vec::with_capacity(inputs.len());
        let set_id = self.store.next_set_id().await?;
        for input in inputs {
            if !input.previous_qolip_code.trim().is_empty() {
                return Err(QolipError::QolipCodeConflict);
            }
            let mut spec = normalize_product_spec(input, principal)?;
            spec.qolip_set_id = set_id.clone();
            if normalized.first().is_some_and(|first: &QolipProductSpec| {
                !first.item_code.eq_ignore_ascii_case(&spec.item_code)
                    || !first.warehouse.eq_ignore_ascii_case(&spec.warehouse)
            }) {
                return Err(QolipError::QolipCodeMismatch);
            }
            if !seen_codes.insert(spec.qolip_code.trim().to_lowercase()) {
                return Err(QolipError::QolipCodeConflict);
            }
            normalized.push(spec);
        }
        self.store.put_product_specs(normalized).await
    }

    pub async fn delete_product_specs(
        &self,
        qolip_codes: Vec<String>,
    ) -> Result<usize, QolipError> {
        let mut normalized = qolip_codes
            .into_iter()
            .map(|code| code.trim().to_string())
            .filter(|code| !code.is_empty())
            .collect::<Vec<_>>();
        normalized.sort_by_key(|code| code.to_lowercase());
        normalized.dedup_by(|left, right| left.eq_ignore_ascii_case(right));
        if normalized.is_empty() {
            return Err(QolipError::MissingQolipCode);
        }
        self.store.delete_product_specs(&normalized).await
    }

    pub async fn product_spec_by_qolip_code(
        &self,
        qolip_code: &str,
    ) -> Result<Option<QolipProductSpec>, QolipError> {
        let qolip_code = qolip_code.trim();
        if qolip_code.is_empty() {
            return Err(QolipError::MissingQolipCode);
        }
        self.store.product_spec_by_qolip_code(qolip_code).await
    }

    pub async fn active_product_spec_by_qolip_code(
        &self,
        qolip_code: &str,
    ) -> Result<Option<QolipProductSpec>, QolipError> {
        let qolip_code = qolip_code.trim();
        if qolip_code.is_empty() {
            return Err(QolipError::MissingQolipCode);
        }
        self.store.active_product_spec_by_qolip_code(qolip_code).await
    }

    pub async fn required_qolips_for_order(
        &self,
        item_code: &str,
        item_name: &str,
    ) -> Result<Vec<QolipProductSpec>, QolipError> {
        let expected_product = self
            .order_product(item_code, item_name)
            .await?
            .ok_or(QolipError::ProductNotFound)?;
        let mut specs = self.compatible_specs_for_product(&expected_product).await?;
        specs.sort_by_key(|spec| spec.qolip_code.trim().to_lowercase());
        specs.dedup_by(|left, right| {
            left.qolip_code
                .trim()
                .eq_ignore_ascii_case(right.qolip_code.trim())
        });
        Ok(specs)
    }

    pub async fn product_requires_qolip(&self, item_code: &str) -> Result<bool, QolipError> {
        let item_code = item_code.trim();
        if item_code.is_empty() {
            return Ok(false);
        }
        Ok(!self.store.product_specs(item_code).await?.is_empty()
            || !self.store.linked_product_specs(item_code).await?.is_empty())
    }

    pub async fn order_product_requires_qolip(
        &self,
        item_code: &str,
        item_name: &str,
    ) -> Result<bool, QolipError> {
        if self.product_requires_qolip(item_code).await? {
            return Ok(true);
        }
        let item_name = item_name.trim();
        if item_name.is_empty() {
            return Ok(false);
        }
        Ok(self
            .store
            .products(item_name, 50, true, None)
            .await?
            .into_iter()
            .any(|product| {
                product.code.trim().eq_ignore_ascii_case(item_code.trim())
                    || product.name.trim().eq_ignore_ascii_case(item_name)
            }))
    }

    pub async fn checkout_qolip_code_for_order_start(
        &self,
        qolip_code: &str,
        expected_item_code: &str,
        expected_item_name: &str,
        worker_id: &str,
        worker_name: &str,
        principal: &Principal,
    ) -> Result<QolipCheckout, QolipError> {
        let preparation = self
            .prepare_qolip_code_for_order_start(
                qolip_code,
                expected_item_code,
                expected_item_name,
                worker_id,
                worker_name,
                principal,
            )
            .await?;
        if let Some(checkout) = preparation.checkout {
            return self.issue_prepared_checkout(checkout).await;
        }
        self.store
            .open_checkout_by_qolip_code(qolip_code)
            .await?
            .ok_or(QolipError::CheckoutRequired)
    }

    pub async fn prepare_qolip_code_for_order_start(
        &self,
        qolip_code: &str,
        expected_item_code: &str,
        expected_item_name: &str,
        worker_id: &str,
        worker_name: &str,
        principal: &Principal,
    ) -> Result<QolipOrderStartPreparation, QolipError> {
        self.prepare_qolip_for_order_start(qolip_code, expected_item_code, expected_item_name,
            worker_id, worker_name, principal, true).await
    }

    /// Read-only individual readiness. The caller separately enforces all-order
    /// rework, so healthy molds can still be displayed beside an away member.
    pub(crate) async fn prepare_available_qolip_for_order_start(
        &self, qolip_code: &str, expected_item_code: &str, expected_item_name: &str,
        worker_id: &str, worker_name: &str, principal: &Principal,
    ) -> Result<QolipOrderStartPreparation, QolipError> {
        self.prepare_qolip_for_order_start(qolip_code, expected_item_code, expected_item_name,
            worker_id, worker_name, principal, false).await
    }

    #[allow(clippy::too_many_arguments)]
    async fn prepare_qolip_for_order_start(
        &self, qolip_code: &str, expected_item_code: &str, expected_item_name: &str,
        worker_id: &str, worker_name: &str, principal: &Principal, check_order_rework: bool,
    ) -> Result<QolipOrderStartPreparation, QolipError> {
        let qolip_code = qolip_code.trim();
        if qolip_code.is_empty() {
            return Err(QolipError::MissingQolipCode);
        }
        let mut spec = self
            .store
            .product_spec_by_qolip_code(qolip_code)
            .await?
            .ok_or(QolipError::QolipCodeNotFound)?;
        let expected_product = self
            .order_product(expected_item_code, expected_item_name)
            .await?
            .ok_or(QolipError::QolipCodeMismatch)?;
        let compatible = self.compatible_specs_for_product(&expected_product).await?;
        if check_order_rework { self.require_qolip_codes_available(
            &compatible.iter().map(|spec| spec.qolip_code.clone()).collect::<Vec<_>>(),
        ).await?; }
        let candidate = compatible.iter().find(|candidate| candidate.set_id() == spec.set_id()
            && candidate.qolip_code.eq_ignore_ascii_case(&spec.qolip_code))
            .ok_or(QolipError::QolipCodeMismatch)?;
        spec.is_extension = candidate.is_extension;
        spec.color = candidate.color.clone();
        // Availability is checked separately from product composition. Hiding
        // stored molds from location reads must not activate catalog-only starts.
        let states = self.store.qolip_storage_states(&[qolip_code.to_owned()]).await?;
        match states.get(&qolip_code.to_lowercase()).map(String::as_str) {
            Some("archived") => return Err(QolipError::QolipArchived),
            Some("paddon") => return Err(QolipError::QolipInPaddon),
            Some("transfer") => return Err(QolipError::QolipInTransfer),
            _ => {},
        }
        let existing_checkout = self.store.open_checkout_by_qolip_code(qolip_code).await?;
        let location = self.store.location_by_qolip_code(qolip_code).await?;
        if let Some(checkout) = &existing_checkout {
            if !checkout
                .issued_to_ref
                .trim()
                .eq_ignore_ascii_case(worker_id.trim())
            {
                return Err(QolipError::CheckoutAssignedToAnotherWorker);
            }
            if location.is_some() {
                return Err(QolipError::QolipInUse);
            }
        }

        let checkout = match (existing_checkout, location) {
            (Some(_), None) => None,
            (None, Some(location)) => {
                if !qolip_location_matches_spec(&location, &spec) {
                    return Err(QolipError::QolipCodeMismatch);
                }
                let mut checkout =
                    normalize_checkout(location, 1, worker_id, worker_name, principal)?;
                if !spec.item_code.is_empty() {
                    checkout.item_group = spec.item_group.clone();
                }
                Some(checkout)
            }
            (Some(_), Some(_)) => return Err(QolipError::QolipInUse),
            (None, None) => None,
        };
        if spec.item_code.is_empty() {
            spec.item_code = expected_product.code;
            spec.item_name = expected_product.name;
            spec.item_group = expected_product.item_group;
        }
        Ok(QolipOrderStartPreparation { spec, checkout })
    }

    pub async fn prepare_qolip_code_for_order_reacquisition(
        &self,
        qolip_code: &str,
        expected_item_code: &str,
        expected_item_name: &str,
        worker_id: &str,
        worker_name: &str,
        principal: &Principal,
    ) -> Result<QolipOrderStartPreparation, QolipError> {
        let preparation = self.prepare_qolip_code_for_order_start(
            qolip_code, expected_item_code, expected_item_name, worker_id, worker_name, principal,
        ).await?;
        if preparation.checkout.is_none()
            && self.store.open_checkout_by_qolip_code(qolip_code).await?.is_none() {
            return Err(QolipError::CheckoutRequired);
        }
        Ok(preparation)
    }

    pub async fn issue_prepared_checkout(
        &self,
        checkout: QolipCheckout,
    ) -> Result<QolipCheckout, QolipError> {
        self.store.issue_checkout(checkout).await
    }

    async fn order_product(
        &self,
        item_code: &str,
        item_name: &str,
    ) -> Result<Option<QolipProduct>, QolipError> {
        let item_code = item_code.trim();
        if !item_code.is_empty() {
            return self.store.product_by_code(item_code).await;
        }
        let item_name = item_name.trim();
        if item_name.is_empty() {
            return Ok(None);
        }
        let products = self.store.products(item_name, 100, false, None).await?;
        Ok(products
            .into_iter()
            .find(|product| product.name.trim().eq_ignore_ascii_case(item_name)))
    }

    pub async fn locations(&self, block: &str) -> Result<Vec<QolipLocation>, QolipError> {
        let block = block.trim();
        if block.is_empty() {
            return Err(QolipError::MissingBlock);
        }
        self.store.locations(block).await
    }
}
