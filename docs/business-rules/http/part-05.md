# HTTP · API-097 – API-120

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-097

`GET /v1/mobile/admin/production-maps/opening-wip` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_opening_wip`:61](../../../src/http/router/mobile/admin_route_parts/production.rs#L61) → [`production_map_opening_wip`:59](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L59) · `authorize_any_capability`, `require_wip_order_read_scope`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`
- **V2** [`_load`:42](../../../../accord_mobile_v2/lib/src/features/production/presentation/opening_wip/batch_list.dart#L42) → [`adminOpeningWipRecords`:63](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L63) · [`_load`:179](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/detail_map_widgets.dart#L179) → [`adminOpeningWipRecords`:63](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L63)
- **Qoidalar** [BR-WIP-003](../rules/wip.md#br-wip-003)

## API-098

`POST /v1/mobile/admin/production-maps/opening-wip` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_opening_wip`:61](../../../src/http/router/mobile/admin_route_parts/production.rs#L61) → [`production_map_opening_wip`:59](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L59) · `authorize_any_capability`, `require_wip_order_read_scope`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`
- **V2** [`_submit`:662](../../../../accord_mobile_v2/lib/src/features/production/presentation/opening_wip/opening_wip_wizard.dart#L662) → [`adminCreateOpeningWip`:14](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L14)
- **Qoidalar** [BR-WIP-002](../rules/wip.md#br-wip-002)

## API-099

`POST /v1/mobile/admin/production-maps/opening-wip/lookup` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_opening_wip_lookup`:69](../../../src/http/router/mobile/admin_route_parts/production.rs#L69) → [`production_map_opening_wip_lookup`:237](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L237) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_handleWorkerFabQr`:1778](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L1778) → [`adminLookupOpeningWip`:184](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L184) · [`_checkWorkerWipScan`:575](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_scan.dart#L575) → [`adminLookupOpeningWip`:184](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L184) · [`_loadInputProgressBatches`:3660](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3660) → [`adminOpeningWipCandidates`:233](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L233)
- **Qoidalar** [BR-WIP-003](../rules/wip.md#br-wip-003)

## API-100

`POST /v1/mobile/admin/production-maps/opening-wip/print` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_opening_wip_print`:65](../../../src/http/router/mobile/admin_route_parts/production.rs#L65) → [`production_map_opening_wip_print`:152](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L152) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`printOpeningWipBatch`:9](../../../../accord_mobile_v2/lib/src/features/production/data/opening_wip_print.dart#L9) → [`adminPrintOpeningWip`:278](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L278) · [`_reprintWip`:379](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_history_sheet.dart#L379) → [`adminPrintOpeningWip`:278](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L278)
- **Qoidalar** [BR-WIP-003](../rules/wip.md#br-wip-003)

## API-101

`POST /v1/mobile/admin/production-maps/opening-wip/qr/report` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_opening_wip_qr_report`:73](../../../src/http/router/mobile/admin_route_parts/production.rs#L73) → [`production_map_opening_wip_qr_report`:358](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L358) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`lookupProgressQr`:29](../../../../accord_mobile_v2/lib/src/features/production/data/progress_qr_lookup.dart#L29) → [`adminOpeningWipQrReport`:114](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L114) · [`_identifyWorkerWip`:40](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_scan.dart#L40) → [`adminOpeningWipQrReport`:114](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L114)
- **Qoidalar** [BR-WIP-003](../rules/wip.md#br-wip-003)

## API-102

`POST /v1/mobile/admin/production-maps/order-alert` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_order_alert`:16](../../../src/http/router/mobile/admin_route_parts/production.rs#L16) → [`production_map_order_alert`:70](../../../src/http/handlers/admin/production_maps/order_alerts.rs#L70) · `authorize_any_capability`, `ApparatusQueueManage`
- **V2** [`_send`:60](../../../../accord_mobile_v2/lib/src/features/aparatchi/presentation/widgets/order_alert_button.dart#L60) → [`sendOrderAlert`:21](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_alert.dart#L21)
- **Qoidalar** [BR-SYNC-008](../rules/sync.md#br-sync-008)

## API-103

`POST /v1/mobile/admin/production-maps/order-control` · B R I S **✓ × × ×**

- **ERP** [`POST · admin::production_map_order_control`:209](../../../src/http/router/mobile/admin_route_parts/production.rs#L209) → [`production_map_order_control`:19](../../../src/http/handlers/admin/production_maps/order_control.rs#L19) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_runOrderControlAction`:2993](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2993) → [`adminProductionMapOrderControl`:168](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L168) · [`_showOrderActions`:2841](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2841) → [`adminEarlyCloseProductionOrder`:221](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L221)
- **Qoidalar** [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-MAP-005](../rules/map.md#br-map-005) · [BR-MAP-017](../rules/map.md#br-map-017)

## API-104

`GET /v1/mobile/admin/production-maps/order-document-number` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_maps::production_map_order_document_number`:22](../../../src/http/router/mobile/admin_route_parts/production.rs#L22) → [`production_map_order_document_number`:30](../../../src/http/handlers/admin/production_maps_order_edit.rs#L30) · `authorize_any_capability`
- **V2** [`_editOrderDocumentNumber`:2587](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2587) → [`adminOrderDocumentNumber`:29](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L29) → [`_orderDocumentNumberUri`:20](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L20) · [`_editOrderDocumentNumber`:2595](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2595) → [`adminSaveOrderDocumentNumber`:67](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L67) → [`_orderDocumentNumberUri`:20](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L20)
- **Qoidalar** [BR-MAP-008](../rules/map.md#br-map-008)

## API-105

`PUT /v1/mobile/admin/production-maps/order-document-number` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_maps::production_map_order_document_number`:22](../../../src/http/router/mobile/admin_route_parts/production.rs#L22) → [`production_map_order_document_number`:30](../../../src/http/handlers/admin/production_maps_order_edit.rs#L30) · `authorize_any_capability`
- **V2** [`_editOrderDocumentNumber`:2587](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2587) → [`adminOrderDocumentNumber`:29](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L29) → [`_orderDocumentNumberUri`:20](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L20) · [`_editOrderDocumentNumber`:2595](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2595) → [`adminSaveOrderDocumentNumber`:67](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L67) → [`_orderDocumentNumberUri`:20](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L20)
- **Qoidalar** [BR-MAP-008](../rules/map.md#br-map-008)

## API-106

`GET /v1/mobile/admin/production-maps/order-edit` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_order_edit`:21](../../../src/http/router/mobile/admin_route_parts/production.rs#L21) → [`production_map_order_edit`:112](../../../src/http/handlers/admin/production_maps_order_edit.rs#L112) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapEdit`, `ProductionOrderEdit`
- **V2** [`_showOrderActions`:2889](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2889) → [`adminOpenedOrderEditSource`:216](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L216)
- **Qoidalar** [BR-MAP-002](../rules/map.md#br-map-002)

## API-107

`PUT /v1/mobile/admin/production-maps/order-edit` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_order_edit`:21](../../../src/http/router/mobile/admin_route_parts/production.rs#L21) → [`production_map_order_edit`:112](../../../src/http/handlers/admin/production_maps_order_edit.rs#L112) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapEdit`, `ProductionOrderEdit`
- **V2** [`_saveLiveFlexoLak`:196](../../../../accord_mobile_v2/lib/src/features/production/presentation/map_editor/flexo_lak.dart#L196) → [`adminEditMapFlexoLak`:173](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L173) · [`_saveOpenedOrder`:254](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/order_calculator_screen.dart#L254) → [`adminSaveOpenedOrderEdit`:240](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L240)
- **Qoidalar** [BR-ACCESS-006](../rules/access.md#br-access-006) · [BR-MAP-002](../rules/map.md#br-map-002)

## API-108

`GET /v1/mobile/admin/production-maps/order-image/view` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_order_image_view`:153](../../../src/http/router/mobile/admin_route_parts/production.rs#L153) → [`production_map_order_image_view`:13](../../../src/http/handlers/admin/production_maps/order_image.rs#L13) · `authorize_any_capability`, `require_order_scope`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `QolipManage`, `PreparationAccess`
- **V2** [`build`:22](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_finished.dart#L22) → [`adminProductionMapOrderImageUrl`:18](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L18) · [`initState`:187](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L187) → [`adminProductionMapOrderImageUrl`:18](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L18)
- **Qoidalar** [BR-HISTORY-013](../rules/history.md#br-history-013)

## API-109

`GET /v1/mobile/admin/production-maps/order-page` · B R I S **✓ × × ✓**

- **ERP** [`GET · admin::production_map_order_page`:5](../../../src/http/router/mobile/admin_route_parts/production.rs#L5) → [`production_map_order_page`:110](../../../src/http/handlers/admin/production_maps/order_page.rs#L110) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`
- **V2** [`_readAdminWindow`:203](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/management/order_paging.dart#L203) → [`adminProductionOrderPage`:695](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_page.dart#L695) · [`release`:109](../../../../accord_mobile_v2/lib/src/features/production/state/sequence_warm_store.dart#L109) → [`adminProductionOrderPage`:695](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_page.dart#L695)
- **Qoidalar** [BR-ACCESS-003](../rules/access.md#br-access-003) · [BR-SYNC-010](../rules/sync.md#br-sync-010) · [BR-SYNC-011](../rules/sync.md#br-sync-011) · [BR-SYNC-013](../rules/sync.md#br-sync-013)

## API-110

`GET /v1/mobile/admin/production-maps/order-scan-bootstrap` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_order_scan_bootstrap`:129](../../../src/http/router/mobile/admin_route_parts/production.rs#L129) → [`production_map_order_scan_bootstrap`:48](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L48)
- **V2** [`_fetchCurrentQueueActionControl`:1480](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1480) → [`adminOrderScanBootstrap`:364](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_scan_bootstrap.dart#L364) · [`_acceptInitialFabScan`:22](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/qr_context.dart#L22) → [`adminOrderScanBootstrap`:364](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_scan_bootstrap.dart#L364)
- **Qoidalar** [BR-QR-005](../rules/qr.md#br-qr-005) · [BR-QOLIP-001](../rules/qolip.md#br-qolip-001)

## API-111

`GET /v1/mobile/admin/production-maps/order-summary` · B R I S **✓ × × ✓**

- **ERP** [`GET · admin::production_map_order_summary`:23](../../../src/http/router/mobile/admin_route_parts/production.rs#L23) → [`production_map_order_summary`:70](../../../src/http/handlers/admin/production_maps_order_edit.rs#L70) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`
- **V2** [`_showRezkaEditSheet`:15](../../../../accord_mobile_v2/lib/src/features/production/presentation/map_editor/rezka_edit_sheet.dart#L15) → [`adminProductionMapOrderSummary`:21](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_summary.dart#L21) · [`_load`:50](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/summary_details.dart#L50) → [`adminProductionMapOrderSummary`:21](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_summary.dart#L21)
- **Qoidalar** [BR-HISTORY-012](../rules/history.md#br-history-012)

## API-112

`GET /v1/mobile/admin/production-maps/output-stats` · B R I S **✓ ✓ × ✓**

- **ERP** [`GET · admin::production_maps::production_map_output_stats`:4](../../../src/http/router/mobile/admin_route_parts/production.rs#L4) → [`production_map_output_stats`:7](../../../src/http/handlers/admin/production_maps/output_stats.rs#L7) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-CALC-001](../rules/calc.md#br-calc-001) · [BR-HISTORY-002](../rules/history.md#br-history-002)

## API-113

`GET /v1/mobile/admin/production-maps/paddons` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_paddons`:237](../../../src/http/router/mobile/admin_route_parts/production.rs#L237) → [`production_map_paddons`:127](../../../src/http/handlers/admin/production_maps/paddons.rs#L127) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`_loadPaddons`:106](../../../../accord_mobile_v2/lib/src/features/aparatchi/presentation/widgets/active_rezka_paddon_action.dart#L106) → [`adminPaddons`:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L348) · [`_load`:129](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/paddon_list_screen.dart#L129) → [`adminPaddons`:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L348)
- **Qoidalar** [BR-PADDON-001](../rules/paddon.md#br-paddon-001)

## API-114

`GET /v1/mobile/admin/production-maps/paddons/active` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_active_paddon`:241](../../../src/http/router/mobile/admin_route_parts/production.rs#L241) → [`production_map_active_paddon`:17](../../../src/http/handlers/admin/production_maps/paddons.rs#L17) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`load`:29](../../../../accord_mobile_v2/lib/src/core/production/active_rezka_paddon_store.dart#L29) → [`activeRezkaPaddon`:311](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L311)
- **Qoidalar** [BR-PADDON-003](../rules/paddon.md#br-paddon-003)

## API-115

`PUT /v1/mobile/admin/production-maps/paddons/active` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_active_paddon`:241](../../../src/http/router/mobile/admin_route_parts/production.rs#L241) → [`production_map_active_paddon`:17](../../../src/http/handlers/admin/production_maps/paddons.rs#L17) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`save`:32](../../../../accord_mobile_v2/lib/src/core/production/active_rezka_paddon_store.dart#L32) → [`setActiveRezkaPaddon`:320](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L320)
- **Qoidalar** [BR-PADDON-003](../rules/paddon.md#br-paddon-003)

## API-116

`POST /v1/mobile/admin/production-maps/paddons/active/next` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_map_paddon_next`:254](../../../src/http/router/mobile/admin_route_parts/production.rs#L254) → [`production_map_paddon_next`:149](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L149) · `authorize_any_capability`, `require_paddon_visible`, `ApparatusQueueManage`
- **V2** [`_printPaddonQr`:111](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_print_workflow.dart#L111) → [`createActivePaddonSuccessor`:286](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L286)
- **Qoidalar** [BR-PADDON-007](../rules/paddon.md#br-paddon-007)

## API-117

`POST /v1/mobile/admin/production-maps/paddons/create` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_create`:262](../../../src/http/router/mobile/admin_route_parts/production.rs#L262) → [`production_map_paddon_create`:1](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L1) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_createPaddon`:186](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/paddon_list_screen.dart#L186) → [`adminPaddonCreate`:477](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L477)
- **Qoidalar** [BR-PADDON-001](../rules/paddon.md#br-paddon-001)

## API-118

`POST /v1/mobile/admin/production-maps/paddons/delete` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_delete`:266](../../../src/http/router/mobile/admin_route_parts/production.rs#L266) → [`production_map_paddon_delete`:55](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L55) · `authorize_any_capability`, `require_paddon_visible`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_paddonActions`:239](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/paddon_list_screen.dart#L239) → [`adminPaddonDelete`:506](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L506)
- **Qoidalar** [BR-PADDON-001](../rules/paddon.md#br-paddon-001)

## API-119

`GET /v1/mobile/admin/production-maps/paddons/detail` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_paddon_detail`:245](../../../src/http/router/mobile/admin_route_parts/production.rs#L245) → [`production_map_paddon_detail`:176](../../../src/http/handlers/admin/production_maps/paddons.rs#L176) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`_load`:9](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_item_actions.dart#L9) → [`adminPaddonDetail`:372](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L372) (yig‘ma)
- **Qoidalar** [BR-PADDON-001](../rules/paddon.md#br-paddon-001) · [BR-PADDON-009](../rules/paddon.md#br-paddon-009)

## API-120

`POST /v1/mobile/admin/production-maps/paddons/items/add` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_item_add`:270](../../../src/http/router/mobile/admin_route_parts/production.rs#L270) → [`production_map_paddon_item_add`:84](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L84) · `authorize_any_capability`, `require_paddon_visible`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`adminPaddonAddWip`:526](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L526)
- **Qoidalar** [BR-PADDON-004](../rules/paddon.md#br-paddon-004)
