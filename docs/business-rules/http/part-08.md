# HTTP · API-169 – API-192

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-169

`GET /v1/mobile/admin/raw-material-assignments/lookup` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_assignment_lookup`:23](../../../src/http/router/mobile/admin_route_parts/material.rs#L23) → [`raw_material_assignment_lookup`:167](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L167) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`, `ApparatusQueueManage`
- **V2** [`_load`:90](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart#L90) → [`adminRawMaterialLookup`:204](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L204) · [`lookupProgressQr`:35](../../../../accord_mobile_v2/lib/src/features/production/data/progress_qr_lookup.dart#L35) → [`adminRawMaterialLookup`:204](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L204)
- **Qoidalar** [BR-STOCK-016](../rules/stock.md#br-stock-016)

## API-170

`GET /v1/mobile/admin/raw-material-assignments/orders` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_assignment_orders`:27](../../../src/http/router/mobile/admin_route_parts/material.rs#L27) → [`raw_material_assignment_orders`:222](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L222) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`
- **V2** [`_loadMaterialTaminotchiKirimOrders`:338](../../../../accord_mobile_v2/lib/src/features/gscale/presentation/gscale_mode_screen.dart#L338) → [`adminRawMaterialAssignmentOrders`:337](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L337) · [`_load`:27](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/assignment_loading_and_scanning.dart#L27) → [`adminRawMaterialAssignmentOrders`:337](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L337)
- **Qoidalar** [BR-MATERIAL-002](../rules/material.md#br-material-002)

## API-171

`GET /v1/mobile/admin/raw-material-history` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_history`:67](../../../src/http/router/mobile/admin_route_parts/material.rs#L67) → [`raw_material_history`:1](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L1) · `authorize_any_capability`, `AdminAccess`, `CatalogItemRead`, `RawMaterialAssign`
- **V2** [`_loadHistory`:35](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/material_taminotchi_home_screen_widgets_part_01.dart#L35) → [`adminRawMaterialHistory`:338](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L338)
- **Qoidalar** [BR-STOCK-012](../rules/stock.md#br-stock-012) · [BR-MATERIAL-010](../rules/material.md#br-material-010)

## API-172

`POST /v1/mobile/admin/raw-material-intake` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::raw_material_intake`:47](../../../src/http/router/mobile/admin_route_parts/material.rs#L47) → [`raw_material_intake`:105](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L105) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_receiveAdditionalMaterialFromQuickScan`:3573](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3573) → [`adminReceiveRawMaterialForActiveOrder`:98](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L98)
- **Qoidalar** [BR-MATERIAL-005](../rules/material.md#br-material-005) · [BR-MATERIAL-003](../rules/material.md#br-material-003) · [BR-MATERIAL-010](../rules/material.md#br-material-010)

## API-173

`GET /v1/mobile/admin/raw-material-intake-candidates` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::raw_material_intake_candidates`:51](../../../src/http/router/mobile/admin_route_parts/material.rs#L51) → [`raw_material_intake_candidates`:1](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L1) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`_fetchMaterialAssignments`:1193](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1193) → [`adminRawMaterialIntakeCandidates`:303](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L303)
- **Qoidalar** [BR-MATERIAL-003](../rules/material.md#br-material-003) · [BR-MATERIAL-005](../rules/material.md#br-material-005) · [BR-MATERIAL-010](../rules/material.md#br-material-010)

## API-174

`GET /v1/mobile/admin/raw-material-rules` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_rules`:7](../../../src/http/router/mobile/admin_route_parts/material.rs#L7) → [`raw_material_rules`:379](../../../src/http/handlers/admin/production_maps/raw_materials.rs#L379) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `RawMaterialRuleManage`
- **V2** [`_load`:8](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/settings/settings_actions.dart#L8) → [`adminRawMaterialRules`:11](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L11) · [`brigaderRoutes`:34](../../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L34) → [`adminRawMaterialRules`:11](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L11)
- **Qoidalar** [BR-MATERIAL-009](../rules/material.md#br-material-009)

## API-175

`PUT /v1/mobile/admin/raw-material-rules` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_rules`:7](../../../src/http/router/mobile/admin_route_parts/material.rs#L7) → [`raw_material_rules`:379](../../../src/http/handlers/admin/production_maps/raw_materials.rs#L379) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `RawMaterialRuleManage`
- **V2** [`_save`:130](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/settings/settings_actions.dart#L130) → [`adminSaveRawMaterialRule`:103](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L103) · [`_setRequiresMaterial`:187](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/settings/settings_actions.dart#L187) → [`adminSaveRawMaterialRule`:103](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L103)
- **Qoidalar** [BR-MATERIAL-009](../rules/material.md#br-material-009)

## API-176

`GET /v1/mobile/admin/raw-material-start-receipt` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_start_receipt`:4](../../../src/http/router/mobile/admin_route_parts/material.rs#L4) → [`raw_material_start_receipt`:33](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L33) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_receiveScannedMaterialAtApparatus`:211](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/material_delivery.dart#L211) → [`adminMaterialStartDeliveryCandidates`:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_start_receipt.dart#L77) · [`_receiveScannedMaterialAtApparatus`:231](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/material_delivery.dart#L231) → [`adminReceiveMaterialForStart`:109](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_start_receipt.dart#L109) → [`adminMaterialStartDeliveryCandidates`:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_start_receipt.dart#L77)
- **Qoidalar** [BR-MATERIAL-004](../rules/material.md#br-material-004)

## API-177

`POST /v1/mobile/admin/raw-material-start-receipt` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_start_receipt`:4](../../../src/http/router/mobile/admin_route_parts/material.rs#L4) → [`raw_material_start_receipt`:33](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L33) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_receiveScannedMaterialAtApparatus`:231](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/material_delivery.dart#L231) → [`adminReceiveMaterialForStart`:144](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_start_receipt.dart#L144)
- **Qoidalar** [BR-MATERIAL-004](../rules/material.md#br-material-004)

## API-178

`GET /v1/mobile/admin/raw-material-start-requirements` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::raw_material_start_requirements`:19](../../../src/http/router/mobile/admin_route_parts/material.rs#L19) → [`raw_material_start_requirements`:183](../../../src/http/handlers/admin/production_maps/raw_materials.rs#L183) · `authorize_any_capability`, `require_order_scope`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`_fetchMaterialAssignments`:1171](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1171) → [`adminRawMaterialStartRequirements`:258](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L258) · [`adminApparatusQueueActionResult`:117](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result.dart#L117) → [`_adminApparatusQueueActionResultTestMode`:544](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_test_mode_MobileApiAdminQueueActionResultTestMode_resplit_class_MobileApiAdminQueueActionResultTestMode_resplit2_methods_01.dart#L544) → [`_runStart`:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_test_mode_start.dart#L77) → [`adminRawMaterialStartRequirements`:258](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L258)
- **Qoidalar** [BR-MATERIAL-001](../rules/material.md#br-material-001) · [BR-MATERIAL-003](../rules/material.md#br-material-003) · [BR-MATERIAL-010](../rules/material.md#br-material-010)

## API-179

`DELETE /v1/mobile/admin/raw-material-stock` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_stock`:55](../../../src/http/router/mobile/admin_route_parts/material.rs#L55) → [`raw_material_stock`:1](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L1) · `authorize_any_capability`, `AdminAccess`, `CatalogItemRead`, `RawMaterialAssign`
- **V2** [`_deleteRawMaterial`:417](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L417) → [`adminDeleteRawMaterialStock`:397](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L397)
- **Qoidalar** [BR-STOCK-014](../rules/stock.md#br-stock-014)

## API-180

`GET /v1/mobile/admin/raw-material-stock` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_stock`:55](../../../src/http/router/mobile/admin_route_parts/material.rs#L55) → [`raw_material_stock`:1](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L1) · `authorize_any_capability`, `AdminAccess`, `CatalogItemRead`, `RawMaterialAssign`
- **V2** [`_loadDetail`:98](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart#L98) → [`adminRawMaterialStock`:243](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L243)
- **Qoidalar** [BR-STOCK-012](../rules/stock.md#br-stock-012)

## API-181

`PUT /v1/mobile/admin/raw-material-stock` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_stock`:55](../../../src/http/router/mobile/admin_route_parts/material.rs#L55) → [`raw_material_stock`:1](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L1) · `authorize_any_capability`, `AdminAccess`, `CatalogItemRead`, `RawMaterialAssign`
- **V2** [`_editRawStock`:66](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__WarehouseDetailsTabState_methods_02.dart#L66) → [`adminUpdateRawMaterialStock`:331](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L331)
- **Qoidalar** [BR-STOCK-013](../rules/stock.md#br-stock-013)

## API-182

`POST /v1/mobile/admin/raw-material-stock/reprint/confirm` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_stock_reprint_confirm`:63](../../../src/http/router/mobile/admin_route_parts/material.rs#L63) → [`raw_material_stock_reprint_confirm`:74](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L74) · `authorize_any_capability`, `require_material_reprint_capabilities`, `RawMaterialAssign`, `GscalePrint`
- **V2** [`_reprint`:146](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_declarations_part_03.dart#L146) → [`adminConfirmRawMaterialStockReprint`:88](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L88) · [`_reprintArchiveReceipt`:126](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_05.dart#L126) → [`adminConfirmRawMaterialStockReprint`:88](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L88)
- **Qoidalar** [BR-STOCK-015](../rules/stock.md#br-stock-015)

## API-183

`POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_stock_reprint_prepare`:59](../../../src/http/router/mobile/admin_route_parts/material.rs#L59) → [`raw_material_stock_reprint_prepare`:15](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L15) · `authorize_any_capability`, `require_material_reprint_capabilities`, `RawMaterialAssign`, `GscalePrint`
- **V2** [`_reprint`:128](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_declarations_part_03.dart#L128) → [`adminPrepareRawMaterialStockReprint`:61](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L61) · [`_reprintArchiveReceipt`:73](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_05.dart#L73) → [`adminPrepareRawMaterialStockReprint`:61](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L61)
- **Qoidalar** [BR-STOCK-015](../rules/stock.md#br-stock-015)

## API-184

`GET /v1/mobile/admin/role-assignments` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::role_assignments`:4](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L4) → [`role_assignments`:59](../../../src/http/handlers/admin/system/roles.rs#L59) · `authorize_any_capability`, `require_capability`, `require_brigader_identity_target`, `RoleCapabilityRead`, `RoleCapabilityManage`, `BrigaderAccess`
- **V2** [`_fetch`:35](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart#L35) → [`adminRoleAssignments`:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L32) · [`_loadWarehouseAssigneeUsers`:134](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_widgets_part_01.dart#L134) → [`adminRoleAssignments`:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L32)
- **Qoidalar** [BR-ACCESS-008](../rules/access.md#br-access-008)

## API-185

`PUT /v1/mobile/admin/role-assignments` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::role_assignments`:4](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L4) → [`role_assignments`:59](../../../src/http/handlers/admin/system/roles.rs#L59) · `authorize_any_capability`, `require_capability`, `require_brigader_identity_target`, `RoleCapabilityRead`, `RoleCapabilityManage`, `BrigaderAccess`
- **V2** [`_assignRole`:170](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart#L170) → [`adminUpsertRoleAssignment`:401](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L401) · [`_saveWorkerApparatus`:196](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L196) → [`adminUpsertRoleAssignment`:401](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L401)
- **Qoidalar** [BR-ACCESS-008](../rules/access.md#br-access-008)

## API-186

`GET /v1/mobile/admin/roles` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::roles`:36](../../../src/http/router/mobile/admin_route_parts/identity.rs#L36) → [`roles`:15](../../../src/http/handlers/admin/system/roles.rs#L15) · `authorize_any_capability`, `require_capability`, `RoleCapabilityRead`, `RoleCapabilityManage`
- **V2** [`_fetch`:34](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart#L34) → [`adminRoles`:10](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L10) · [`build`:202](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart#L202) → [`adminRoles`:10](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L10) · [`_openRoleEditor`:124](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart#L124) → [`adminUpsertRole`:19](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L19)
- **Qoidalar** [BR-ACCESS-007](../rules/access.md#br-access-007)

## API-187

`PUT /v1/mobile/admin/roles` · B R I S **× × × ×**

- **ERP** [`ANY · admin::roles`:36](../../../src/http/router/mobile/admin_route_parts/identity.rs#L36) → [`roles`:15](../../../src/http/handlers/admin/system/roles.rs#L15) · `authorize_any_capability`, `require_capability`, `RoleCapabilityRead`, `RoleCapabilityManage`
- **V2** [`_openRoleEditor`:124](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart#L124) → [`adminUpsertRole`:19](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L19)
- **Qoidalar** [BR-ACCESS-007](../rules/access.md#br-access-007)

## API-188

`GET /v1/mobile/admin/system-users` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::system_users`:54](../../../src/http/router/mobile/admin_route_parts/identity.rs#L54) → [`system_users`:11](../../../src/http/handlers/admin/system_users.rs#L11) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-ACCESS-009](../rules/access.md#br-access-009)

## API-189

`POST /v1/mobile/admin/system-users` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::system_users`:54](../../../src/http/router/mobile/admin_route_parts/identity.rs#L54) → [`system_users`:11](../../../src/http/handlers/admin/system_users.rs#L11) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`createRoleAccount`:71](../../../../accord_mobile_v2/lib/src/features/directory/data/user_creation_repository.dart#L71) → [`adminCreateSystemUser`:214](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L214)
- **Qoidalar** [BR-ACCESS-009](../rules/access.md#br-access-009)

## API-190

`PUT /v1/mobile/admin/system-users` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::system_users`:54](../../../src/http/router/mobile/admin_route_parts/identity.rs#L54) → [`system_users`:11](../../../src/http/handlers/admin/system_users.rs#L11) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_savePhone`:187](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/worker_actions.dart#L187) → [`adminUpdateSystemUserPhone`:247](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L247)
- **Qoidalar** [BR-ACCESS-009](../rules/access.md#br-access-009)

## API-191

`POST /v1/mobile/admin/system-users/code/regenerate` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::system_user_code_regenerate`:59](../../../src/http/router/mobile/admin_route_parts/identity.rs#L59) → [`system_user_code_regenerate`:73](../../../src/http/handlers/admin/system_users.rs#L73) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`createRoleAccount`:77](../../../../accord_mobile_v2/lib/src/features/directory/data/user_creation_repository.dart#L77) → [`adminRegenerateSystemUserCode`:325](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L325) · [`_regenerateCode`:245](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/worker_actions.dart#L245) → [`adminRegenerateSystemUserCode`:325](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L325)
- **Qoidalar** [BR-ACCESS-009](../rules/access.md#br-access-009)

## API-192

`GET /v1/mobile/admin/system-users/detail` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::system_user_detail`:55](../../../src/http/router/mobile/admin_route_parts/identity.rs#L55) → [`system_user_detail`:47](../../../src/http/handlers/admin/system_users.rs#L47) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_loadDetail`:20](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/worker_actions.dart#L20) → [`adminSystemUserDetail`:287](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L287)
- **Qoidalar** [BR-ACCESS-009](../rules/access.md#br-access-009)
