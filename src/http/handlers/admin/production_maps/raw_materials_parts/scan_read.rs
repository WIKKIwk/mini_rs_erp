// Data for one card read or one fresh Start request.
struct ScanMaterial {
    stock: Option<RawMaterialStockEntry>,
    status: &'static str,
    staged: bool,
}

struct ScanMaterials {
    by_barcode: BTreeMap<String, ScanMaterial>,
    staged_barcodes: Vec<String>,
}

impl ScanMaterials {
    async fn load(
        state: &AppState,
        order_id: &str,
        assignments: &[RawMaterialAssignment],
    ) -> Result<Self, AdminError> {
        let barcodes: Vec<_> = assignments.iter().map(|row| row.barcode.clone()).collect();
        let stocks = state
            .gscale
            .raw_material_stock_by_barcodes(&barcodes)
            .await
            .map_err(|_| server_error("raw material stock lookup failed"))?;
        let item_codes: BTreeSet<_> = assignments
            .iter()
            .filter_map(|assignment| {
                let stock = stocks.get(assignment.barcode.trim())?;
                matches!(
                    stock_eligibility(assignment, Some(stock)),
                    StockEligibility::CheckItem(_)
                )
                .then(|| stock.item_code.trim().to_owned())
            })
            .collect();
        let mut items = BTreeMap::new();
        if !item_codes.is_empty() {
            let codes = item_codes.into_iter().collect::<Vec<_>>();
            let catalog =
                state.admin.items_by_codes(&codes).await.map_err(|_| {
                    production_map_error(ProductionMapError::RawMaterialInvalidInput)
                })?;
            let groups = state
                .admin
                .item_group_tree()
                .await
                .map_err(|_| server_error("item group tree fetch failed"))?;
            for item in catalog {
                let roll = is_roll_item(&groups, &item);
                items
                    .entry(item.code.trim().to_ascii_lowercase())
                    .or_insert((item, roll));
            }
        }
        let mut allowances = BTreeMap::new();
        for row in assignments {
            let stock = stocks.get(row.barcode.trim());
            if let StockEligibility::CheckItem(stock) = stock_eligibility(row, stock) {
                let (_, roll) = items
                    .get(&stock.item_code.trim().to_ascii_lowercase())
                    .filter(|_| !stock.item_code.trim().is_empty())
                    .ok_or_else(|| {
                        production_map_error(ProductionMapError::RawMaterialInvalidInput)
                    })?;
                if *roll {
                    let apparatus = row.apparatus_id.as_str();
                    if let std::collections::btree_map::Entry::Vacant(entry) =
                        allowances.entry(apparatus)
                    {
                        entry.insert(roll_width_allowance_mm(state, apparatus).await?);
                    }
                }
            }
        }
        let order_width = if allowances.values().any(Option::is_some) {
            state
                .production_maps
                .raw_map(order_id)
                .await
                .map_err(production_map_error)?
                .ok_or_else(|| production_map_error(ProductionMapError::MapNotFound))?
                .width_mm
        } else {
            None
        };
        let placements = state
            .inventory_movements
            .raw_material_state_placements(&barcodes)
            .await
            .map_err(|_| server_error("raw material state placements failed"))?;
        let placements: BTreeMap<_, _> = placements
            .iter()
            .map(|p| (p.barcode.trim().to_ascii_lowercase(), p))
            .collect();
        let mut by_barcode = BTreeMap::new();
        let mut staged_barcodes = Vec::new();
        let mut stocks = stocks;
        for row in assignments {
            let stock = stocks.remove(row.barcode.trim());
            let status = match stock_eligibility(row, stock.as_ref()) {
                StockEligibility::Decided(status) => status,
                StockEligibility::CheckItem(stock) => {
                    let (item, roll) = &items[&stock.item_code.trim().to_ascii_lowercase()];
                    match (roll, allowances.get(row.apparatus_id.as_str())) {
                        (true, Some(Some(allowance))) => roll_execution_status(
                            order_width,
                            super::raw_material_details::roll_width_mm(stock, item),
                            *allowance,
                        ),
                        _ => "compatible",
                    }
                }
            };
            let stored_barcode = stock
                .as_ref()
                .map_or(row.barcode.as_str(), |entry| entry.barcode.as_str());
            let placement = placements
                .get(&stored_barcode.trim().to_ascii_lowercase())
                .filter(|placement| {
                    state_placement_matches_apparatus(placement, row.apparatus_id.as_str())
                });
            if let Some(placement) = placement {
                staged_barcodes.push(placement.barcode.clone());
            }
            by_barcode.insert(
                row.barcode.clone(),
                ScanMaterial {
                    stock,
                    status,
                    staged: placement.is_some(),
                },
            );
        }
        Ok(Self {
            by_barcode,
            staged_barcodes,
        })
    }

    async fn usable_barcodes(
        &self,
        state: &AppState,
        order_id: &str,
        apparatus: &str,
    ) -> Result<Vec<String>, AdminError> {
        let transferred = if self.by_barcode.values().any(|row| row.status == "in_use") {
            state
                .production_maps
                .in_use_print_transfer_materials(order_id, apparatus)
                .await
                .map_err(production_map_error)?
        } else {
            Vec::new()
        };
        Ok(self
            .by_barcode
            .iter()
            .filter(|(barcode, row)| {
                row.status == "compatible"
                    || (row.status == "in_use"
                        && transferred
                            .iter()
                            .any(|code| barcode.eq_ignore_ascii_case(code)))
            })
            .map(|(barcode, _)| barcode.clone())
            .collect())
    }

    fn response(&self, assignment: &RawMaterialAssignment) -> serde_json::Value {
        let row = &self.by_barcode[&assignment.barcode];
        let status = match (row.status, row.staged) {
            ("compatible", true) => "ready",
            ("compatible", false) => "awaiting_delivery",
            (status, _) => status,
        };
        format_assignment_response(assignment, row.stock.as_ref(), status)
    }
}
