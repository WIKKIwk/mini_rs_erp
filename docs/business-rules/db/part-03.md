# SQL · DB-027 – DB-039

[Jadvallar, belgilash va cheklovlar](../database.md) · [Indeks](../INDEX.md)

## DB-027

`mini_finished_goods_stock` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:932`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L932) `mini_finished_goods_stock` · [`PRIMARY KEY`:933](../../../migrations/postgres/0001_mini_erp_foundation.sql#L933) · [`CHECK`:944](../../../migrations/postgres/0001_mini_erp_foundation.sql#L944)
- **O‘zgarishlar va indekslar** [`0003`:20](../../../migrations/postgres/0003_erp_data_integrity.sql#L20) · [`0029`:364](../../../migrations/postgres/0029_inventory_movements.sql#L364) · [`0051`:12](../../../migrations/postgres/0051_quantity_precision.sql#L12) · [`0169`:147](../../../migrations/postgres/0169_combo_catalog.sql#L147)
- **DELETE** [`reset_all_orders`:221](../../../src/db/postgres_order_reset_parts/part_01.rs#L221)
- **INSERT** [`store_finished_goods_batch_tx`:22](../../../src/db/postgres_production_map/progress/helpers_parts/store_finished_goods_batch_tx.rs#L22)
- **SELECT** [`inventory_asset_projection`:95](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L95) · [`reset_all_orders`:398](../../../src/db/postgres_order_reset_parts/part_01.rs#L398) · [`update_owned_material_warehouses`:246](../../../src/db/postgres_preparation/materials.rs#L246) · [`delete_owned_material`:330](../../../src/db/postgres_preparation/materials.rs#L330) · [`delete_child_warehouse`:149](../../../src/db/postgres_preparation/warehouses.rs#L149) · [`warehouse_stock_rolls`:422](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L422)
- **UPDATE** [`update_operational_item_projections`:304](../../../src/db/postgres_admin_catalog/helpers.rs#L304) · [`reserve_asset_tx`:101](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L101) · [`release_transfer_assets_tx`:169](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L169) · [`dispatch_transfer_assets_tx`:220](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L220)
- **Bog‘liq kartalar** [BR-MAP-013](../rules/map.md#br-map-013) · [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PADDON-011](../rules/paddon.md#br-paddon-011) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-004](../rules/stock.md#br-stock-004) · [BR-STOCK-006](../rules/stock.md#br-stock-006) · [BR-STOCK-007](../rules/stock.md#br-stock-007) · [BR-STOCK-009](../rules/stock.md#br-stock-009) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## DB-028

`mini_gscale_receipts` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:637`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L637) `mini_gscale_receipts` · [`PRIMARY KEY`:638](../../../migrations/postgres/0001_mini_erp_foundation.sql#L638) · [`CHECK`:649](../../../migrations/postgres/0001_mini_erp_foundation.sql#L649) · [`UNIQUE`:655](../../../migrations/postgres/0001_mini_erp_foundation.sql#L655)
- **O‘zgarishlar va indekslar** [`0001`:1186](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1186) · [`0003`:4](../../../migrations/postgres/0003_erp_data_integrity.sql#L4) · [`0051`:4](../../../migrations/postgres/0051_quantity_precision.sql#L4) · [`0073`:1](../../../migrations/postgres/0073_material_receipt_dimensions.sql#L1) · [`0110`:6](../../../migrations/postgres/0110_material_receipt_length.sql#L6) · [`0177`:6](../../../migrations/postgres/0177_preparation_production_journal_index.sql#L6) · [`0205`:1](../../../migrations/postgres/0205_gscale_receipt_barcode_lookup.sql#L1)
- **INSERT** [`post_cutting_receipt`:160](../../../src/db/postgres_gscale_receipt.rs#L160) · [`create_material_receipt_draft`:48](../../../src/db/postgres_gscale_receipt_store.rs#L48)
- **SELECT** [`cutting_receipt_label`:202](../../../src/db/postgres_gscale_receipt.rs#L202) · [`material_receipt_by_barcode`:166](../../../src/db/postgres_gscale_receipt_store.rs#L166) · [`inventory_asset_projection`:57](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L57) · [`legacy_rezka_layout`:25](../../../src/db/postgres_preparation/guided_rezka.rs#L25) · [`update_owned_material_warehouses`:248](../../../src/db/postgres_preparation/materials.rs#L248) · [`delete_owned_material`:331](../../../src/db/postgres_preparation/materials.rs#L331) · [`update_output_notes`:66](../../../src/db/postgres_preparation/output_notes.rs#L66) · [`mini_gscale_receipts`:39](../../../src/db/postgres_preparation/production_journal.sql#L39) · [`delete_child_warehouse`:170](../../../src/db/postgres_preparation/warehouses.rs#L170)
- **UPDATE** [`update_operational_item_projections`:294](../../../src/db/postgres_admin_catalog/helpers.rs#L294) · [`submit_stock_entry_draft`:111](../../../src/db/postgres_gscale_receipt_store.rs#L111) · [`update_stock_entry`:91](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L91) · [`soft_delete_stock_entry`:243](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L243)
- **Bog‘liq kartalar** [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-006](../rules/history.md#br-history-006) · [BR-HISTORY-007](../rules/history.md#br-history-007) · [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-CUT-009](../rules/cut.md#br-cut-009) · [BR-CUT-010](../rules/cut.md#br-cut-010) · [BR-SYNC-009](../rules/sync.md#br-sync-009) · [BR-BATCH-004](../rules/batch.md#br-batch-004) · [BR-BATCH-005](../rules/batch.md#br-batch-005) · [BR-BATCH-007](../rules/batch.md#br-batch-007) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-013](../rules/stock.md#br-stock-013) · [BR-STOCK-014](../rules/stock.md#br-stock-014) · [BR-STOCK-017](../rules/stock.md#br-stock-017) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## DB-029

`mini_idempotency_keys` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:982`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L982) `mini_idempotency_keys` · [`PRIMARY KEY`:983](../../../migrations/postgres/0001_mini_erp_foundation.sql#L983) · [`CHECK`:990](../../../migrations/postgres/0001_mini_erp_foundation.sql#L990)
- **DELETE** [`reset_all_orders`:346](../../../src/db/postgres_order_reset_parts/part_01.rs#L346)
- **SELECT** [`reset_all_orders`:402](../../../src/db/postgres_order_reset_parts/part_01.rs#L402)
- **Bog‘liq kartalar** [BR-MAP-013](../rules/map.md#br-map-013)

## DB-030

`mini_inventory_locations` · TABLE

- **Yaratish** [`migrations/postgres/0029_inventory_movements.sql:36`](../../../migrations/postgres/0029_inventory_movements.sql#L36) `mini_inventory_locations` · [`PRIMARY KEY`:37](../../../migrations/postgres/0029_inventory_movements.sql#L37) · [`REFERENCES`:41](../../../migrations/postgres/0029_inventory_movements.sql#L41) · [`CHECK`:47](../../../migrations/postgres/0029_inventory_movements.sql#L47)
- **O‘zgarishlar va indekslar** [`0029`:60](../../../migrations/postgres/0029_inventory_movements.sql#L60)
- **SELECT** [`soft_delete_stock_entry`:183](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L183) · [`return_to_warehouses_batch`:46](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L46) · [`inventory_asset_projection`:151](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L151) · [`issue_raw_material_paddon`:154](../../../src/db/postgres_preparation/paddons/issues.rs#L154) · [`delete_child_warehouse`:152](../../../src/db/postgres_preparation/warehouses.rs#L152) · [`reverse_receipt`:298](../../../src/db/postgres_preparation_parts/create_material.rs#L298) · [`warehouse_stock_rolls`:427](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L427)
- **Bog‘liq kartalar** [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-PADDON-014](../rules/paddon.md#br-paddon-014) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-003](../rules/stock.md#br-stock-003) · [BR-STOCK-009](../rules/stock.md#br-stock-009) · [BR-STOCK-014](../rules/stock.md#br-stock-014)

## DB-031

`mini_inventory_movement_events` · TABLE

- **Yaratish** [`migrations/postgres/0029_inventory_movements.sql:305`](../../../migrations/postgres/0029_inventory_movements.sql#L305) `mini_inventory_movement_events` · [`PRIMARY KEY`:306](../../../migrations/postgres/0029_inventory_movements.sql#L306) · [`UNIQUE`:307](../../../migrations/postgres/0029_inventory_movements.sql#L307) · [`CHECK`:324](../../../migrations/postgres/0029_inventory_movements.sql#L324)
- **O‘zgarishlar va indekslar** [`0029`:341](../../../migrations/postgres/0029_inventory_movements.sql#L341) · [`0036`:1](../../../migrations/postgres/0036_inventory_return_events.sql#L1) · [`0051`:100](../../../migrations/postgres/0051_quantity_precision.sql#L100) · [`0116`:1](../../../migrations/postgres/0116_paddon_inventory_receipt_events.sql#L1) · [`0118`:4](../../../migrations/postgres/0118_paddon_receipt_line_ledger.sql#L4)
- **INSERT** [`insert_movement_event_tx`:143](../../../src/db/postgres_inventory_movements_parts/part_04.rs#L143)
- **SELECT** [`delete_paddon`:30](../../../src/db/postgres_production_map/paddon/delete.rs#L30)
- **Bog‘liq kartalar** [BR-MATERIAL-004](../rules/material.md#br-material-004) · [BR-PADDON-001](../rules/paddon.md#br-paddon-001) · [BR-STOCK-002](../rules/stock.md#br-stock-002) · [BR-STOCK-003](../rules/stock.md#br-stock-003) · [BR-STOCK-006](../rules/stock.md#br-stock-006)

## DB-032

`mini_inventory_placements` · TABLE

- **Yaratish** [`migrations/postgres/0029_inventory_movements.sql:162`](../../../migrations/postgres/0029_inventory_movements.sql#L162) `mini_inventory_placements` · [`REFERENCES`:166](../../../migrations/postgres/0029_inventory_movements.sql#L166) · [`PRIMARY KEY`:172](../../../migrations/postgres/0029_inventory_movements.sql#L172) · [`CHECK`:174](../../../migrations/postgres/0029_inventory_movements.sql#L174)
- **INSERT** [`relocate`:239](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L239) · [`return_to_warehouses_batch`:60](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L60) · [`receive_transfer_assets_tx`:329](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L329) · [`record_layer_remainder_tx`:334](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L334)
- **SELECT** [`soft_delete_stock_entry`:182](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L182) · [`inventory_asset_projection`:153](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L153) · [`delete_child_warehouse`:151](../../../src/db/postgres_preparation/warehouses.rs#L151) · [`reverse_receipt`:297](../../../src/db/postgres_preparation_parts/create_material.rs#L297) · [`record_layer_remainder_tx`:334](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L334) · [`decide`:265](../../../src/db/postgres_production_map/material_link_requests.rs#L265) · [`use_worker_material`:165](../../../src/db/postgres_production_map/worker_material_use.rs#L165) · [`warehouse_stock_rolls`:424](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L424)
- **Bog‘liq kartalar** [BR-WIP-006](../rules/wip.md#br-wip-006) · [BR-MATERIAL-004](../rules/material.md#br-material-004) · [BR-MATERIAL-006](../rules/material.md#br-material-006) · [BR-MATERIAL-007](../rules/material.md#br-material-007) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-002](../rules/stock.md#br-stock-002) · [BR-STOCK-003](../rules/stock.md#br-stock-003) · [BR-STOCK-006](../rules/stock.md#br-stock-006) · [BR-STOCK-009](../rules/stock.md#br-stock-009) · [BR-STOCK-014](../rules/stock.md#br-stock-014)

## DB-033

`mini_inventory_transfer_actions` · TABLE

- **Yaratish** [`migrations/postgres/0029_inventory_movements.sql:263`](../../../migrations/postgres/0029_inventory_movements.sql#L263) `mini_inventory_transfer_actions` · [`PRIMARY KEY`:264](../../../migrations/postgres/0029_inventory_movements.sql#L264) · [`REFERENCES`:266](../../../migrations/postgres/0029_inventory_movements.sql#L266) · [`CHECK`:273](../../../migrations/postgres/0029_inventory_movements.sql#L273)
- **O‘zgarishlar va indekslar** [`0029`:280](../../../migrations/postgres/0029_inventory_movements.sql#L280)
- **INSERT** [`insert_transfer_action_identity_tx`:205](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L205)
- **Bog‘liq kartalar** [BR-STOCK-006](../rules/stock.md#br-stock-006) · [BR-STOCK-007](../rules/stock.md#br-stock-007)

## DB-034

`mini_inventory_transfer_chat_outbox` · TABLE

- **Yaratish** [`migrations/postgres/0030_inventory_transfer_chat_cards.sql:1`](../../../migrations/postgres/0030_inventory_transfer_chat_cards.sql#L1) `mini_inventory_transfer_chat_outbox` · [`PRIMARY KEY`:2](../../../migrations/postgres/0030_inventory_transfer_chat_cards.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0030_inventory_transfer_chat_cards.sql#L3) · [`REFERENCES`:5](../../../migrations/postgres/0030_inventory_transfer_chat_cards.sql#L5) · [`CHECK`:16](../../../migrations/postgres/0030_inventory_transfer_chat_cards.sql#L16)
- **O‘zgarishlar va indekslar** [`0030`:25](../../../migrations/postgres/0030_inventory_transfer_chat_cards.sql#L25)
- **INSERT** [`enqueue_transfer_chat_events_tx`:106](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L106)
- **SELECT** [`enqueue_transfer_chat_events_tx`:73](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L73)
- **Bog‘liq kartalar** [BR-STOCK-004](../rules/stock.md#br-stock-004) · [BR-STOCK-006](../rules/stock.md#br-stock-006)

## DB-035

`mini_inventory_transfer_lines` · TABLE

- **Yaratish** [`migrations/postgres/0029_inventory_movements.sql:283`](../../../migrations/postgres/0029_inventory_movements.sql#L283) `mini_inventory_transfer_lines` · [`REFERENCES`:285](../../../migrations/postgres/0029_inventory_movements.sql#L285) · [`PRIMARY KEY`:294](../../../migrations/postgres/0029_inventory_movements.sql#L294) · [`CHECK`:296](../../../migrations/postgres/0029_inventory_movements.sql#L296)
- **O‘zgarishlar va indekslar** [`0029`:302](../../../migrations/postgres/0029_inventory_movements.sql#L302) · [`0051`:96](../../../migrations/postgres/0051_quantity_precision.sql#L96)
- **INSERT** [`create_transfer_in_scope_tx`:243](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L243)
- **SELECT** [`transfers`:388](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L388) · [`update_owned_material_warehouses`:251](../../../src/db/postgres_preparation/materials.rs#L251) · [`delete_owned_material`:334](../../../src/db/postgres_preparation/materials.rs#L334)
- **Bog‘liq kartalar** [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-004](../rules/stock.md#br-stock-004) · [BR-STOCK-005](../rules/stock.md#br-stock-005)

## DB-036

`mini_inventory_transfers` · TABLE

- **Yaratish** [`migrations/postgres/0029_inventory_movements.sql:200`](../../../migrations/postgres/0029_inventory_movements.sql#L200) `mini_inventory_transfers` · [`PRIMARY KEY`:201](../../../migrations/postgres/0029_inventory_movements.sql#L201) · [`CHECK`:234](../../../migrations/postgres/0029_inventory_movements.sql#L234) · [`UNIQUE`:235](../../../migrations/postgres/0029_inventory_movements.sql#L235)
- **O‘zgarishlar va indekslar** [`0029`:257](../../../migrations/postgres/0029_inventory_movements.sql#L257)
- **INSERT** [`create_transfer_in_scope_tx`:189](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L189)
- **SELECT** [`transfers`:371](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L371) · [`update_owned_material_warehouses`:250](../../../src/db/postgres_preparation/materials.rs#L250) · [`attach_prepared_rolls`:250](../../../src/db/postgres_preparation/paddons/attachments.rs#L250) · [`accept_received_transfer`:36](../../../src/db/postgres_preparation/transfer_receipts.rs#L36) · [`delete_child_warehouse`:166](../../../src/db/postgres_preparation/warehouses.rs#L166)
- **UPDATE** [`rename_child_warehouse`:101](../../../src/db/postgres_preparation/warehouses.rs#L101)
- **Bog‘liq kartalar** [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-PREP-012](../rules/prep.md#br-prep-012) · [BR-PADDON-013](../rules/paddon.md#br-paddon-013) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-004](../rules/stock.md#br-stock-004) · [BR-STOCK-005](../rules/stock.md#br-stock-005)

## DB-037

`mini_item_groups` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:85`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L85) `mini_item_groups` · [`PRIMARY KEY`:86](../../../migrations/postgres/0001_mini_erp_foundation.sql#L86) · [`REFERENCES`:87](../../../migrations/postgres/0001_mini_erp_foundation.sql#L87) · [`CHECK`:92](../../../migrations/postgres/0001_mini_erp_foundation.sql#L92)
- **O‘zgarishlar va indekslar** [`0001`:1043](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1043) · [`0002`:7](../../../migrations/postgres/0002_order_integrity.sql#L7) · [`0169`:135](../../../migrations/postgres/0169_combo_catalog.sql#L135)
- **SELECT** [`customerless_items_in_subtree`:102](../../../src/db/postgres_admin_catalog/customer_policy.rs#L102) · [`components`:69](../../../src/db/postgres_combo/validation.rs#L69) · [`snapshot_inner`:83](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L83) · [`load`:25](../../../src/db/postgres_qolip/catalog_page.rs#L25)
- **UPDATE** [`move_item_group_parent`:137](../../../src/db/postgres_admin_catalog_parts/part_02.rs#L137)
- **Bog‘liq kartalar** [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) · [BR-PLAN-006](../rules/plan.md#br-plan-006) · [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)

## DB-038

`mini_item_manual_covers` · TABLE

- **Yaratish** [`migrations/postgres/0236_manual_item_cover_images.sql:1`](../../../migrations/postgres/0236_manual_item_cover_images.sql#L1) `mini_item_manual_covers` · [`PRIMARY KEY`:2](../../../migrations/postgres/0236_manual_item_cover_images.sql#L2) · [`REFERENCES`:2](../../../migrations/postgres/0236_manual_item_cover_images.sql#L2) · [`UNIQUE`:3](../../../migrations/postgres/0236_manual_item_cover_images.sql#L3) · [`CHECK`:4](../../../migrations/postgres/0236_manual_item_cover_images.sql#L4)
- **INSERT** [`save_manual_item_cover`:101](../../../src/db/postgres_admin_catalog/helpers.rs#L101)
- **SELECT** [`save_manual_item_cover`:89](../../../src/db/postgres_admin_catalog/helpers.rs#L89)
- **Bog‘liq kartalar** [BR-CATALOG-008](../rules/catalog.md#br-catalog-008)

## DB-039

`mini_items` · TABLE

- **Yaratish** [`migrations/postgres/0001_mini_erp_foundation.sql:102`](../../../migrations/postgres/0001_mini_erp_foundation.sql#L102) `mini_items` · [`PRIMARY KEY`:103](../../../migrations/postgres/0001_mini_erp_foundation.sql#L103) · [`REFERENCES`:107](../../../migrations/postgres/0001_mini_erp_foundation.sql#L107) · [`CHECK`:111](../../../migrations/postgres/0001_mini_erp_foundation.sql#L111)
- **O‘zgarishlar va indekslar** [`0001`:1040](../../../migrations/postgres/0001_mini_erp_foundation.sql#L1040) · [`0002`:10](../../../migrations/postgres/0002_order_integrity.sql#L10) · [`0018`:6](../../../migrations/postgres/0018_item_master_without_warehouse.sql#L6) · [`0150`:3](../../../migrations/postgres/0150_qolip_exact_product_lookup.sql#L3) · [`0169`:99](../../../migrations/postgres/0169_combo_catalog.sql#L99) · [`0225`:1](../../../migrations/postgres/0225_item_cover_images.sql#L1)
- **DELETE** [`delete_item_safely`:214](../../../src/db/postgres_admin_catalog/helpers.rs#L214) · [`delete_owned_material`:378](../../../src/db/postgres_preparation/materials.rs#L378)
- **INSERT** [`insert_item_with_customer`:94](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L94) · [`revision`:30](../../../src/db/postgres_combo/writes.rs#L30) · [`create_material`:35](../../../src/db/postgres_preparation_parts/create_material.rs#L35)
- **SELECT** [`customerless_items_in_subtree`:112](../../../src/db/postgres_admin_catalog/customer_policy.rs#L112) · [`save_manual_item_cover`:73](../../../src/db/postgres_admin_catalog/helpers.rs#L73) · [`update_item_identity`:137](../../../src/db/postgres_admin_catalog/helpers.rs#L137) · [`delete_item_safely`:199](../../../src/db/postgres_admin_catalog/helpers.rs#L199) · [`insert_item_with_customer`:82](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L82) · [`update_item_groups_bulk_atomic`:161](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L161) · [`items_page_in_groups`:213](../../../src/db/postgres_admin_catalog_parts/part_01.rs#L213) · [`reusable_calculation`:132](../../../src/db/postgres_calculate_order.rs#L132) · [`components`:53](../../../src/db/postgres_combo/validation.rs#L53) · [`unassign_customer_item_guarded`:213](../../../src/db/postgres_customer.rs#L213) · [`inventory_asset_projection`:55](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L55) · [`cutting_receipt_item`:308](../../../src/db/postgres_preparation/cutting_work.rs#L308) · [`formula_orders`:53](../../../src/db/postgres_preparation/formula_orders.rs#L53) · [`formula_print_snapshot`:36](../../../src/db/postgres_preparation/formula_print_snapshot.rs#L36) · [`material_warehouse_options`:45](../../../src/db/postgres_preparation/materials.rs#L45) · [`update_inventory_roll_notes`:152](../../../src/db/postgres_preparation/output_notes.rs#L152) · [`paddon_material`:400](../../../src/db/postgres_preparation/paddons.rs#L400) · [`received_preparation_lot`:16](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L16) · [`consume`:53](../../../src/db/postgres_preparation_parts/consume.rs#L53) · [`snapshot_inner`:112](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L112) · [`use_worker_material`:158](../../../src/db/postgres_production_map/worker_material_use.rs#L158) · [`load`:32](../../../src/db/postgres_qolip/catalog_page.rs#L32) · [`save_checkout_tx`:73](../../../src/db/postgres_qolip/checkouts.rs#L73) · [`save_location`:51](../../../src/db/postgres_qolip/locations.rs#L51) · [`transfer`:59](../../../src/db/postgres_qolip/product_transfer.rs#L59) · [`send`:215](../../../src/db/postgres_qolip/reworks.rs#L215) · [`reuse`:108](../../../src/db/postgres_qolip/shared_sets.rs#L108)
- **UPDATE** [`update_item_identity`:152](../../../src/db/postgres_admin_catalog/helpers.rs#L152) · [`update_item_groups_bulk_atomic`:180](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L180) · [`rename_owned_material`:106](../../../src/db/postgres_preparation/materials.rs#L106)
- **Bog‘liq kartalar** [BR-MATERIAL-007](../rules/material.md#br-material-007) · [BR-HISTORY-007](../rules/history.md#br-history-007) · [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-PREP-012](../rules/prep.md#br-prep-012) · [BR-PREP-014](../rules/prep.md#br-prep-014) · [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-008](../rules/formula.md#br-formula-008) · [BR-PADDON-012](../rules/paddon.md#br-paddon-012) · [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) · [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) · [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) · [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) · [BR-QOLIP-010](../rules/qolip.md#br-qolip-010) · [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-PLAN-001](../rules/plan.md#br-plan-001) · [BR-PLAN-006](../rules/plan.md#br-plan-006) · [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) · [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) · [BR-CATALOG-003](../rules/catalog.md#br-catalog-003) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005) · [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) · [BR-CATALOG-007](../rules/catalog.md#br-catalog-007) · [BR-CATALOG-008](../rules/catalog.md#br-catalog-008)
