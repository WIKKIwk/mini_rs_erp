# HTTP · API-025 – API-048

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-025

`GET /v1/mobile/admin/customers/list` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::customer_list`:84](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L84) → [`customer_list`:51](../../../src/http/handlers/admin/customers.rs#L51) · `authorize_capability`, `CustomerDirectoryRead`
- **V2** [`_manageCustomers`:291](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_models_part_02.dart#L291) → [`adminCustomers`:45](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_02.dart#L45) · [`_fetch`:38](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart#L38) → [`adminCustomers`:45](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_02.dart#L45)
- **Qoidalar** [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)

## API-026

`POST /v1/mobile/admin/emergency-reset/orders` · B R I S **× × × ×**

- **ERP** [`POST · admin::reset_orders`:86](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L86) → [`reset_orders`:25](../../../src/http/handlers/admin/system/emergency_reset.rs#L25) · `authorize_capability`, `AdminAccess`
- **V2** [`_resetOrders`:90](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_emergency_reset_screen.dart#L90) → [`adminResetOrders`:30](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L30)
- **Qoidalar** [BR-MAP-013](../rules/map.md#br-map-013)

## API-027

`GET /v1/mobile/admin/factory-locations` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::factory_locations`:139](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L139) → [`factory_locations`:3](../../../src/http/handlers/admin/system/factory_locations.rs#L3) · `authorize_capability`, `FactoryLocationManage`
- **V2** [`_load`:35](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_locations_screen_widgets_part_01.dart#L35) → [`adminFactoryLocations`:22](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_factory_locations.dart#L22) · [`build`:236](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_locations_screen_widgets_part_01.dart#L236) → [`adminFactoryLocations`:22](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_factory_locations.dart#L22)
- **Qoidalar** [BR-MACHINE-010](../rules/machine.md#br-machine-010)

## API-028

`POST /v1/mobile/admin/factory-locations` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::factory_locations`:139](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L139) → [`factory_locations`:3](../../../src/http/handlers/admin/system/factory_locations.rs#L3) · `authorize_capability`, `FactoryLocationManage`
- **V2** [`_openEditor`:77](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_locations_screen_widgets_part_01.dart#L77) → [`adminCreateFactoryLocation`:84](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_factory_locations.dart#L84)
- **Qoidalar** [BR-MACHINE-010](../rules/machine.md#br-machine-010)

## API-029

`PUT /v1/mobile/admin/factory-locations/{id}` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::factory_location`:143](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L143) → [`factory_location`:30](../../../src/http/handlers/admin/system/factory_locations.rs#L30) · `authorize_capability`, `FactoryLocationManage`
- **V2** [`_rename`:161](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_locations_screen_widgets_part_01.dart#L161) → [`adminUpdateFactoryLocation`:158](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_factory_locations.dart#L158) (yig‘ma) · [`_setActive`:198](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_locations_screen_widgets_part_01.dart#L198) → [`adminUpdateFactoryLocation`:158](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_factory_locations.dart#L158) (yig‘ma)
- **Qoidalar** [BR-MACHINE-010](../rules/machine.md#br-machine-010)

## API-030

`PUT /v1/mobile/admin/factory-locations/{id}/apparatus` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::factory_location_apparatus`:147](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L147) → [`factory_location_apparatus`:50](../../../src/http/handlers/admin/system/factory_locations.rs#L50) · `authorize_capability`, `FactoryLocationManage`
- **V2** [`_openEditor`:87](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_locations_screen_widgets_part_01.dart#L87) → [`adminReplaceFactoryLocationApparatus`:217](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_factory_locations.dart#L217) (yig‘ma)
- **Qoidalar** [BR-MACHINE-010](../rules/machine.md#br-machine-010)

## API-031

`GET /v1/mobile/admin/inventory/assets` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::inventory_assets`:7](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L7) → [`inventory_assets`:29](../../../src/http/handlers/admin/system/inventory_movements.rs#L29)
- **V2** [`FactoryMapStock`:25](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L25) → [`inventoryAssets`:129](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L129) · [`_loadDetail`:125](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart#L125) → [`inventoryAssets`:129](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L129)
- **Qoidalar** [BR-MACHINE-012](../rules/machine.md#br-machine-012) · [BR-STOCK-001](../rules/stock.md#br-stock-001)

## API-032

`GET /v1/mobile/admin/inventory/live` · B R I S **✓ × WS ×**

- **ERP** [`GET · admin::inventory_live`:11](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L11) → [`inventory_live`:82](../../../src/http/handlers/admin/system/inventory_live.rs#L82) · `require_inventory_access`
- **V2** [`_loadAssets`:332](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_01.dart#L332) → [`ensure`:336](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L336) → [`_connect`:359](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L359) → [`InventoryViewStore`:33](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L33) → [`_openLive`:216](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L216) · [`_loadTransfers`:445](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_01.dart#L445) → [`ensure`:336](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L336) → [`_connect`:359](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L359) → [`InventoryViewStore`:33](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L33) → [`_openLive`:216](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L216)
- **Qoidalar** [BR-STOCK-008](../rules/stock.md#br-stock-008)

## API-033

`GET /v1/mobile/admin/inventory/locations` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::inventory_locations`:3](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L3) → [`inventory_locations`:9](../../../src/http/handlers/admin/system/inventory_movements.rs#L9)
- **V2** [`FactoryMapStock`:23](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L23) → [`inventoryLocations`:19](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L19) · [`_loadDetail`:102](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart#L102) → [`inventoryLocations`:19](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L19)
- **Qoidalar** [BR-MACHINE-012](../rules/machine.md#br-machine-012) · [BR-STOCK-001](../rules/stock.md#br-stock-001)

## API-034

`POST /v1/mobile/admin/inventory/relocations` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::inventory_relocations`:15](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L15) → [`inventory_relocations`:151](../../../src/http/handlers/admin/system/inventory_movements.rs#L151)
- **V2** [`_relocate`:334](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L334) → [`inventoryRelocate`:230](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L230) · [`_returnToWarehouse`:363](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/material_state_locations_tab_MaterialStateLocationsTabState_resplit_methods_01.dart#L363) → [`inventoryRelocate`:230](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L230)
- **Qoidalar** [BR-STOCK-002](../rules/stock.md#br-stock-002)

## API-035

`POST /v1/mobile/admin/inventory/relocations/batch` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::inventory_relocations_batch`:19](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L19) → [`inventory_relocations_batch`:175](../../../src/http/handlers/admin/system/inventory_movements.rs#L175)
- **V2** [`_relocateSelectedAssets`:260](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L260) → [`inventoryRelocateBatch`:340](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L340)
- **Qoidalar** [BR-STOCK-002](../rules/stock.md#br-stock-002)

## API-036

`POST /v1/mobile/admin/inventory/returns/batch` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::inventory_returns_batch`:23](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L23) → [`inventory_returns_batch`:205](../../../src/http/handlers/admin/system/inventory_movements.rs#L205)
- **V2** [`returnSelectedAssets`:265](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/material_state_locations_tab_MaterialStateLocationsTabState_resplit_methods_01.dart#L265) → [`inventoryReturnToWarehousesBatch`:87](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L87)
- **Qoidalar** [BR-STOCK-003](../rules/stock.md#br-stock-003)

## API-037

`GET /v1/mobile/admin/inventory/transfers` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::inventory_transfers`:27](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L27) → [`inventory_transfers`:235](../../../src/http/handlers/admin/system/inventory_movements.rs#L235)
- **V2** [`_loadSnapshot`:241](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L241) → [`inventoryTransfers`:150](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L150)
- **Qoidalar** [BR-STOCK-001](../rules/stock.md#br-stock-001)

## API-038

`POST /v1/mobile/admin/inventory/transfers` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::inventory_transfers`:27](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L27) → [`inventory_transfers`:235](../../../src/http/handlers/admin/system/inventory_movements.rs#L235)
- **V2** [`submit`:18](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_transfer.dart#L18) → [`inventoryCreateTransfer`:293](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L293)
- **Qoidalar** [BR-STOCK-004](../rules/stock.md#br-stock-004) · [BR-STOCK-005](../rules/stock.md#br-stock-005)

## API-039

`POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::inventory_transfer_action`:31](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L31) → [`inventory_transfer_action`:270](../../../src/http/handlers/admin/system/inventory_movements.rs#L270)
- **V2** [`_act`:58](../../../../accord_mobile_v2/lib/src/features/chat/presentation/widgets/chat_inventory_transfer_request_card.dart#L58) → [`inventoryTransferAction`:114](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_03.dart#L114) (yig‘ma) · [`_transferAction`:590](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L590) → [`inventoryTransferAction`:114](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_03.dart#L114) (yig‘ma)
- **Qoidalar** [BR-STOCK-005](../rules/stock.md#br-stock-005) · [BR-STOCK-006](../rules/stock.md#br-stock-006) · [BR-STOCK-007](../rules/stock.md#br-stock-007)

## API-040

`PUT /v1/mobile/admin/inventory/transfers/{id}/{action}` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::inventory_transfer_action`:31](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L31) → [`inventory_transfer_action`:270](../../../src/http/handlers/admin/system/inventory_movements.rs#L270)
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-STOCK-005](../rules/stock.md#br-stock-005) · [BR-STOCK-006](../rules/stock.md#br-stock-006) · [BR-STOCK-007](../rules/stock.md#br-stock-007)

## API-041

`GET /v1/mobile/admin/item-groups` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::item_groups`:64](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L64) → [`item_groups`:460](../../../src/http/handlers/admin/customers.rs#L460) · `authorize_any_capability`, `require_capability`, `CatalogItemGroupRead`, `CatalogItemGroupManage`
- **V2** [`_changeGroup`:214](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_models_part_02.dart#L214) → [`adminItemGroups`:10](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_item_groups.dart#L10) · [`_loadInitial`:65](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_group_bulk_move_screen__AdminItemGroupBulkMoveTabState_methods_01.dart#L65) → [`adminItemGroups`:10](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_item_groups.dart#L10)
- **Qoidalar** [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)

## API-042

`POST /v1/mobile/admin/item-groups` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::item_groups`:64](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L64) → [`item_groups`:460](../../../src/http/handlers/admin/customers.rs#L460) · `authorize_any_capability`, `require_capability`, `CatalogItemGroupRead`, `CatalogItemGroupManage`
- **V2** [`_save`:264](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_group_create_screen_widgets_part_01.dart#L264) → [`adminCreateItemGroup`:39](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_item_groups.dart#L39)
- **Qoidalar** [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)

## API-043

`PUT /v1/mobile/admin/item-groups` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::item_groups`:64](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L64) → [`item_groups`:460](../../../src/http/handlers/admin/customers.rs#L460) · `authorize_any_capability`, `require_capability`, `CatalogItemGroupRead`, `CatalogItemGroupManage`
- **V2** [`_move`:84](../../../../accord_mobile_v2/lib/src/features/admin/presentation/widgets/admin_item_group_parent_move_panel.dart#L84) → [`adminMoveItemGroupParent`:59](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_item_groups.dart#L59)
- **Qoidalar** [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)

## API-044

`GET /v1/mobile/admin/item-groups/tree` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::item_group_tree`:60](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L60) → [`item_group_tree`:1](../../../src/http/handlers/admin/customers_parts/item_group_tree.rs#L1) · `authorize_any_capability`, `CatalogItemGroupRead`, `GscaleCatalogRead`
- **V2** [`FactoryMapStock`:31](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L31) → [`adminItemGroupTree`:26](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_item_groups.dart#L26) · [`_loadItemGroupTree`:40](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_group_create_screen_widgets_part_01.dart#L40) → [`adminItemGroupTree`:26](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_item_groups.dart#L26)
- **Qoidalar** [BR-MACHINE-012](../rules/machine.md#br-machine-012) · [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)

## API-045

`GET /v1/mobile/admin/items` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::items`:109](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L109) → [`items`:281](../../../src/http/handlers/admin/customers.rs#L281) · `authorize_any_capability`, `require_capability`, `require_material_item_group_scope`, `CatalogItemRead`, `CatalogItemCreate`, `GscaleCatalogRead`
- **V2** [`_loadInitial`:66](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_group_bulk_move_screen__AdminItemGroupBulkMoveTabState_methods_01.dart#L66) → [`adminItemsPage`:201](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L201) · [`_loadMore`:125](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_group_bulk_move_screen__AdminItemGroupBulkMoveTabState_methods_01.dart#L125) → [`adminItemsPage`:201](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L201)
- **Qoidalar** [BR-MACHINE-012](../rules/machine.md#br-machine-012) · [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)

## API-046

`POST /v1/mobile/admin/items` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::items`:109](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L109) → [`items`:281](../../../src/http/handlers/admin/customers.rs#L281) · `authorize_any_capability`, `require_capability`, `require_material_item_group_scope`, `CatalogItemRead`, `CatalogItemCreate`, `GscaleCatalogRead`
- **V2** [`_save`:113](../../../../accord_mobile_v2/lib/src/features/catalog/presentation/item_creation_actions.dart#L113) → [`adminCreateItem`:339](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L339)
- **Qoidalar** [BR-CATALOG-002](../rules/catalog.md#br-catalog-002)

## API-047

`POST /v1/mobile/admin/items/bulk-move-group` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::items_bulk_move_group`:56](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L56) → [`items_bulk_move_group`:3](../../../src/http/handlers/admin/system/catalog.rs#L3) · `authorize_capability`, `CatalogItemBulkMove`
- **V2** [`_moveSelected`:200](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_group_bulk_move_screen__AdminItemGroupBulkMoveTabState_methods_01.dart#L200) → [`adminMoveItemsToGroup`:319](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L319) · [`moveSelected`:321](../../../../accord_mobile_v2/lib/src/features/catalog/presentation/widgets/item_catalog_list.dart#L321) → [`adminMoveItemsToGroup`:319](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L319)
- **Qoidalar** [BR-CATALOG-007](../rules/catalog.md#br-catalog-007)

## API-048

`DELETE /v1/mobile/admin/items/detail` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::item_detail`:111](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L111) → [`item_detail`:123](../../../src/http/handlers/admin/items.rs#L123) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `CatalogItemRead`
- **V2** [`_delete`:183](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_models_part_02.dart#L183) → [`adminDeleteItem`:206](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart#L206)
- **Qoidalar** [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)
