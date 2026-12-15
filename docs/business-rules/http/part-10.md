# HTTP · API-217 – API-240

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-217

`GET /v1/mobile/admin/warehouses/items` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::warehouse_items`:44](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L44) → [`warehouse_items`:187](../../../src/http/handlers/admin/system/warehouses.rs#L187) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `CatalogItemRead`, `RawMaterialAssign`, `InventoryMovementManage`
- **V2** [`_fetchItemsPage`:193](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__WarehouseDetailsTabState_methods_02.dart#L193) → [`adminWarehouseItemsPage`:244](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L244)
- **Qoidalar** [BR-STOCK-009](../rules/stock.md#br-stock-009)

## API-218

`GET /v1/mobile/admin/warehouses/items/rolls` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::warehouse_item_rolls`:48](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L48) → [`warehouse_item_rolls`:242](../../../src/http/handlers/admin/system/warehouses.rs#L242) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `CatalogItemRead`, `RawMaterialAssign`, `InventoryMovementManage`
- **V2** [`_showWarehouseItemRolls`:23](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__WarehouseDetailsTabState_methods_02.dart#L23) → [`adminWarehouseItemRolls`:291](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L291)
- **Qoidalar** [BR-STOCK-009](../rules/stock.md#br-stock-009)

## API-219

`GET /v1/mobile/admin/warehouses/live` · B R I S **✓ × WS ×**

- **ERP** [`GET · admin::warehouse_live`:36](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L36) → [`warehouse_live`:4](../../../src/http/handlers/admin/warehouse_live.rs#L4) · `require_capability`, `CatalogItemRead`
- **V2** [`FactoryMapStock`:32](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L32) → [`adminWarehouseLiveEvents`:502](../../../../accord_mobile_v2/lib/src/core/api/mobile_api.dart#L502) → [`adminWarehouseLiveUri`:496](../../../../accord_mobile_v2/lib/src/core/api/mobile_api.dart#L496)
- **Qoidalar** [BR-MACHINE-012](../rules/machine.md#br-machine-012) · [BR-STOCK-008](../rules/stock.md#br-stock-008)

## API-220

`GET /v1/mobile/admin/warehouses/summary` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::warehouse_summaries`:40](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L40) → [`warehouse_summaries`:132](../../../src/http/handlers/admin/system/warehouses.rs#L132) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `CatalogItemRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `InventoryMovementManage`
- **V2** [`_load`:40](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart#L40) → [`adminWarehouseSummaries`:203](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L203)
- **Qoidalar** [BR-STOCK-009](../rules/stock.md#br-stock-009)

## API-221

`GET /v1/mobile/admin/worker-groups` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::worker_groups`:72](../../../src/http/router/mobile/admin_route_parts/identity.rs#L72) → [`worker_groups`:284](../../../src/http/handlers/admin/workers_profiles.rs#L284) · `authorize_capability`, `AdminAccess`
- **V2** [`_load`:44](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen_models_part_03.dart#L44) → [`adminWorkerGroups`:210](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L210) · [`_loadGroups`:114](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen_models_part_03.dart#L114) → [`adminWorkerGroups`:210](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L210)
- **Qoidalar** [BR-MACHINE-006](../rules/machine.md#br-machine-006)

## API-222

`PUT /v1/mobile/admin/worker-groups` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::worker_groups`:72](../../../src/http/router/mobile/admin_route_parts/identity.rs#L72) → [`worker_groups`:284](../../../src/http/handlers/admin/workers_profiles.rs#L284) · `authorize_capability`, `AdminAccess`
- **V2** [`_saveGroup`:233](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen_models_part_03.dart#L233) → [`adminSaveWorkerGroup`:310](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L310) · [`_save`:67](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen_widgets_part_02.dart#L67) → [`adminSaveWorkerGroup`:310](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L310)
- **Qoidalar** [BR-MACHINE-006](../rules/machine.md#br-machine-006)

## API-223

`DELETE /v1/mobile/admin/workers` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::workers`:37](../../../src/http/router/mobile/admin_route_parts/identity.rs#L37) → [`workers`:75](../../../src/http/handlers/admin/workers.rs#L75) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_deactivateWorker`:519](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L519) → [`adminDeactivateWorker`:131](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L131)
- **Qoidalar** [BR-ACCESS-011](../rules/access.md#br-access-011)

## API-224

`GET /v1/mobile/admin/workers` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::workers`:37](../../../src/http/router/mobile/admin_route_parts/identity.rs#L37) → [`workers`:75](../../../src/http/handlers/admin/workers.rs#L75) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_add`:90](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_preparation_teams_tab.dart#L90) → [`adminWorkers`:64](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L64) · [`_load`:70](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L70) → [`adminWorkers`:64](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L64)
- **Qoidalar** [BR-ACCESS-010](../rules/access.md#br-access-010)

## API-225

`POST /v1/mobile/admin/workers` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::workers`:37](../../../src/http/router/mobile/admin_route_parts/identity.rs#L37) → [`workers`:75](../../../src/http/handlers/admin/workers.rs#L75) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_openWorkerCreateDialog`:434](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L434) → [`adminCreateWorker`:168](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L168)
- **Qoidalar** [BR-ACCESS-010](../rules/access.md#br-access-010)

## API-226

`PUT /v1/mobile/admin/workers` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::workers`:37](../../../src/http/router/mobile/admin_route_parts/identity.rs#L37) → [`workers`:75](../../../src/http/handlers/admin/workers.rs#L75) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_updateLevel`:274](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L274) → [`adminUpdateWorkerLevel`:353](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L353) · [`_openWorkerNameEditor`:345](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L345) → [`adminUpdateWorkerName`:386](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L386) · [`_savePhone`:194](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/worker_actions.dart#L194) → [`adminUpdateWorkerPhone`:419](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L419)
- **Qoidalar** [BR-ACCESS-010](../rules/access.md#br-access-010)

## API-227

`POST /v1/mobile/admin/workers/code/regenerate` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::worker_code_regenerate`:68](../../../src/http/router/mobile/admin_route_parts/identity.rs#L68) → [`worker_code_regenerate`:240](../../../src/http/handlers/admin/workers_profiles.rs#L240) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_regenerateCode`:248](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/worker_actions.dart#L248) → [`adminRegenerateWorkerCode`:179](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L179)
- **Qoidalar** [BR-ACCESS-010](../rules/access.md#br-access-010)

## API-228

`GET /v1/mobile/admin/workers/delete-check` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::worker_delete_check`:50](../../../src/http/router/mobile/admin_route_parts/identity.rs#L50) → [`worker_delete_check`:180](../../../src/http/handlers/admin/workers.rs#L180) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_deactivateWorker`:507](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L507) → [`adminWorkerDeletionCheck`:82](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L82) · [`_deactivateWorker`:519](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L519) → [`adminDeactivateWorker`:104](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L104) → [`adminWorkerDeletionCheck`:82](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L82)
- **Qoidalar** [BR-ACCESS-011](../rules/access.md#br-access-011)

## API-229

`GET /v1/mobile/admin/workers/detail` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::worker_detail`:63](../../../src/http/router/mobile/admin_route_parts/identity.rs#L63) → [`worker_detail`:79](../../../src/http/handlers/admin/workers_profiles.rs#L79) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_loadDetail`:32](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/worker_actions.dart#L32) → [`adminWorkerDetail`:457](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L457) · [`_openUser`:261](../../../../accord_mobile_v2/lib/src/features/directory/presentation/users/directory_actions.dart#L261) → [`adminWorkerDetail`:457](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L457)
- **Qoidalar** [BR-ACCESS-010](../rules/access.md#br-access-010)

## API-230

`GET /v1/mobile/admin/workers/profile-detail` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::worker_profile_detail`:64](../../../src/http/router/mobile/admin_route_parts/identity.rs#L64) → [`worker_profile_detail`:1](../../../src/http/handlers/admin/workers_profiles.rs#L1) · `authorize_capability`, `require_brigader_identity_target`, `AdminAccess`
- **V2** [`_load`:48](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_profile_detail_screen.dart#L48) → [`adminWorkerProfileDetail`:23](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L23) · [`_loadProfileDetail`:40](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/worker_actions.dart#L40) → [`adminWorkerProfileDetail`:23](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart#L23)
- **Qoidalar** [BR-ACCESS-010](../rules/access.md#br-access-010)

## API-231

`POST /v1/mobile/auth/live-ticket` · B R I S **✓ ✓ × ✓**

- **ERP** [`POST · live_auth::issue`:16](../../../src/http/router/mobile.rs#L16) → [`issue`:90](../../../src/http/router/mobile/live_auth.rs#L90)
- **V2** [`_openLive`:216](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L216) → [`connectPrivateLive`:64](../../../../accord_mobile_v2/lib/src/core/api/mobile_api_private_live.dart#L64) · [`_connectLiveStreamOnce`:297](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_server_monitor_screen__AdminServerMonitorScreenState_methods_02.dart#L297) → [`adminServerMonitorLiveEvents`:384](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_settings_monitor_declarations_part_02.dart#L384) → [`connectPrivateLive`:64](../../../../accord_mobile_v2/lib/src/core/api/mobile_api_private_live.dart#L64)
- **Qoidalar** [BR-SYNC-003](../rules/sync.md#br-sync-003)

## API-232

`POST /v1/mobile/auth/login` · B R I S **—**

- **ERP** [`ANY · auth::login`:164](../../../src/http/router/mobile/core.rs#L164) → [`login`:16](../../../src/http/handlers/auth.rs#L16) · `QolipManage`, `BoyoqchiAccess`, `PreparationAccess`, `RawMaterialSplitAccess`, `SalesAccess`, `BrigaderAccess`, `RezkaMasterAccess`, `MetalayzerAccess`, `WasteReceive`
- **V2** [`submitLogin`:104](../../../../accord_mobile_v2/lib/src/features/auth/presentation/login_screen__LoginScreenState_methods_01.dart#L104) → [`authenticateAccount`:17](../../../../accord_mobile_v2/lib/src/core/api/auth/mobile_api_auth_profile.dart#L17) → [`_loginAt`:99](../../../../accord_mobile_v2/lib/src/core/api/auth/mobile_api_auth_profile.dart#L99) · [`_sendAuthorized`:513](../../../../accord_mobile_v2/lib/src/core/api/mobile_api.dart#L513) → [`_reauthenticateFromStorage`:547](../../../../accord_mobile_v2/lib/src/core/api/mobile_api.dart#L547) → [`_performStoredAccountReauthentication`:573](../../../../accord_mobile_v2/lib/src/core/api/mobile_api.dart#L573) → [`_loginAt`:99](../../../../accord_mobile_v2/lib/src/core/api/auth/mobile_api_auth_profile.dart#L99)
- **Qoidalar** [BR-ACCESS-013](../rules/access.md#br-access-013)

## API-233

`POST /v1/mobile/auth/logout` · B R I S **✓ ✓ ✓ ✓**

- **ERP** [`ANY · auth::logout`:166](../../../src/http/router/mobile/core.rs#L166) → [`logout`:183](../../../src/http/handlers/auth.rs#L183)
- **V2** [`createRuntimeAccountSwitchController`:13](../../../../accord_mobile_v2/lib/src/core/session/accounts/account_switch_runtime.dart#L13) → [`logoutSavedSession`:257](../../../../accord_mobile_v2/lib/src/core/api/auth/mobile_api_auth_profile.dart#L257) · [`_switchServerEndpoint`:84](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_server_monitor_screen__AdminServerMonitorScreenState_methods_01.dart#L84) → [`confirmServerEndpointWithoutLogin`:263](../../../../accord_mobile_v2/lib/src/core/api/server/mobile_api_server.dart#L263) → [`logout`:221](../../../../accord_mobile_v2/lib/src/core/api/auth/mobile_api_auth_profile.dart#L221) → [`logoutSavedSession`:257](../../../../accord_mobile_v2/lib/src/core/api/auth/mobile_api_auth_profile.dart#L257)
- **Qoidalar** [BR-ACCESS-016](../rules/access.md#br-access-016)

## API-234

`POST /v1/mobile/calculate` · B R I S **✓ × × ✓**

- **ERP** [`ANY · calculate::calculate_route`:189](../../../src/http/router/mobile/core.rs#L189) → [`calculate_route`:16](../../../src/http/handlers/calculate.rs#L16) · `authenticated_principal`, `ProductionMapManage`, `ProductionOrderCreate`, `ProductionOrderEdit`
- **V2** [`loadProductionOrderBaseLength`:39](../../../../accord_mobile_v2/lib/src/features/production/data/production_order_metrics.dart#L39) → [`calculate`:40](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L40) · [`_calculate`:340](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/calculation_actions.dart#L340) → [`calculate`:40](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L40)
- **Qoidalar** [BR-CALC-002](../rules/calc.md#br-calc-002) · [BR-CALC-004](../rules/calc.md#br-calc-004)

## API-235

`GET /v1/mobile/calculate/orders` · B R I S **✓ × × ✓**

- **ERP** [`ANY · calculate::calculate_orders_route`:191](../../../src/http/router/mobile/core.rs#L191) → [`calculate_orders_route`:70](../../../src/http/handlers/calculate.rs#L70) · `authorize_calculate_admin`
- **V2** [`listTemplates`:21](../../../../accord_mobile_v2/lib/src/features/production/state/calculate_order_store.dart#L21) → [`calculateOrderTemplates`:206](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L206) · [`_openProductPicker`:118](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/calculation_actions.dart#L118) → [`calculateOrderTemplates`:256](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L256)
- **Qoidalar** [BR-PLAN-001](../rules/plan.md#br-plan-001)

## API-236

`POST /v1/mobile/calculate/orders` · B R I S **✓ × × ✓**

- **ERP** [`ANY · calculate::calculate_orders_route`:191](../../../src/http/router/mobile/core.rs#L191) → [`calculate_orders_route`:70](../../../src/http/handlers/calculate.rs#L70) · `authorize_calculate_admin`
- **V2** [`upsertTemplate`:28](../../../../accord_mobile_v2/lib/src/features/production/state/calculate_order_store.dart#L28) → [`upsertCalculateOrderTemplate`:309](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L309)
- **Qoidalar** [BR-PLAN-002](../rules/plan.md#br-plan-002) · [BR-PLAN-005](../rules/plan.md#br-plan-005) · [BR-PLAN-008](../rules/plan.md#br-plan-008)

## API-237

`POST /v1/mobile/calculate/orders/delete` · B R I S **✓ × × ×**

- **ERP** [`ANY · calculate::calculate_order_delete_route`:195](../../../src/http/router/mobile/core.rs#L195) → [`calculate_order_delete_route`:156](../../../src/http/handlers/calculate.rs#L156) · `authorize_calculate_admin`
- **V2** [`deleteTemplate`:33](../../../../accord_mobile_v2/lib/src/features/production/state/calculate_order_store.dart#L33) → [`deleteCalculateOrderTemplate`:344](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L344)
- **Qoidalar** [BR-PLAN-003](../rules/plan.md#br-plan-003)

## API-238

`POST /v1/mobile/calculate/orders/image` · B R I S **✓ × × ✓**

- **ERP** [`ANY · calculate::calculate_order_image_upload_route`:199](../../../src/http/router/mobile/core.rs#L199) → [`calculate_order_image_upload_route`:180](../../../src/http/handlers/calculate.rs#L180) · `authorize_calculate_admin`
- **V2** [`_pickImage`:423](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/calculation_actions.dart#L423) → [`uploadCalculateOrderImage`:372](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L372)
- **Qoidalar** [BR-PLAN-004](../rules/plan.md#br-plan-004)

## API-239

`GET /v1/mobile/calculate/orders/image/view` · B R I S **✓ × × ✓**

- **ERP** [`ANY · calculate::calculate_order_image_view_route`:203](../../../src/http/router/mobile/core.rs#L203) → [`calculate_order_image_view_route`:254](../../../src/http/handlers/calculate.rs#L254) · `authorize_calculate_admin`
- **V2** [`_forUrl`:163](../../../../accord_mobile_v2/lib/src/features/shared/presentation/widgets/order_image_thumb.dart#L163) → [`orderImageRequestUri`:34](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L34) · [`update`:189](../../../../accord_mobile_v2/lib/src/features/shared/presentation/widgets/order_image_thumb.dart#L189) → [`orderImageRequestUri`:34](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L34) · [`build`:65](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_combo.dart#L65)
- **Qoidalar** [BR-PLAN-004](../rules/plan.md#br-plan-004)

## API-240

`POST /v1/mobile/calculate/print-side` · B R I S **✓ × × ✓**

- **ERP** [`POST · calculate::print_side_preference`:190](../../../src/http/router/mobile/core.rs#L190) → [`print_side_preference`:59](../../../src/http/handlers/calculate.rs#L59) · `authorize_calculate_admin`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-PLAN-009](../rules/plan.md#br-plan-009)
