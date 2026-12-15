# HTTP · API-145 – API-168

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-145

`POST /v1/mobile/admin/production-maps/reactivation/preview` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_map_reactivation_preview`:8](../../../src/http/router/mobile/admin_route_parts/production.rs#L8) → [`production_map_reactivation_preview`:5](../../../src/http/handlers/admin/production_maps/reactivation.rs#L5) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_showWorkerWorkReactivation`:112](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation.dart#L112) → [`adminWorkReactivationPreview`:114](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_reactivation.dart#L114) (yig‘ma)
- **Qoidalar** [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-CLOSE-003](../rules/close.md#br-close-003)

## API-146

`POST /v1/mobile/admin/production-maps/reactivation/reclose` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_map_reactivation_reclose`:10](../../../src/http/router/mobile/admin_route_parts/production.rs#L10) → [`production_map_reactivation_reclose`:153](../../../src/http/handlers/admin/production_maps/reactivation.rs#L153) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_runWorkerReclose`:60](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation_reclose.dart#L60) → [`adminRecloseReactivatedWork`:66](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_reactivation_reclose.dart#L66)
- **Qoidalar** [BR-CLOSE-004](../rules/close.md#br-close-004)

## API-147

`GET /v1/mobile/admin/production-maps/replay` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_replay`:141](../../../src/http/router/mobile/admin_route_parts/production.rs#L141) → [`production_map_replay`:361](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L361) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `QolipManage`, `PreparationAccess`
- **V2** [`_recoverLiveDeltaGap`:768](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L768) → [`adminProductionMapReplay`:642](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L642)
- **Qoidalar** [BR-SYNC-005](../rules/sync.md#br-sync-005)

## API-148

`GET /v1/mobile/admin/production-maps/rezka-astatka` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_rezka_astatka`:205](../../../src/http/router/mobile/admin_route_parts/production.rs#L205) → [`production_map_rezka_astatka`:340](../../../src/http/handlers/admin/production_maps/astatka.rs#L340) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_runRezkaAstatkaReport`:2935](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L2935) → [`adminRezkaAstatkaSnapshot`:40](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L40)
- **Qoidalar** [BR-REZKA-005](../rules/rezka.md#br-rezka-005)

## API-149

`POST /v1/mobile/admin/production-maps/rezka-astatka` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_rezka_astatka`:205](../../../src/http/router/mobile/admin_route_parts/production.rs#L205) → [`production_map_rezka_astatka`:340](../../../src/http/handlers/admin/production_maps/astatka.rs#L340) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_runRezkaAstatkaReport`:3022](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3022) → [`adminRezkaAstatkaReport`:170](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L170)
- **Qoidalar** [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-REZKA-006](../rules/rezka.md#br-rezka-006) · [BR-WASTE-005](../rules/waste.md#br-waste-005)

## API-150

`GET /v1/mobile/admin/production-maps/rezka-output-report` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_rezka_output_report`:133](../../../src/http/router/mobile/admin_route_parts/production.rs#L133) → [`production_map_rezka_output_report`:13](../../../src/http/handlers/admin/production_maps/rezka_output_report.rs#L13)
- **V2** [`_runProgressAction`:3446](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3446) → [`adminRezkaOutputReport`:67](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_rezka_output_report.dart#L67)
- **Qoidalar** [BR-REZKA-001](../rules/rezka.md#br-rezka-001)

## API-151

`POST /v1/mobile/admin/production-maps/run` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_run`:29](../../../src/http/router/mobile/admin_route_parts/production.rs#L29) → [`production_map_run`:98](../../../src/http/handlers/admin/production_maps/move_run.rs#L98) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`adminRunProductionMap`:671](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L671)
- **Qoidalar** [BR-MAP-009](../rules/map.md#br-map-009)

## API-152

`GET /v1/mobile/admin/production-maps/scanned-wips` · B R I S **✓ ✓ × ×**

- **ERP** [`GET · admin::production_maps::production_map_scanned_wips`:14](../../../src/http/router/mobile/admin_route_parts/production.rs#L14) → [`production_map_scanned_wips`:12](../../../src/http/handlers/admin/production_maps/scanned_wip.rs#L12) · `authorize_capability`, `ApparatusQueueRead`
- **V2** [`_load`:126](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/scanned_wip.dart#L126) → [`adminScannedWips`:87](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_scanned_wip.dart#L87)
- **Qoidalar** [BR-CANCEL-004](../rules/cancel.md#br-cancel-004)

## API-153

`POST /v1/mobile/admin/production-maps/scanned-wips/return` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_maps::production_map_return_scanned_wip`:15](../../../src/http/router/mobile/admin_route_parts/production.rs#L15) → [`production_map_return_scanned_wip`:41](../../../src/http/handlers/admin/production_maps/scanned_wip.rs#L41) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_returnWip`:167](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/scanned_wip.dart#L167) → [`adminReturnScannedWip`:142](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_scanned_wip.dart#L142)
- **Qoidalar** [BR-CANCEL-002](../rules/cancel.md#br-cancel-002) · [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006)

## API-154

`POST /v1/mobile/admin/production-maps/schedule` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_schedule`:45](../../../src/http/router/mobile/admin_route_parts/production.rs#L45) → [`production_map_schedule`:136](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L136) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_scheduleOrder`:247](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart#L247) → [`adminScheduleApparatusOrder`:187](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L187)
- **Qoidalar** [BR-QUEUE-007](../rules/queue.md#br-queue-007)

## API-155

`POST /v1/mobile/admin/production-maps/schedule/cancel` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_schedule_cancel`:49](../../../src/http/router/mobile/admin_route_parts/production.rs#L49) → [`production_map_schedule_cancel`:165](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L165) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_cancelReservation`:279](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart#L279) → [`adminCancelApparatusScheduleReservation`:272](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L272)
- **Qoidalar** [BR-QUEUE-008](../rules/queue.md#br-queue-008)

## API-156

`GET /v1/mobile/admin/production-maps/sequence` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_sequence`:137](../../../src/http/router/mobile/admin_route_parts/production.rs#L137) → [`production_map_sequence`:33](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L33) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `QolipManage`, `PreparationAccess`
- **V2** [`_readAdminSequenceDetail`:20](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/management/order_detail.dart#L20) → [`adminProductionOrderDetail`:741](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_page.dart#L741) · [`_readOrdersListDetail`:31](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/management/orders_detail.dart#L31) → [`adminProductionOrderDetail`:741](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_page.dart#L741) · [`FactoryMapLive`:17](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_live.dart#L17) → [`adminProductionMapQueueSnapshot`:34](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L34) → [`_loadProductionMapQueueSnapshot`:98](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L98) · [`_readWorkerListDetail`:20](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/queue_list.dart#L20) → [`workerProductionOrderDetail`:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348)
- **Qoidalar** [BR-ACCESS-004](../rules/access.md#br-access-004) · [BR-MACHINE-001](../rules/machine.md#br-machine-001) · [BR-MACHINE-013](../rules/machine.md#br-machine-013) · [BR-QUEUE-001](../rules/queue.md#br-queue-001) · [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-MAP-012](../rules/map.md#br-map-012) · [BR-SYNC-001](../rules/sync.md#br-sync-001) · [BR-SYNC-002](../rules/sync.md#br-sync-002) · [BR-SYNC-004](../rules/sync.md#br-sync-004) · [BR-SYNC-011](../rules/sync.md#br-sync-011) · [BR-SYNC-012](../rules/sync.md#br-sync-012) · [BR-SYNC-013](../rules/sync.md#br-sync-013) · [BR-TRAIN-001](../rules/train.md#br-train-001)

## API-157

`POST /v1/mobile/admin/production-maps/sequence` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_sequence`:137](../../../src/http/router/mobile/admin_route_parts/production.rs#L137) → [`production_map_sequence`:33](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L33) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `QolipManage`, `PreparationAccess`
- **V2** [`_drainSequenceMoves`:386](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/transfer/move_state.dart#L386) → [`adminMoveProductionMapSequence`:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85)
- **Qoidalar** [BR-QUEUE-004](../rules/queue.md#br-queue-004) · [BR-PAUSE-004](../rules/pause.md#br-pause-004)

## API-158

`PUT /v1/mobile/admin/production-maps/sequence` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_sequence`:137](../../../src/http/router/mobile/admin_route_parts/production.rs#L137) → [`production_map_sequence`:33](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L33) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `QolipManage`, `PreparationAccess`
- **V2** [`adminSaveProductionMapSequence`:444](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L444)
- **Qoidalar** [BR-QUEUE-004](../rules/queue.md#br-queue-004) · [BR-QUEUE-005](../rules/queue.md#br-queue-005)

## API-159

`GET /v1/mobile/admin/production-maps/stage-participants` · B R I S **✓ × × ×**

- **ERP** [`GET · admin::production_maps::production_map_stage_participants`:6](../../../src/http/router/mobile/admin_route_parts/production.rs#L6) → [`production_map_stage_participants`:10](../../../src/http/handlers/admin/production_maps/participants.rs#L10) · `authorize_capability`, `AdminAccess`
- **V2** [`_load`:34](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/stage_participants.dart#L34) → [`adminStageParticipants`:49](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_stage_participants.dart#L49)
- **Qoidalar** [BR-MAP-012](../rules/map.md#br-map-012) · [BR-HISTORY-003](../rules/history.md#br-history-003)

## API-160

`POST /v1/mobile/admin/production-maps/temporary-pause` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_map_temporary_pause`:12](../../../src/http/router/mobile/admin_route_parts/production.rs#L12) → [`production_map_temporary_pause`:12](../../../src/http/handlers/admin/production_maps/temporary_pause.rs#L12) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_runWorkerTemporaryPause`:64](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L64) → [`adminTemporarilyPauseWork`:49](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_temporary_pause.dart#L49)
- **Qoidalar** [BR-PAUSE-003](../rules/pause.md#br-pause-003) · [BR-PAUSE-007](../rules/pause.md#br-pause-007)

## API-161

`GET /v1/mobile/admin/production-maps/wip-batches` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_wip_batches`:286](../../../src/http/router/mobile/admin_route_parts/production.rs#L286) → [`production_map_wip_batches`:72](../../../src/http/handlers/admin/production_maps/wip.rs#L72) · `authorize_any_capability`, `require_wip_order_read_scope`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`
- **V2** [`_load`:107](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_map_screen_models_part_02.dart#L107) → [`adminWipBatches`:84](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L84) · [`_load`:25](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_wip_batches_screen_declarations_part_01.dart#L25) → [`adminWipBatches`:84](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L84)
- **Qoidalar** [BR-ACCESS-003](../rules/access.md#br-access-003) · [BR-WIP-005](../rules/wip.md#br-wip-005)

## API-162

`PUT /v1/mobile/admin/production-maps/with-order` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_save_with_order`:53](../../../src/http/router/mobile/admin_route_parts/production.rs#L53) → [`production_map_save_with_order`:364](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L364) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionOrderCreate`
- **V2** [`_openOrderFromSavedMap`:84](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/order_actions.dart#L84) → [`adminSaveProductionMapWithOrder`:399](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L399) · [`_saveMap`:148](../../../../accord_mobile_v2/lib/src/features/production/presentation/map_editor/map_definition.dart#L148) → [`adminSaveProductionMapWithOrder`:399](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L399)
- **Qoidalar** [BR-ACCESS-003](../rules/access.md#br-access-003) · [BR-MAP-006](../rules/map.md#br-map-006) · [BR-MAP-007](../rules/map.md#br-map-007) · [BR-MAP-016](../rules/map.md#br-map-016) · [BR-PLAN-005](../rules/plan.md#br-plan-005) · [BR-PLAN-008](../rules/plan.md#br-plan-008)

## API-163

`DELETE /v1/mobile/admin/raw-material-assignments` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_assignments`:43](../../../src/http/router/mobile/admin_route_parts/material.rs#L43) → [`raw_material_assignments`:2](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L2) · `authorize_any_capability`, `require_order_scope`, `require_capability`, `require_tayyorlov_order_scope`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`, `ApparatusQueueManage`
- **V2** [`_unlinkSelectedRawMaterials`:203](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L203) → [`adminUnlinkRawMaterialAssignment`:150](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L150) · [`_unlink`:300](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart#L300) → [`adminUnlinkRawMaterialAssignment`:150](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L150)
- **Qoidalar** [BR-MATERIAL-010](../rules/material.md#br-material-010) · [BR-MATERIAL-011](../rules/material.md#br-material-011)

## API-164

`GET /v1/mobile/admin/raw-material-assignments` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::raw_material_assignments`:43](../../../src/http/router/mobile/admin_route_parts/material.rs#L43) → [`raw_material_assignments`:2](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L2) · `authorize_any_capability`, `require_order_scope`, `require_capability`, `require_tayyorlov_order_scope`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`, `ApparatusQueueManage`
- **V2** [`_load`:104](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_map_screen_models_part_02.dart#L104) → [`adminRawMaterialAssignments`:303](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L303) · [`_loadDetail`:97](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart#L97) → [`adminRawMaterialAssignments`:303](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L303)
- **Qoidalar** [BR-MATERIAL-002](../rules/material.md#br-material-002) · [BR-MATERIAL-010](../rules/material.md#br-material-010)

## API-165

`POST /v1/mobile/admin/raw-material-assignments` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_assignments`:43](../../../src/http/router/mobile/admin_route_parts/material.rs#L43) → [`raw_material_assignments`:2](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L2) · `authorize_any_capability`, `require_order_scope`, `require_capability`, `require_tayyorlov_order_scope`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`, `ApparatusQueueManage`
- **V2** [`_confirmAndAssign`:255](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart#L255) → [`adminAssignRawMaterialToOrder`:430](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L430) · [`_assign`:236](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sequence/sequence_assignment_sheet.dart#L236) → [`adminAssignRawMaterialToOrder`:430](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L430)
- **Qoidalar** [BR-MATERIAL-002](../rules/material.md#br-material-002) · [BR-MATERIAL-003](../rules/material.md#br-material-003) · [BR-MATERIAL-010](../rules/material.md#br-material-010)

## API-166

`GET /v1/mobile/admin/raw-material-assignments/candidate-orders` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_assignment_candidate_orders`:35](../../../src/http/router/mobile/admin_route_parts/material.rs#L35) → [`raw_material_assignment_candidate_orders`:239](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignment_diagnostics.rs#L239) · `authorize_any_capability`, `require_material_item_group_scope`, `require_material_warehouse_scope`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`
- **V2** [`_loadCandidates`:128](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart#L128) → [`adminRawMaterialAssignmentCandidateOrders`:156](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L156)
- **Qoidalar** [BR-STOCK-016](../rules/stock.md#br-stock-016) · [BR-MATERIAL-003](../rules/material.md#br-material-003)

## API-167

`GET /v1/mobile/admin/raw-material-assignments/candidates` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_assignment_candidates`:31](../../../src/http/router/mobile/admin_route_parts/material.rs#L31) → [`raw_material_assignment_candidates`:264](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L264) · `authorize_any_capability`, `require_tayyorlov_order_scope`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`
- **V2** [`_load`:175](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sequence/sequence_assignment_sheet.dart#L175) → [`adminRawMaterialAssignmentCandidates`:91](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L91) · [`_loadManualCandidates`:75](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/assignment_loading_and_scanning.dart#L75) → [`adminRawMaterialAssignmentCandidates`:91](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L91)
- **Qoidalar** [BR-MATERIAL-002](../rules/material.md#br-material-002) · [BR-MATERIAL-003](../rules/material.md#br-material-003)

## API-168

`GET /v1/mobile/admin/raw-material-assignments/diagnostics` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::raw_material_assignment_diagnostics`:39](../../../src/http/router/mobile/admin_route_parts/material.rs#L39) → [`raw_material_assignment_diagnostics`:6](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignment_diagnostics.rs#L6) · `authorize_any_capability`, `require_material_item_group_scope`, `require_material_warehouse_scope`, `AdminAccess`, `ProductionMapManage`, `RawMaterialAssign`
- **V2** [`_handleQrScan`:377](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sequence/sequence_assignment_sheet.dart#L377) → [`adminRawMaterialAssignmentDiagnostics`:216](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L216) · [`_lookupScannedBarcode`:286](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/assignment_loading_and_scanning.dart#L286) → [`adminRawMaterialAssignmentDiagnostics`:216](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L216)
- **Qoidalar** [BR-STOCK-016](../rules/stock.md#br-stock-016) · [BR-MATERIAL-003](../rules/material.md#br-material-003)
