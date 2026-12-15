# HTTP · API-313 – API-336

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-313

`GET /v1/mobile/preparation/production/rolls` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::production_rolls`:81](../../../src/http/router/mobile/core.rs#L81) → [`production_rolls`:70](../../../src/http/handlers/preparation/production_journal.rs#L70) · `authorize`
- **V2** [`request`:425](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L425) → [`preparationProductionRolls`:90](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L90) (yig‘ma) · [`_toggleWarehouseRoll`:68](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_warehouse_rolls.dart#L68) → [`preparationProductionRolls`:90](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L90) (yig‘ma)
- **Qoidalar** [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-006](../rules/history.md#br-history-006)

## API-314

`POST /v1/mobile/preparation/production/sync` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::sync_production_journal`:84](../../../src/http/router/mobile/core.rs#L84) → [`sync_production_journal`:174](../../../src/http/handlers/preparation/production_journal_sync.rs#L174) · `authorize`
- **V2** [`_syncJournal`:211](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_sync.dart#L211) → [`syncPreparationJournal`:130](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L130)
- **Qoidalar** [BR-SYNC-009](../rules/sync.md#br-sync-009)

## API-315

`POST /v1/mobile/preparation/receipt-reversals` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::receipt_reversal`:134](../../../src/http/router/mobile/core.rs#L134) → [`receipt_reversal`:397](../../../src/http/handlers/preparation.rs#L397) · `authorize`
- **V2** [`_showReceiptActions`:81](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/widgets/preparation_history_operation_card.dart#L81) → [`preparationReverseReceipt`:258](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L258)
- **Qoidalar** [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-PREP-015](../rules/prep.md#br-prep-015)

## API-316

`POST /v1/mobile/preparation/receipts` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::receipt`:129](../../../src/http/router/mobile/core.rs#L129) → [`receipt`:366](../../../src/http/handlers/preparation.rs#L366) · `authorize`
- **V2** [`_createMaterial`:102](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_materials_screen.dart#L102) → [`preparationSubmit`:226](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L226) (yig‘ma) · [`_submit`:183](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_consumption.dart#L183) → [`preparationSubmit`:226](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L226) (yig‘ma)
- **Qoidalar** [BR-PREP-011](../rules/prep.md#br-prep-011) · [BR-PREP-015](../rules/prep.md#br-prep-015)

## API-317

`GET /v1/mobile/preparation/rezka-layout` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::legacy_rezka_layout`:50](../../../src/http/router/mobile/core.rs#L50) → [`legacy_rezka_layout`:99](../../../src/http/handlers/preparation/apparatus_settings.rs#L99) · `authorize`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-CUT-010](../rules/cut.md#br-cut-010)

## API-318

`PUT /v1/mobile/preparation/rezka-layout` · B R I S **× × × ×**

- **ERP** [`PUT · crate::http::handlers::preparation::confirm_legacy_rezka_layout`:50](../../../src/http/router/mobile/core.rs#L50) → [`confirm_legacy_rezka_layout`:116](../../../src/http/handlers/preparation/apparatus_settings.rs#L116) · `authorize`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-CUT-010](../rules/cut.md#br-cut-010)

## API-319

`GET /v1/mobile/preparation/rezka-machines` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::rezka_machines`:49](../../../src/http/router/mobile/core.rs#L49) → [`rezka_machines`:83](../../../src/http/handlers/preparation/apparatus_settings.rs#L83) · `authorize`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-CUT-010](../rules/cut.md#br-cut-010)

## API-320

`GET /v1/mobile/preparation/snapshot` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::snapshot`:42](../../../src/http/router/mobile/core.rs#L42) → [`snapshot`:259](../../../src/http/handlers/preparation.rs#L259) · `authorize`
- **V2** [`fetchGScaleDefaultWarehouses`:201](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_catalog.dart#L201) → [`preparationSnapshot`:34](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L34) · [`_refreshTayyorlovMaterialWarehouses`:17](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_03.dart#L17) → [`preparationSnapshot`:34](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L34)
- **Qoidalar** [BR-PREP-016](../rules/prep.md#br-prep-016)

## API-321

`POST /v1/mobile/preparation/transfers/{transfer_id}/accept` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::accept_received_transfer`:130](../../../src/http/router/mobile/core.rs#L130) → [`accept_received_transfer`:380](../../../src/http/handlers/preparation.rs#L380) · `authorize`
- **V2** [`_transferAction`:579](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L579) → [`preparationAcceptTransfer`:239](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L239) (yig‘ma)
- **Qoidalar** [BR-PREP-012](../rules/prep.md#br-prep-012)

## API-322

`DELETE /v1/mobile/preparation/warehouses` · B R I S **× × × ×**

- **ERP** [`DELETE · crate::http::handlers::preparation::delete_warehouse`:126](../../../src/http/router/mobile/core.rs#L126) → [`delete_warehouse`:340](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L340) · `authorize`
- **V2** [`_createWarehouse`:268](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen_forms.dart#L268) → [`preparationCreateWarehouse`:893](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L893) → [`_preparationWarehouseMutation`:28](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L28) · [`_warehouseActions`:63](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_warehouse_management.dart#L63) → [`preparationRenameWarehouse`:8](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L8) → [`_preparationWarehouseMutation`:28](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L28)
- **Qoidalar** [BR-PREP-010](../rules/prep.md#br-prep-010)

## API-323

`PATCH /v1/mobile/preparation/warehouses` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::rename_warehouse`:126](../../../src/http/router/mobile/core.rs#L126) → [`rename_warehouse`:321](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L321) · `authorize`
- **V2** [`_createWarehouse`:268](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen_forms.dart#L268) → [`preparationCreateWarehouse`:893](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L893) → [`_preparationWarehouseMutation`:28](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L28) · [`_warehouseActions`:63](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_warehouse_management.dart#L63) → [`preparationRenameWarehouse`:8](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L8) → [`_preparationWarehouseMutation`:28](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L28)
- **Qoidalar** [BR-PREP-010](../rules/prep.md#br-prep-010)

## API-324

`POST /v1/mobile/preparation/warehouses` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::create_warehouse`:126](../../../src/http/router/mobile/core.rs#L126) → [`create_warehouse`:304](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L304) · `authorize`
- **V2** [`_createWarehouse`:268](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen_forms.dart#L268) → [`preparationCreateWarehouse`:893](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L893) → [`_preparationWarehouseMutation`:28](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L28) · [`_warehouseActions`:63](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_warehouse_management.dart#L63) → [`preparationRenameWarehouse`:8](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L8) → [`_preparationWarehouseMutation`:28](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L28)
- **Qoidalar** [BR-PREP-010](../rules/prep.md#br-prep-010)

## API-325

`GET /v1/mobile/preparation/worker-apparatus` · B R I S **× × ✓ ×**

- **ERP** [`GET · crate::http::handlers::preparation::worker_apparatus`:73](../../../src/http/router/mobile/core.rs#L73) → [`worker_apparatus`:305](../../../src/http/handlers/preparation/cutting_work.rs#L305)
- **V2** [`_PreparationWorkerWorkspaceState`:21](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_worker_workspace.dart#L21) → [`preparationWorkerApparatus`:133](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L133) (yig‘ma) · [`build`:55](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_worker_workspace.dart#L55) → [`preparationWorkerApparatus`:133](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L133) (yig‘ma)
- **Qoidalar** [BR-ACCESS-005](../rules/access.md#br-access-005) · [BR-PREP-006](../rules/prep.md#br-prep-006)

## API-326

`GET /v1/mobile/preparation/workers` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::workers`:55](../../../src/http/router/mobile/core.rs#L55) → [`workers`:127](../../../src/http/handlers/preparation/apparatus_settings.rs#L127) · `authorize`
- **V2** [`build`:110](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen.dart#L110) → [`preparationWorkers`:94](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L94) (yig‘ma) · [`build`:121](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen.dart#L121) → [`preparationWorkers`:94](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L94) (yig‘ma)
- **Qoidalar** [BR-PREP-004](../rules/prep.md#br-prep-004)

## API-327

`POST /v1/mobile/preparation/workers` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::create_worker`:55](../../../src/http/router/mobile/core.rs#L55) → [`create_worker`:184](../../../src/http/handlers/preparation/apparatus_settings.rs#L184) · `authorize`
- **V2** [`_openWorkerCreateDialog`:427](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L427) → [`preparationCreateWorker`:163](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L163) (yig‘ma)
- **Qoidalar** [BR-PREP-004](../rules/prep.md#br-prep-004)

## API-328

`PATCH /v1/mobile/preparation/workers/{worker_id}` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::update_worker`:60](../../../src/http/router/mobile/core.rs#L60) → [`update_worker`:209](../../../src/http/handlers/preparation/apparatus_settings.rs#L209) · `authorize`
- **V2** [`_updateLevel`:272](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L272) → [`preparationUpdateWorker`:175](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L175) (yig‘ma) · [`_openWorkerNameEditor`:342](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L342) → [`preparationUpdateWorker`:175](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L175) (yig‘ma)
- **Qoidalar** [BR-PREP-004](../rules/prep.md#br-prep-004)

## API-329

`PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::set_worker_apparatus`:69](../../../src/http/router/mobile/core.rs#L69) → [`set_worker_apparatus`:164](../../../src/http/handlers/preparation/apparatus_settings.rs#L164) · `authorize`
- **V2** [`_pickPreparationWorkerApparatus`:118](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L118) → [`preparationAssignWorkerApparatus`:122](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L122) (yig‘ma)
- **Qoidalar** [BR-PREP-006](../rules/prep.md#br-prep-006)

## API-330

`GET /v1/mobile/preparation/workers/{worker_id}/login` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::worker_login_profile`:64](../../../src/http/router/mobile/core.rs#L64) → [`worker_login_profile`:26](../../../src/http/handlers/preparation/worker_login.rs#L26) · `authorize`
- **V2** [`_loadPreparationLogin`:7](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/preparation_worker_access.dart#L7) → [`preparationWorkerLogin`:143](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L143) (yig‘ma)
- **Qoidalar** [BR-PREP-005](../rules/prep.md#br-prep-005)

## API-331

`PATCH /v1/mobile/preparation/workers/{worker_id}/login` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::change_worker_login`:64](../../../src/http/router/mobile/core.rs#L64) → [`change_worker_login`:56](../../../src/http/handlers/preparation/worker_login.rs#L56) · `authorize`
- **V2** [`_loadPreparationLogin`:7](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/preparation_worker_access.dart#L7) → [`preparationWorkerLogin`:143](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L143) (yig‘ma)
- **Qoidalar** [BR-PREP-005](../rules/prep.md#br-prep-005)

## API-332

`GET /v1/mobile/production-tasks/live` · B R I S **× × WS ×**

- **ERP** [`GET · crate::http::handlers::admin::production_tasks_live`:18](../../../src/http/router/mobile/core.rs#L18) → [`production_tasks_live`:1](../../../src/http/handlers/admin/production_maps/supply_tasks_parts/production_tasks_live.rs#L1)
- **V2** [`_connect`:181](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/supply_tasks.dart#L181) → [`supplyTaskLive`:500](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_supply_tasks.dart#L500)
- **Qoidalar** [BR-SYNC-003](../rules/sync.md#br-sync-003) · [BR-SYNC-007](../rules/sync.md#br-sync-007)

## API-333

`GET /v1/mobile/production-tasks/window` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::admin::production_tasks_window`:17](../../../src/http/router/mobile/core.rs#L17) → [`production_tasks_window`:235](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L235)
- **V2** [`supplyTasksRoleKind`:34](../../../../accord_mobile_v2/lib/src/core/production/supply_tasks_warm_store.dart#L34) → [`supplyTaskWindow`:461](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_supply_tasks.dart#L461)
- **Qoidalar** [BR-SYNC-007](../rules/sync.md#br-sync-007) · [BR-SYNC-013](../rules/sync.md#br-sync-013)

## API-334

`GET /v1/mobile/profile` · B R I S **✓ ✓ ✓ ✓**

- **ERP** [`ANY · profile::profile`:207](../../../src/http/router/mobile/core.rs#L207) → [`profile`:29](../../../src/http/handlers/profile.rs#L29)
- **V2** [`_bootstrap`:71](../../../../accord_mobile_v2/lib/src/features/auth/presentation/app_entry_screen.dart#L71) → [`profile`:266](../../../../accord_mobile_v2/lib/src/core/api/auth/mobile_api_auth_profile.dart#L266) · [`_refreshProfileScope`:170](../../../../accord_mobile_v2/lib/src/features/gscale/presentation/gscale_mode_screen.dart#L170) → [`profile`:266](../../../../accord_mobile_v2/lib/src/core/api/auth/mobile_api_auth_profile.dart#L266)
- **Qoidalar** [BR-ACCESS-014](../rules/access.md#br-access-014)

## API-335

`GET /v1/mobile/qolip/archive` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::archive`:327](../../../src/http/router/mobile/core.rs#L327) → [`archive`:91](../../../src/http/handlers/qolip/paddons.rs#L91)
- **V2** [`_load`:378](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_screen.dart#L378) → [`qolipArchive`:291](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L291) (yig‘ma) · [`build`:113](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/widgets/qolip_navigation_drawer.dart#L113) → [`qolipArchive`:291](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L291) (yig‘ma)
- **Qoidalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## API-336

`POST /v1/mobile/qolip/archive/action` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::archive_action`:329](../../../src/http/router/mobile/core.rs#L329) → [`archive_action`:136](../../../src/http/handlers/qolip/paddons.rs#L136)
- **V2** [`_restore`:585](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_detail.dart#L585) → [`qolipArchiveAction`:412](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L412) (yig‘ma) · [`_archiveMolds`:517](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_screen.dart#L517) → [`qolipArchiveAction`:412](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L412) (yig‘ma)
- **Qoidalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)
