# HTTP · API-433 – API-447

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-433

`GET /v1/mobile/waste/bins/history` · B R I S **× × × ×**

- **ERP** [`GET · history`:31](../../../src/http/handlers/waste.rs#L31) → [`history`:387](../../../src/http/handlers/waste.rs#L387)
- **V2** [`_showHistory`:411](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L411) → [`wasteBinHistory`:292](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L292) (yig‘ma)
- **Qoidalar** [BR-WASTE-002](../rules/waste.md#br-waste-002)

## API-434

`GET /v1/mobile/waste/bins/options` · B R I S **× × × ×**

- **ERP** [`GET · options`:32](../../../src/http/handlers/waste.rs#L32) → [`options`:405](../../../src/http/handlers/waste.rs#L405)
- **V2** [`_editBin`:119](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L119) → [`wasteBinOptions`:251](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L251) (yig‘ma)
- **Qoidalar** [BR-WASTE-003](../rules/waste.md#br-waste-003)

## API-435

`POST /v1/mobile/waste/bins/receive` · B R I S **× × × ×**

- **ERP** [`POST · receive`:39](../../../src/http/handlers/waste.rs#L39) → [`receive`:601](../../../src/http/handlers/waste.rs#L601)
- **V2** [`_receive`:337](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L337) → [`receiveWasteBin`:362](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L362) (yig‘ma)
- **Qoidalar** [BR-WASTE-008](../rules/waste.md#br-waste-008)

## API-436

`POST /v1/mobile/waste/bins/reconcile` · B R I S **× × × ×**

- **ERP** [`POST · reconcile`:37](../../../src/http/handlers/waste.rs#L37) → [`reconcile`:560](../../../src/http/handlers/waste.rs#L560)
- **V2** [`_reconcile`:271](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L271) → [`reconcileWasteEntries`:349](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L349) (yig‘ma)
- **Qoidalar** [BR-WASTE-006](../rules/waste.md#br-waste-006)

## API-437

`POST /v1/mobile/waste/bins/register` · B R I S **× × × ×**

- **ERP** [`POST · register`:33](../../../src/http/handlers/waste.rs#L33) → [`register`:434](../../../src/http/handlers/waste.rs#L434)
- **V2** [`_registerBin`:156](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L156) → [`registerWasteBin`:306](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L306) (yig‘ma)
- **Qoidalar** [BR-WASTE-003](../rules/waste.md#br-waste-003)

## API-438

`POST /v1/mobile/waste/bins/reset` · B R I S **× × × ×**

- **ERP** [`POST · reset`:44](../../../src/http/handlers/waste.rs#L44) → [`reset`:653](../../../src/http/handlers/waste.rs#L653)
- **V2** [`_reset`:402](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L402) → [`resetWasteBin`:382](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L382) (yig‘ma)
- **Qoidalar** [BR-WASTE-009](../rules/waste.md#br-waste-009)

## API-439

`POST /v1/mobile/waste/bins/submit` · B R I S **× × × ×**

- **ERP** [`POST · submit`:36](../../../src/http/handlers/waste.rs#L36) → [`submit`:524](../../../src/http/handlers/waste.rs#L524)
- **V2** [`_submit`:206](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L206) → [`submitWasteBin`:337](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L337) (yig‘ma)
- **Qoidalar** [BR-WASTE-007](../rules/waste.md#br-waste-007)

## API-440

`GET /v1/mobile/waste/daily` · B R I S **× × × ×**

- **ERP** [`GET · daily`:27](../../../src/http/handlers/waste.rs#L27) → [`daily`:252](../../../src/http/handlers/waste.rs#L252) · `ApparatusQueueRead`
- **V2** [`build`:214](../../../../accord_mobile_v2/lib/src/features/aparatchi/presentation/widgets/aparatchi_navigation_drawer.dart#L214) → [`workerDailyWaste`:257](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L257) (yig‘ma) · [`_load`:36](../../../../accord_mobile_v2/lib/src/features/waste/presentation/worker_daily_waste_screen.dart#L36) → [`workerDailyWaste`:257](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L257) (yig‘ma)
- **Qoidalar** [BR-WASTE-001](../rules/waste.md#br-waste-001)

## API-441

`GET /v1/mobile/waste/warehouses` · B R I S **× × × ×**

- **ERP** [`GET · warehouses`:38](../../../src/http/handlers/waste.rs#L38) → [`warehouses`:163](../../../src/http/handlers/waste.rs#L163) · `AdminAccess`
- **V2** [`build`:75](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_navigation.dart#L75) → [`wasteWarehouses`:261](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L261) (yig‘ma) · [`_loadWarehouses`:360](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L360) → [`wasteWarehouses`:261](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L261) (yig‘ma)
- **Qoidalar** [BR-WASTE-002](../rules/waste.md#br-waste-002)

## API-442

`GET /v1/mobile/werka/paddons/preview` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::admin::werka_paddon_preview`:40](../../../src/http/router/mobile/core.rs#L40) → [`werka_paddon_preview`:244](../../../src/http/handlers/admin/production_maps/wip.rs#L244) · `authorize_any_capability`, `WerkaAccess`
- **V2** [`_load`:107](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_paddon_receive_screen.dart#L107) → [`werkaPaddonPreview`:46](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L46) · [`_refreshSharedSnapshot`:174](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_paddon_receive_screen.dart#L174) → [`werkaPaddonPreview`:46](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L46)
- **Qoidalar** [BR-PADDON-009](../rules/paddon.md#br-paddon-009) · [BR-PADDON-010](../rules/paddon.md#br-paddon-010)

## API-443

`POST /v1/mobile/werka/paddons/receive` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::admin::werka_paddon_receive`:41](../../../src/http/router/mobile/core.rs#L41) → [`werka_paddon_receive`:329](../../../src/http/handlers/admin/production_maps/wip.rs#L329) · `authorize_any_capability`, `WerkaAccess`
- **V2** [`_accept`:223](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_paddon_receive_screen.dart#L223) → [`werkaReceivePaddon`:60](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L60)
- **Qoidalar** [BR-PADDON-010](../rules/paddon.md#br-paddon-010)

## API-444

`GET /v1/mobile/werka/qr/preview` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::admin::werka_qr_preview`:38](../../../src/http/router/mobile/core.rs#L38) → [`werka_qr_preview`:70](../../../src/http/handlers/admin/production_maps/warehouse_qr.rs#L70) · `authorize_warehouse_scan`, `check_receipt_scope`
- **V2** [`_handleCode`:144](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_stock_entry_qr_scan_screen_widgets_part_01.dart#L144) → [`werkaQrPreview`:148](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L148) · [`_resolveProductionQr`:177](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_stock_entry_qr_scan_screen_widgets_part_01.dart#L177) → [`werkaQrPreview`:148](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L148)
- **Qoidalar** [BR-PADDON-010](../rules/paddon.md#br-paddon-010) · [BR-PADDON-011](../rules/paddon.md#br-paddon-011)

## API-445

`POST /v1/mobile/werka/wip/receive` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::admin::werka_wip_receive`:39](../../../src/http/router/mobile/core.rs#L39) → [`werka_wip_receive`:153](../../../src/http/handlers/admin/production_maps/warehouse_qr.rs#L153) · `authorize_warehouse_scan`, `check_receipt_scope`
- **V2** [`_accept`:170](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_qr_preview_screen.dart#L170) → [`werkaReceiveWip`:162](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L162)
- **Qoidalar** [BR-PADDON-011](../rules/paddon.md#br-paddon-011)

## API-446

`GET /v1/mobile/worker-material-use` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::worker_material_use`:6](../../../src/http/router/mobile/admin_route_parts/material.rs#L6) → [`worker_material_use`:18](../../../src/http/handlers/admin/production_maps/worker_material_use.rs#L18) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_read`:134](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/worker_material_use_panel.dart#L134) → [`workerMaterialCandidates`:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_material_use.dart#L32)
- **Qoidalar** [BR-MATERIAL-007](../rules/material.md#br-material-007)

## API-447

`POST /v1/mobile/worker-material-use` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::worker_material_use`:6](../../../src/http/router/mobile/admin_route_parts/material.rs#L6) → [`worker_material_use`:18](../../../src/http/handlers/admin/production_maps/worker_material_use.rs#L18) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_scan`:199](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/worker_material_use_panel.dart#L199) → [`useWorkerMaterial`:53](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_material_use.dart#L53)
- **Qoidalar** [BR-MATERIAL-007](../rules/material.md#br-material-007)
