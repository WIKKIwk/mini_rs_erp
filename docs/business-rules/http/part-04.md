# HTTP · API-073 – API-096

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-073

`POST /v1/mobile/admin/production-maps/bosma-astatka` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_bosma_astatka`:185](../../../src/http/router/mobile/admin_route_parts/production.rs#L185) → [`production_map_bosma_astatka`:29](../../../src/http/handlers/admin/production_maps/astatka.rs#L29) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_runAstatkaReport`:2850](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L2850) → [`adminBosmaAstatkaReport`:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_bosma_astatka.dart#L85)
- **Qoidalar** [BR-HISTORY-009](../rules/history.md#br-history-009) · [BR-WASTE-005](../rules/waste.md#br-waste-005) · [BR-PAINT-001](../rules/paint.md#br-paint-001) · [BR-PAINT-002](../rules/paint.md#br-paint-002)

## API-074

`POST /v1/mobile/admin/production-maps/cancel-start` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_maps::production_map_cancel_start`:13](../../../src/http/router/mobile/admin_route_parts/production.rs#L13) → [`production_map_cancel_start`:12](../../../src/http/handlers/admin/production_maps/cancel_start.rs#L12) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_runWorkerCancelStart`:72](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/cancel_start.dart#L72) → [`adminCancelStartedWork`:66](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_cancel_start.dart#L66)
- **Qoidalar** [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-002](../rules/cancel.md#br-cancel-002) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003)

## API-075

`GET /v1/mobile/admin/production-maps/capacity` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_capacity`:37](../../../src/http/router/mobile/admin_route_parts/production.rs#L37) → [`production_map_capacity`:34](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L34) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`
- **V2** [`_load`:15](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart#L15) → [`adminApparatusCapacitySnapshot`:23](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L23)
- **Qoidalar** [BR-QUEUE-006](../rules/queue.md#br-queue-006)

## API-076

`PUT /v1/mobile/admin/production-maps/capacity` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_capacity`:37](../../../src/http/router/mobile/admin_route_parts/production.rs#L37) → [`production_map_capacity`:34](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L34) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`
- **V2** [`_saveProfile`:188](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart#L188) → [`adminSaveApparatusCapacityProfile`:62](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L62)
- **Qoidalar** [BR-QUEUE-006](../rules/queue.md#br-queue-006)

## API-077

`POST /v1/mobile/admin/production-maps/capacity/downtime` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_capacity_downtime`:41](../../../src/http/router/mobile/admin_route_parts/production.rs#L41) → [`production_map_capacity_downtime`:108](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L108) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_addDowntime`:323](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart#L323) → [`adminSaveApparatusDowntime`:127](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L127)
- **Qoidalar** [BR-QUEUE-006](../rules/queue.md#br-queue-006)

## API-078

`PUT /v1/mobile/admin/production-maps/capacity/downtime` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_capacity_downtime`:41](../../../src/http/router/mobile/admin_route_parts/production.rs#L41) → [`production_map_capacity_downtime`:108](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L108) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-QUEUE-006](../rules/queue.md#br-queue-006)

## API-079

`GET /v1/mobile/admin/production-maps/closed-order` · B R I S **✓ × × ✓**

- **ERP** [`GET · admin::production_map_closed_order_detail`:7](../../../src/http/router/mobile/admin_route_parts/production.rs#L7) → [`production_map_closed_order_detail`:107](../../../src/http/handlers/admin/production_maps/order_page_parts/read_detail.rs#L107) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`
- **V2** [`build`:745](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L745) → [`adminClosedProductionOrderDetail`:790](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_page.dart#L790)
- **Qoidalar** [BR-HISTORY-012](../rules/history.md#br-history-012) · [BR-SYNC-012](../rules/sync.md#br-sync-012)

## API-080

`GET /v1/mobile/admin/production-maps/closed-orders` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_closed_orders`:173](../../../src/http/router/mobile/admin_route_parts/production.rs#L173) → [`production_map_closed_orders`:191](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L191) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`
- **V2** [`_refreshClosedOrdersUntilCurrent`:1396](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L1396) → [`adminClosedProductionMapOrders`:319](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L319)
- **Qoidalar** [BR-HISTORY-004](../rules/history.md#br-history-004) · [BR-HISTORY-012](../rules/history.md#br-history-012)

## API-081

`GET /v1/mobile/admin/production-maps/completed-orders` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_completed_orders`:157](../../../src/http/router/mobile/admin_route_parts/production.rs#L157) → [`production_map_completed_orders`:27](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L27) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`
- **V2** [`loadCompletedProductionOrders`:17](../../../../accord_mobile_v2/lib/src/features/production/data/production_orders_repository.dart#L17) → [`adminCompletedProductionMapOrders`:157](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L157)
- **Qoidalar** [BR-HISTORY-012](../rules/history.md#br-history-012)

## API-082

`GET /v1/mobile/admin/production-maps/completion-request-decisions` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_completion_request_decisions`:169](../../../src/http/router/mobile/admin_route_parts/production.rs#L169) → [`production_map_completion_request_decisions`:160](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L160) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`_refreshWorkerCompletionRequestDecisions`:1346](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L1346) → [`adminProductionMapCompletionRequestDecisions`:289](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L289)
- **Qoidalar** [BR-CLOSE-006](../rules/close.md#br-close-006)

## API-083

`GET /v1/mobile/admin/production-maps/completion-requests` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_completion_requests`:161](../../../src/http/router/mobile/admin_route_parts/production.rs#L161) → [`production_map_completion_requests`:65](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L65) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`
- **V2** [`_refreshCompletionRequests`:1429](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L1429) → [`adminProductionMapCompletionRequests`:183](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L183) · [`_readOnce`:68](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_notifications_screen_widgets_part_01.dart#L68) → [`adminProductionMapCompletionRequests`:183](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L183)
- **Qoidalar** [BR-CLOSE-005](../rules/close.md#br-close-005)

## API-084

`POST /v1/mobile/admin/production-maps/completion-requests/decision` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_completion_request_decision`:165](../../../src/http/router/mobile/admin_route_parts/production.rs#L165) → [`production_map_completion_request_decision`:94](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L94) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_decideCompletionRequest`:195](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_notifications_screen_widgets_part_01.dart#L195) → [`adminProductionMapCompletionRequestDecision`:258](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L258)
- **Qoidalar** [BR-CLOSE-006](../rules/close.md#br-close-006)

## API-085

`POST /v1/mobile/admin/production-maps/finished-goods/receive` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_finished_goods_receive`:290](../../../src/http/router/mobile/admin_route_parts/production.rs#L290) → [`production_map_finished_goods_receive`:358](../../../src/http/handlers/admin/production_maps/wip.rs#L358) · `authorize_any_capability`, `WerkaAccess`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-PADDON-011](../rules/paddon.md#br-paddon-011)

## API-086

`GET /v1/mobile/admin/production-maps/lamination-settings` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_lamination_settings`:193](../../../src/http/router/mobile/admin_route_parts/production.rs#L193) → [`production_map_lamination_settings`:11](../../../src/http/handlers/admin/production_maps/lamination_settings.rs#L11) · `authorize_any_capability`, `authorize_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`build`:16](../../../../accord_mobile_v2/lib/src/features/admin/presentation/widgets/admin_lamination_settings_card.dart#L16) → [`laminationLabelSettings`:340](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L340)
- **Qoidalar** [BR-MACHINE-005](../rules/machine.md#br-machine-005)

## API-087

`PUT /v1/mobile/admin/production-maps/lamination-settings` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_lamination_settings`:193](../../../src/http/router/mobile/admin_route_parts/production.rs#L193) → [`production_map_lamination_settings`:11](../../../src/http/handlers/admin/production_maps/lamination_settings.rs#L11) · `authorize_any_capability`, `authorize_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`build`:27](../../../../accord_mobile_v2/lib/src/features/admin/presentation/widgets/admin_lamination_settings_card.dart#L27) → [`setLaminationLabelSettings`:355](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L355) · [`build`:36](../../../../accord_mobile_v2/lib/src/features/admin/presentation/widgets/admin_lamination_settings_card.dart#L36) → [`setLaminationLabelSettings`:355](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L355)
- **Qoidalar** [BR-MACHINE-005](../rules/machine.md#br-machine-005)

## API-088

`GET /v1/mobile/admin/production-maps/laminatsiya-astatka` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_laminatsiya_astatka`:189](../../../src/http/router/mobile/admin_route_parts/production.rs#L189) → [`production_map_laminatsiya_astatka`:193](../../../src/http/handlers/admin/production_maps/astatka.rs#L193) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_runIntegratedLaminationAstatka`:35](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/layer_remainders.dart#L35) → [`adminLaminationAstatkaSnapshot`:404](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L404)
- **Qoidalar** [BR-HISTORY-010](../rules/history.md#br-history-010) · [BR-HISTORY-011](../rules/history.md#br-history-011)

## API-089

`POST /v1/mobile/admin/production-maps/laminatsiya-astatka` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_laminatsiya_astatka`:189](../../../src/http/router/mobile/admin_route_parts/production.rs#L189) → [`production_map_laminatsiya_astatka`:193](../../../src/http/handlers/admin/production_maps/astatka.rs#L193) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_runIntegratedLaminationAstatka`:179](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/layer_remainders.dart#L179) → [`adminSubmitLaminationAstatka`:436](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L436) · [`_runAstatkaReport`:2864](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L2864) → [`adminLaminatsiyaAstatkaReport`:420](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L420)
- **Qoidalar** [BR-HISTORY-010](../rules/history.md#br-history-010) · [BR-HISTORY-011](../rules/history.md#br-history-011) · [BR-WASTE-005](../rules/waste.md#br-waste-005)

## API-090

`GET /v1/mobile/admin/production-maps/layer-remainders` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_layer_remainders`:197](../../../src/http/router/mobile/admin_route_parts/production.rs#L197) → [`production_map_layer_remainders`:32](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L32) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueManage`
- **V2** [`_load`:382](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/layer_remainders.dart#L382) → [`adminLayerRemainders`:456](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L456)
- **Qoidalar** [BR-WIP-006](../rules/wip.md#br-wip-006)

## API-091

`POST /v1/mobile/admin/production-maps/layer-remainders` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_layer_remainders`:197](../../../src/http/router/mobile/admin_route_parts/production.rs#L197) → [`production_map_layer_remainders`:32](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L32) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueManage`
- **V2** [`adminRecordLayerRemainder`:489](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L489) (yig‘ma)
- **Qoidalar** [BR-WIP-006](../rules/wip.md#br-wip-006) · [BR-CALC-001](../rules/calc.md#br-calc-001)

## API-092

`POST /v1/mobile/admin/production-maps/layer-remainders/reprint` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_layer_remainder_reprint`:201](../../../src/http/router/mobile/admin_route_parts/production.rs#L201) → [`production_map_layer_remainder_reprint`:113](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L113)
- **V2** [`_runIntegratedLaminationAstatka`:238](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/layer_remainders.dart#L238) → [`adminLayerRemainderReprint`:518](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L518) (yig‘ma) · [`_reprint`:417](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/layer_remainders.dart#L417) → [`adminLayerRemainderReprint`:518](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L518) (yig‘ma)
- **Qoidalar** [BR-WIP-006](../rules/wip.md#br-wip-006)

## API-093

`GET /v1/mobile/admin/production-maps/live` · B R I S **✓ ✓ WS ✓**

- **ERP** [`ANY · admin::production_map_live`:149](../../../src/http/router/mobile/admin_route_parts/production.rs#L149) → [`production_map_live`:22](../../../src/http/handlers/admin/production_maps/completion.rs#L22) · `require_paged_live_capability`, `require_any_live_capability`
- **V2** [`_connectWorkerLiveStreamOnce`:363](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L363) → [`adminProductionMapLiveStream`:524](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L524) → [`adminProductionMapLiveUri`:454](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L454)
- **Qoidalar** [BR-MACHINE-013](../rules/machine.md#br-machine-013) · [BR-SYNC-001](../rules/sync.md#br-sync-001) · [BR-SYNC-003](../rules/sync.md#br-sync-003) · [BR-SYNC-004](../rules/sync.md#br-sync-004) · [BR-SYNC-010](../rules/sync.md#br-sync-010)

## API-094

`POST /v1/mobile/admin/production-maps/move` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_move`:117](../../../src/http/router/mobile/admin_route_parts/production.rs#L117) → [`production_map_move`:73](../../../src/http/handlers/admin/production_maps/move_run.rs#L73) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`adminMoveProductionMapOrder`:404](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L404)
- **Qoidalar** [BR-MAP-010](../rules/map.md#br-map-010)

## API-095

`POST /v1/mobile/admin/production-maps/move-batch` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_move_batch`:121](../../../src/http/router/mobile/admin_route_parts/production.rs#L121) → [`production_map_move_batch`:3](../../../src/http/handlers/admin/production_maps/move_run.rs#L3) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_performOrdersBetweenApparatusMove`:713](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/transfer/move_state.dart#L713) → [`adminMoveProductionMapOrdersBatch`:609](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L609)
- **Qoidalar** [BR-MAP-010](../rules/map.md#br-map-010)

## API-096

`DELETE /v1/mobile/admin/production-maps/opening-wip` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_opening_wip`:61](../../../src/http/router/mobile/admin_route_parts/production.rs#L61) → [`production_map_opening_wip`:59](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L59) · `authorize_any_capability`, `require_wip_order_read_scope`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`
- **V2** [`_confirmDelete`:241](../../../../accord_mobile_v2/lib/src/features/production/presentation/opening_wip/batch_list.dart#L241) → [`adminDeleteOpeningWipBatch`:155](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L155)
- **Qoidalar** [BR-WIP-004](../rules/wip.md#br-wip-004)
