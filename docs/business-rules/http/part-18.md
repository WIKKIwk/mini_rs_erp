# HTTP · API-409 – API-432

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-409

`PUT /v1/mobile/rezka-master/order-settings` · B R I S **× ✓ × ×**

- **ERP** [`PUT · rezka_master::order_settings`:21](../../../src/http/router/mobile/rezka_master.rs#L21) → [`order_settings`:90](../../../src/http/handlers/admin/rezka_master.rs#L90) · `authorize_master`, `require_order_scope`
- **V2** [`_saveRezkaOrderOptions`:35](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/order_helpers.dart#L35) → [`rezkaMasterSaveOrderSettings`:59](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L59) (yig‘ma)
- **Qoidalar** [BR-MACHINE-003](../rules/machine.md#br-machine-003)

## API-410

`GET /v1/mobile/rezka-master/orders` · B R I S **× ✓ × ×**

- **ERP** [`GET · order_page::rezka_master_orders`:13](../../../src/http/router/mobile/rezka_master.rs#L13) → [`rezka_master_orders`:128](../../../src/http/handlers/admin/production_maps/order_page.rs#L128) · `authorize_master`
- **V2** [`build`:681](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L681) → [`rezkaMasterOrderPage`:699](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_page.dart#L699)
- **Qoidalar** [BR-ACCESS-004](../rules/access.md#br-access-004) · [BR-SYNC-010](../rules/sync.md#br-sync-010)

## API-411

`PUT /v1/mobile/rezka-master/print-side` · B R I S **× ✓ × ×**

- **ERP** [`PUT · rezka_master::print_side`:25](../../../src/http/router/mobile/rezka_master.rs#L25) → [`print_side`:131](../../../src/http/handlers/admin/rezka_master.rs#L131) · `authorize_master`
- **V2** [`_confirmChange`:1296](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/module_pages.dart#L1296) → [`rezkaMasterSavePrintSide`:9](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L9) (yig‘ma)
- **Qoidalar** [BR-MACHINE-004](../rules/machine.md#br-machine-004)

## API-412

`GET /v1/mobile/rezka-master/workers` · B R I S **× ✓ × ×**

- **ERP** [`GET · rezka_master::workers`:17](../../../src/http/router/mobile/rezka_master.rs#L17) → [`workers`:176](../../../src/http/handlers/admin/rezka_master.rs#L176) · `authorize_master`
- **V2** [`_load`:57](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L57) → [`rezkaMasterWorkers`:21](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L21)
- **Qoidalar** [BR-MACHINE-001](../rules/machine.md#br-machine-001) · [BR-MACHINE-002](../rules/machine.md#br-machine-002)

## API-413

`PUT /v1/mobile/rezka-master/workers` · B R I S **× ✓ × ×**

- **ERP** [`PUT · rezka_master::assign_worker`:17](../../../src/http/router/mobile/rezka_master.rs#L17) → [`assign_worker`:225](../../../src/http/handlers/admin/rezka_master.rs#L225) · `authorize_master`
- **V2** [`_saveWorkerApparatus`:189](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L189) → [`rezkaMasterAssignWorker`:46](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L46) (yig‘ma)
- **Qoidalar** [BR-MACHINE-002](../rules/machine.md#br-machine-002)

## API-414

`GET /v1/mobile/rezka/source` · B R I S **× × × ×**

- **ERP** [`ANY · rezka::source`:363](../../../src/http/router/mobile/core.rs#L363) → [`source`:16](../../../src/http/handlers/rezka.rs#L16) · `authenticated_principal`
- **V2** [`_loadSource`:88](../../../../accord_mobile_v2/lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart#L88) → [`rezkaSource`:8](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L8)
- **Qoidalar** [BR-SPLIT-007](../rules/split.md#br-split-007)

## API-415

`POST /v1/mobile/rezka/split` · B R I S **× × × ×**

- **ERP** [`ANY · rezka::split`:364](../../../src/http/router/mobile/core.rs#L364) → [`split`:34](../../../src/http/handlers/rezka.rs#L34) · `authenticated_principal`
- **V2** [`_visibleManagementDrawerDestinations`:200](../../../../accord_mobile_v2/lib/src/features/management/presentation/widgets/management_navigation_drawer.dart#L200) → [`rezkaSplit`:31](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L31) · [`_submit`:397](../../../../accord_mobile_v2/lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart#L397) → [`rezkaSplit`:31](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L31)
- **Qoidalar** [BR-SPLIT-007](../rules/split.md#br-split-007)

## API-416

`POST /v1/mobile/rezka/split/client-print/confirm` · B R I S **× × × ×**

- **ERP** [`ANY · rezka::split_client_confirm`:369](../../../src/http/router/mobile/core.rs#L369) → [`split_client_confirm`:81](../../../src/http/handlers/rezka.rs#L81) · `authenticated_principal`
- **V2** [`_submit`:393](../../../../accord_mobile_v2/lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart#L393) → [`rezkaSplitClientPrintConfirm`:47](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L47)
- **Qoidalar** [BR-SPLIT-007](../rules/split.md#br-split-007)

## API-417

`POST /v1/mobile/rezka/split/client-print/prepare` · B R I S **× × × ×**

- **ERP** [`ANY · rezka::split_client_prepare`:365](../../../src/http/router/mobile/core.rs#L365) → [`split_client_prepare`:58](../../../src/http/handlers/rezka.rs#L58) · `authenticated_principal`
- **V2** [`_submit`:372](../../../../accord_mobile_v2/lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart#L372) → [`rezkaSplitClientPrintPrepare`:38](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L38)
- **Qoidalar** [BR-SPLIT-007](../rules/split.md#br-split-007)

## API-418

`POST /v1/mobile/rps/batch/client-print/confirm` · B R I S **✓ × × ×**

- **ERP** [`ANY · rps_batch::client_print_confirm`:280](../../../src/http/router/mobile/core.rs#L280) → [`client_print_confirm`:233](../../../src/http/handlers/rps_batch.rs#L233) · `authenticated_principal`
- **V2** [`_printActiveRsBatch`:69](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart#L69) → [`gscaleRpsBatchClientPrintConfirm`:209](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L209)
- **Qoidalar** [BR-BATCH-005](../rules/batch.md#br-batch-005)

## API-419

`POST /v1/mobile/rps/batch/client-print/prepare` · B R I S **✓ × × ×**

- **ERP** [`ANY · rps_batch::client_print_prepare`:276](../../../src/http/router/mobile/core.rs#L276) → [`client_print_prepare`:199](../../../src/http/handlers/rps_batch.rs#L199) · `authenticated_principal`
- **V2** [`_printActiveRsBatch`:54](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart#L54) → [`gscaleRpsBatchClientPrintPrepare`:198](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L198)
- **Qoidalar** [BR-BATCH-005](../rules/batch.md#br-batch-005)

## API-420

`GET /v1/mobile/rps/batch/history` · B R I S **✓ × × ×**

- **ERP** [`ANY · rps_batch::history`:273](../../../src/http/router/mobile/core.rs#L273) → [`history`:93](../../../src/http/handlers/rps_batch.rs#L93) · `authenticated_principal`
- **V2** [`_refreshArchive`:400](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart#L400) → [`gscaleRpsBatchHistory`:148](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L148)
- **Qoidalar** [BR-BATCH-006](../rules/batch.md#br-batch-006)

## API-421

`POST /v1/mobile/rps/batch/print` · B R I S **✓ × × ×**

- **ERP** [`ANY · rps_batch::print`:275](../../../src/http/router/mobile/core.rs#L275) → [`print`:136](../../../src/http/handlers/rps_batch.rs#L136) · `authenticated_principal`
- **V2** [`_printActiveRsBatch`:88](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart#L88) → [`gscaleRpsBatchPrint`:190](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L190) (yig‘ma)
- **Qoidalar** [BR-BATCH-004](../rules/batch.md#br-batch-004)

## API-422

`POST /v1/mobile/rps/batch/start` · B R I S **✓ × × ×**

- **ERP** [`ANY · rps_batch::start`:270](../../../src/http/router/mobile/core.rs#L270) → [`start`:20](../../../src/http/handlers/rps_batch.rs#L20) · `authenticated_principal`, `require_material_warehouse_access`
- **V2** [`_startRsBatchFromSelection`:600](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_03.dart#L600) → [`gscaleRpsBatchStart`:79](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L79) (yig‘ma)
- **Qoidalar** [BR-FORMULA-008](../rules/formula.md#br-formula-008) · [BR-BATCH-002](../rules/batch.md#br-batch-002)

## API-423

`GET /v1/mobile/rps/batch/state` · B R I S **✓ × × ×**

- **ERP** [`ANY · rps_batch::state`:271](../../../src/http/router/mobile/core.rs#L271) → [`state`:47](../../../src/http/handlers/rps_batch.rs#L47) · `authenticated_principal`
- **V2** [`_refreshRsBatchState`:556](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_01.dart#L556) → [`gscaleRpsBatchState`:122](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L122)
- **Qoidalar** [BR-BATCH-002](../rules/batch.md#br-batch-002) · [BR-BATCH-006](../rules/batch.md#br-batch-006)

## API-424

`POST /v1/mobile/rps/batch/stop` · B R I S **✓ × × ×**

- **ERP** [`ANY · rps_batch::stop`:274](../../../src/http/router/mobile/core.rs#L274) → [`stop`:113](../../../src/http/handlers/rps_batch.rs#L113) · `authenticated_principal`
- **V2** [`_stopRsBatch`:25](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_02.dart#L25) → [`gscaleRpsBatchStop`:183](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L183) (yig‘ma) · [`_stopRsBatchAfterLateErpError`:227](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_02.dart#L227) → [`gscaleRpsBatchStop`:183](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L183) (yig‘ma)
- **Qoidalar** [BR-BATCH-006](../rules/batch.md#br-batch-006)

## API-425

`POST /v1/mobile/rps/batch/update` · B R I S **✓ × × ×**

- **ERP** [`ANY · rps_batch::update`:272](../../../src/http/router/mobile/core.rs#L272) → [`update`:66](../../../src/http/handlers/rps_batch.rs#L66) · `authenticated_principal`, `require_material_warehouse_access`
- **V2** [`_saveBatchContextEdit`:187](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_02.dart#L187) → [`gscaleRpsBatchUpdate`:86](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L86) (yig‘ma)
- **Qoidalar** [BR-FORMULA-008](../rules/formula.md#br-formula-008) · [BR-BATCH-003](../rules/batch.md#br-batch-003)

## API-426

`GET /v1/mobile/stock-entry/lookup` · B R I S **✓ × × ×**

- **ERP** [`ANY · stock_entry::lookup`:373](../../../src/http/router/mobile/core.rs#L373) → [`lookup`:11](../../../src/http/handlers/stock_entry.rs#L11)
- **V2** [`stockEntryLookup`:40](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_stock_entry_lookup_screen_models_part_01.dart#L40) → [`werkaStockEntryLookup`:46](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_MobileApiWerka_methods_01.dart#L46) · [`_handleCode`:153](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_stock_entry_qr_scan_screen_widgets_part_01.dart#L153) → [`werkaStockEntryLookup`:46](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_MobileApiWerka_methods_01.dart#L46)
- **Qoidalar** [BR-STOCK-017](../rules/stock.md#br-stock-017)

## API-427

`GET /v1/mobile/waste/bins` · B R I S **× × × ×**

- **ERP** [`GET · list`:28](../../../src/http/handlers/waste.rs#L28) → [`list`:309](../../../src/http/handlers/waste.rs#L309)
- **V2** [`_EmptyWasteBinPickerState`:453](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L453) → [`wasteBins`:271](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L271) (yig‘ma) · [`_refresh`:67](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L67) → [`wasteBins`:271](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L271) (yig‘ma)
- **Qoidalar** [BR-WASTE-002](../rules/waste.md#br-waste-002)

## API-428

`GET /v1/mobile/waste/bins/active` · B R I S **× × × ×**

- **ERP** [`GET · active`:29](../../../src/http/handlers/waste.rs#L29) → [`active`:334](../../../src/http/handlers/waste.rs#L334)
- **V2** [`_refresh`:150](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L150) → [`activeWasteBin`:281](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L281) (yig‘ma)
- **Qoidalar** [BR-WASTE-002](../rules/waste.md#br-waste-002)

## API-429

`POST /v1/mobile/waste/bins/assign` · B R I S **× × × ×**

- **ERP** [`POST · assign`:35](../../../src/http/handlers/waste.rs#L35) → [`assign`:501](../../../src/http/handlers/waste.rs#L501)
- **V2** [`_assign`:174](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L174) → [`assignWasteBin`:327](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L327) (yig‘ma)
- **Qoidalar** [BR-WASTE-004](../rules/waste.md#br-waste-004)

## API-430

`POST /v1/mobile/waste/bins/configure` · B R I S **× × × ×**

- **ERP** [`POST · configure`:34](../../../src/http/handlers/waste.rs#L34) → [`configure`:470](../../../src/http/handlers/waste.rs#L470)
- **V2** [`_editBin`:134](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L134) → [`configureWasteBin`:319](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L319) (yig‘ma)
- **Qoidalar** [BR-WASTE-003](../rules/waste.md#br-waste-003)

## API-431

`POST /v1/mobile/waste/bins/destination` · B R I S **× × × ×**

- **ERP** [`POST · record_destination`:40](../../../src/http/handlers/waste.rs#L40) → [`record_destination`:632](../../../src/http/handlers/waste.rs#L632)
- **V2** [`_assignDestination`:379](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L379) → [`assignWasteReceiptDestination`:376](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L376) (yig‘ma)
- **Qoidalar** [BR-WASTE-009](../rules/waste.md#br-waste-009)

## API-432

`GET /v1/mobile/waste/bins/detail` · B R I S **× × × ×**

- **ERP** [`GET · detail`:30](../../../src/http/handlers/waste.rs#L30) → [`detail`:359](../../../src/http/handlers/waste.rs#L359)
- **V2** [`_run`:73](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L73) → [`wasteBinDetail`:286](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L286) (yig‘ma) · [`_scanMatching`:102](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L102) → [`wasteBinDetail`:286](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L286) (yig‘ma)
- **Qoidalar** [BR-WASTE-002](../rules/waste.md#br-waste-002)
