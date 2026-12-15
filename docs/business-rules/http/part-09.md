# HTTP · API-193 – API-216

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-193

`GET /v1/mobile/admin/training/apparatus` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_apparatus_modes`:77](../../../src/http/router/mobile/admin_route_parts/production.rs#L77) → [`training_apparatus_modes`:57](../../../src/http/handlers/admin/training_parts/part_07.rs#L57) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_load`:18](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_01.dart#L18) → [`adminTrainingApparatusModes`:26](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L26) · [`_load`:16](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L16) → [`adminTrainingApparatus`:7](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L7) → [`adminTrainingApparatusModes`:26](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L26)
- **Qoidalar** [BR-TRAIN-001](../rules/train.md#br-train-001)

## API-194

`PUT /v1/mobile/admin/training/apparatus` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_apparatus_modes`:77](../../../src/http/router/mobile/admin_route_parts/production.rs#L77) → [`training_apparatus_modes`:57](../../../src/http/handlers/admin/training_parts/part_07.rs#L57) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_saveTraining`:35](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_02.dart#L35) → [`adminSetTrainingApparatusMode`:80](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L80) · [`_setTrainingEnabled`:144](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L144) → [`adminSetTrainingApparatusMode`:80](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L80)
- **Qoidalar** [BR-TRAIN-001](../rules/train.md#br-train-001)

## API-195

`GET /v1/mobile/admin/training/completed-orders` · B R I S **× × × ×**

- **ERP** [`GET · admin::training_completed_orders`:85](../../../src/http/router/mobile/admin_route_parts/production.rs#L85) → [`training_completed_orders`:123](../../../src/http/handlers/admin/training_parts/part_07.rs#L123) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`
- **V2** [`loadCompletedProductionOrders`:21](../../../../accord_mobile_v2/lib/src/features/production/data/production_orders_repository.dart#L21) → [`adminTrainingCompletedProductionMapOrders`:202](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L202)
- **Qoidalar** [BR-TRAIN-006](../rules/train.md#br-train-006)

## API-196

`DELETE /v1/mobile/admin/training/images` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_order_image_upload`:109](../../../src/http/router/mobile/admin_route_parts/production.rs#L109) → [`training_order_image_upload`:338](../../../src/http/handlers/admin/training_parts/part_07.rs#L338) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_pickImage`:314](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/widgets/returned_paint_sheet__ReturnedPaintSheetState_methods_01.dart#L314) → [`deleteReturnedPaintImage`:138](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L138) → [`deleteTrainingReturnedPaintImage`:178](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart#L178)
- **Qoidalar** [BR-TRAIN-008](../rules/train.md#br-train-008)

## API-197

`POST /v1/mobile/admin/training/images` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_order_image_upload`:109](../../../src/http/router/mobile/admin_route_parts/production.rs#L109) → [`training_order_image_upload`:338](../../../src/http/handlers/admin/training_parts/part_07.rs#L338) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_pickImage`:419](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/calculation_actions.dart#L419) → [`uploadTrainingCalculateOrderImage`:128](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart#L128) · [`_pickImage`:304](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/widgets/returned_paint_sheet__ReturnedPaintSheetState_methods_01.dart#L304) → [`uploadReturnedPaintImage`:92](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L92) → [`uploadTrainingReturnedPaintImage`:152](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart#L152)
- **Qoidalar** [BR-TRAIN-008](../rules/train.md#br-train-008)

## API-198

`GET /v1/mobile/admin/training/images/view` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_order_image_view`:113](../../../src/http/router/mobile/admin_route_parts/production.rs#L113) → [`training_order_image_view`:426](../../../src/http/handlers/admin/training_parts/part_07.rs#L426) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_download`:277](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/widgets/returned_paint_sheet_helpers_part_01.dart#L277) → [`downloadReturnedPaintImage`:224](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L224) (javobdagi URL)
- **Qoidalar** [BR-TRAIN-008](../rules/train.md#br-train-008)

## API-199

`DELETE /v1/mobile/admin/training/input-batches` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_input_batches`:101](../../../src/http/router/mobile/admin_route_parts/production.rs#L101) → [`training_input_batches`:304](../../../src/http/handlers/admin/training_parts/part_06.rs#L304) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_deleteTrainingInputBatch`:110](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_02.dart#L110) → [`adminDeleteTrainingInputBatch`:242](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L242)
- **Qoidalar** [BR-TRAIN-003](../rules/train.md#br-train-003)

## API-200

`GET /v1/mobile/admin/training/input-batches` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_input_batches`:101](../../../src/http/router/mobile/admin_route_parts/production.rs#L101) → [`training_input_batches`:304](../../../src/http/handlers/admin/training_parts/part_06.rs#L304) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_load`:32](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L32) → [`adminTrainingInputBatches`:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L32)
- **Qoidalar** [BR-TRAIN-003](../rules/train.md#br-train-003)

## API-201

`POST /v1/mobile/admin/training/input-batches` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_input_batches`:101](../../../src/http/router/mobile/admin_route_parts/production.rs#L101) → [`training_input_batches`:304](../../../src/http/handlers/admin/training_parts/part_06.rs#L304) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_generateTrainingInputBatch`:15](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_02.dart#L15) → [`adminGenerateTrainingInputBatch`:185](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L185) → [`adminGenerateTrainingInputBatches`:141](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L141)
- **Qoidalar** [BR-TRAIN-003](../rules/train.md#br-train-003)

## API-202

`DELETE /v1/mobile/admin/training/production-maps` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_production_maps`:93](../../../src/http/router/mobile/admin_route_parts/production.rs#L93) → [`training_production_maps`:248](../../../src/http/handlers/admin/training_parts/part_06.rs#L248) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_deleteTrainingOrder`:367](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L367) → [`adminDeleteTrainingProductionMap`:340](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L340)
- **Qoidalar** [BR-TRAIN-002](../rules/train.md#br-train-002)

## API-203

`GET /v1/mobile/admin/training/production-maps` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_production_maps`:93](../../../src/http/router/mobile/admin_route_parts/production.rs#L93) → [`training_production_maps`:248](../../../src/http/handlers/admin/training_parts/part_06.rs#L248) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_load`:20](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L20) → [`adminTrainingProductionMaps`:344](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L344)
- **Qoidalar** [BR-TRAIN-002](../rules/train.md#br-train-002)

## API-204

`PUT /v1/mobile/admin/training/production-maps` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_production_maps`:93](../../../src/http/router/mobile/admin_route_parts/production.rs#L93) → [`training_production_maps`:248](../../../src/http/handlers/admin/training_parts/part_06.rs#L248) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`adminSaveTrainingProductionMap`:276](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L276)
- **Qoidalar** [BR-TRAIN-002](../rules/train.md#br-train-002)

## API-205

`PUT /v1/mobile/admin/training/production-maps/with-order` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_production_map_save_with_order`:97](../../../src/http/router/mobile/admin_route_parts/production.rs#L97) → [`training_production_map_save_with_order`:2](../../../src/http/handlers/admin/training_parts/part_07.rs#L2) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_openTrainingOrder`:251](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/order_actions.dart#L251) → [`adminSaveTrainingProductionMapWithOrder`:87](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart#L87)
- **Qoidalar** [BR-TRAIN-002](../rules/train.md#br-train-002)

## API-206

`DELETE /v1/mobile/admin/training/raw-material-assignments` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_raw_material_assignments`:105](../../../src/http/router/mobile/admin_route_parts/production.rs#L105) → [`training_raw_material_assignments`:263](../../../src/http/handlers/admin/training_parts/part_07.rs#L263) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`
- **V2** [`_deleteTrainingMaterial`:192](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_02.dart#L192) → [`adminDeleteTrainingRawMaterial`:49](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_03.dart#L49)
- **Qoidalar** [BR-TRAIN-004](../rules/train.md#br-train-004)

## API-207

`GET /v1/mobile/admin/training/raw-material-assignments` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_raw_material_assignments`:105](../../../src/http/router/mobile/admin_route_parts/production.rs#L105) → [`training_raw_material_assignments`:263](../../../src/http/handlers/admin/training_parts/part_07.rs#L263) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`
- **V2** [`_load`:24](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L24) → [`adminTrainingRawMaterialAssignments`:364](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_02.dart#L364)
- **Qoidalar** [BR-TRAIN-004](../rules/train.md#br-train-004)

## API-208

`POST /v1/mobile/admin/training/raw-material-assignments` · B R I S **× × × ×**

- **ERP** [`ANY · admin::training_raw_material_assignments`:105](../../../src/http/router/mobile/admin_route_parts/production.rs#L105) → [`training_raw_material_assignments`:263](../../../src/http/handlers/admin/training_parts/part_07.rs#L263) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`
- **V2** [`_linkTrainingMaterial`:82](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_03.dart#L82) → [`adminLinkTrainingRawMaterial`:45](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_declarations_part_02.dart#L45)
- **Qoidalar** [BR-TRAIN-004](../rules/train.md#br-train-004)

## API-209

`POST /v1/mobile/admin/training/restart` · B R I S **× × × ×**

- **ERP** [`POST · admin::training_restart`:81](../../../src/http/router/mobile/admin_route_parts/production.rs#L81) → [`training_restart`:94](../../../src/http/handlers/admin/training_parts/part_07.rs#L94) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_restartTraining`:201](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L201) → [`adminRestartTraining`:177](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L177)
- **Qoidalar** [BR-TRAIN-007](../rules/train.md#br-train-007)

## API-210

`GET /v1/mobile/admin/training/statuses` · B R I S **× × × ×**

- **ERP** [`GET · admin::training_order_statuses`:89](../../../src/http/router/mobile/admin_route_parts/production.rs#L89) → [`training_order_statuses`:168](../../../src/http/handlers/admin/training_parts/part_07.rs#L168) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_loadTrainingStatuses`:108](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_01.dart#L108) → [`adminTrainingOrderStatuses`:285](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L285)
- **Qoidalar** [BR-TRAIN-006](../rules/train.md#br-train-006)

## API-211

`DELETE /v1/mobile/admin/warehouses` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::warehouses`:35](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L35) → [`warehouses`:9](../../../src/http/handlers/admin/system/warehouses.rs#L9) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `CatalogItemRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `GscaleCatalogRead`
- **V2** [`_deleteWarehouse`:231](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__WarehouseSettingsTabState_methods_03.dart#L231) → [`adminDeleteWarehouse`:219](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L219)
- **Qoidalar** [BR-STOCK-010](../rules/stock.md#br-stock-010)

## API-212

`GET /v1/mobile/admin/warehouses` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::warehouses`:35](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L35) → [`warehouses`:9](../../../src/http/handlers/admin/system/warehouses.rs#L9) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `CatalogItemRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `GscaleCatalogRead`
- **V2** [`build`:68](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_models_resplit_part_01.dart#L68) → [`adminWarehouses`:353](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L353) · [`build`:74](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_models_resplit_part_01.dart#L74) → [`adminWarehouses`:353](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L353)
- **Qoidalar** [BR-STOCK-009](../rules/stock.md#br-stock-009)

## API-213

`POST /v1/mobile/admin/warehouses` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::warehouses`:35](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L35) → [`warehouses`:9](../../../src/http/handlers/admin/system/warehouses.rs#L9) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `CatalogItemRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `GscaleCatalogRead`
- **V2** [`_save`:244](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_widgets_part_01.dart#L244) → [`adminCreateWarehouse`:137](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L137)
- **Qoidalar** [BR-STOCK-010](../rules/stock.md#br-stock-010)

## API-214

`DELETE /v1/mobile/admin/warehouses/assignments` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::warehouse_assignments`:52](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L52) → [`warehouse_assignments`:300](../../../src/http/handlers/admin/system/warehouses.rs#L300) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `CatalogItemRead`, `RawMaterialAssign`, `InventoryMovementManage`
- **V2** [`_unassignUser`:159](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__WarehouseSettingsTabState_methods_03.dart#L159) → [`adminUnassignWarehouse`:367](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L367) · [`_removeWarehouse`:190](../../../../accord_mobile_v2/lib/src/features/directory/presentation/widgets/warehouse_assignment_editor.dart#L190) → [`adminUnassignWarehouse`:367](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L367)
- **Qoidalar** [BR-STOCK-011](../rules/stock.md#br-stock-011)

## API-215

`GET /v1/mobile/admin/warehouses/assignments` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::warehouse_assignments`:52](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L52) → [`warehouse_assignments`:300](../../../src/http/handlers/admin/system/warehouses.rs#L300) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `CatalogItemRead`, `RawMaterialAssign`, `InventoryMovementManage`
- **V2** [`_loadAssignedWarehouses`:11](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart#L11) → [`adminWarehouseAssignments`:253](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L253) · [`_load`:47](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart#L47) → [`adminWarehouseAssignments`:253](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L253)
- **Qoidalar** [BR-STOCK-011](../rules/stock.md#br-stock-011)

## API-216

`POST /v1/mobile/admin/warehouses/assignments` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::warehouse_assignments`:52](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L52) → [`warehouse_assignments`:300](../../../src/http/handlers/admin/system/warehouses.rs#L300) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `CatalogItemRead`, `RawMaterialAssign`, `InventoryMovementManage`
- **V2** [`_assignUser`:104](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__WarehouseSettingsTabState_methods_03.dart#L104) → [`adminAssignWarehouse`:310](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L310) · [`_save`:249](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_widgets_part_01.dart#L249) → [`adminAssignWarehouse`:310](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L310)
- **Qoidalar** [BR-STOCK-011](../rules/stock.md#br-stock-011)
