# HTTP · API-121 – API-144

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-121

`POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_items_add`:274](../../../src/http/router/mobile/admin_route_parts/production.rs#L274) → [`production_map_paddon_items_add`:120](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L120) · `authorize_any_capability`, `require_paddon_visible`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_addSelectedWips`:93](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_item_actions.dart#L93) → [`adminPaddonAddWips`:549](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L549) → [`_changePaddonWips`:589](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L589) (yig‘ma) · [`_removeSelectedWips`:193](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_item_actions.dart#L193) → [`adminPaddonRemoveWips`:580](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L580) → [`_changePaddonWips`:589](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L589) (yig‘ma)
- **Qoidalar** [BR-PADDON-004](../rules/paddon.md#br-paddon-004)

## API-122

`POST /v1/mobile/admin/production-maps/paddons/items/remove` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_item_remove`:278](../../../src/http/router/mobile/admin_route_parts/production.rs#L278) → [`production_map_paddon_item_remove`:155](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L155) · `authorize_any_capability`, `require_paddon_visible`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_removeWip`:147](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_item_actions.dart#L147) → [`adminPaddonRemoveWip`:558](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L558)
- **Qoidalar** [BR-PADDON-004](../rules/paddon.md#br-paddon-004)

## API-123

`POST /v1/mobile/admin/production-maps/paddons/items/remove-batch` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_items_remove`:282](../../../src/http/router/mobile/admin_route_parts/production.rs#L282) → [`production_map_paddon_items_remove`:203](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L203) · `authorize_any_capability`, `require_paddon_visible`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_addSelectedWips`:93](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_item_actions.dart#L93) → [`adminPaddonAddWips`:549](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L549) → [`_changePaddonWips`:589](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L589) (yig‘ma) · [`_removeSelectedWips`:193](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_item_actions.dart#L193) → [`adminPaddonRemoveWips`:580](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L580) → [`_changePaddonWips`:589](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L589) (yig‘ma)
- **Qoidalar** [BR-PADDON-004](../rules/paddon.md#br-paddon-004)

## API-124

`POST /v1/mobile/admin/production-maps/paddons/items/transfer` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_items_transfer`:257](../../../src/http/router/mobile/admin_route_parts/production.rs#L257) → [`production_map_paddon_items_transfer`:4](../../../src/http/handlers/admin/production_maps/paddon_transfer.rs#L4) · `authorize_any_capability`, `require_paddon_visible`, `AdminAccess`, `ApparatusQueueManage`
- **V2** [`_move`:181](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/transfer/paddon_transfer_actions.dart#L181) → [`transferPaddonItems`:27](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddon_transfer.dart#L27)
- **Qoidalar** [BR-PADDON-005](../rules/paddon.md#br-paddon-005)

## API-125

`GET /v1/mobile/admin/production-maps/paddons/management-settings` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_management_settings`:255](../../../src/http/router/mobile/admin_route_parts/production.rs#L255) → [`production_map_paddon_management_settings`:10](../../../src/http/handlers/admin/production_maps/paddon_management.rs#L10) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`, `ApparatusQueueManage`, `RezkaMasterAccess`
- **V2** [`initState`:39](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_additional_settings_screen.dart#L39) → [`paddonManagementSettings`:191](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L191) · [`_refresh`:44](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_additional_settings_screen.dart#L44) → [`paddonManagementSettings`:191](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L191)
- **Qoidalar** [BR-PADDON-002](../rules/paddon.md#br-paddon-002)

## API-126

`PUT /v1/mobile/admin/production-maps/paddons/management-settings` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_management_settings`:255](../../../src/http/router/mobile/admin_route_parts/production.rs#L255) → [`production_map_paddon_management_settings`:10](../../../src/http/handlers/admin/production_maps/paddon_management.rs#L10) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`, `ApparatusQueueManage`, `RezkaMasterAccess`
- **V2** [`_saveSettings`:86](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_additional_settings_screen.dart#L86) → [`updatePaddonManagementSettings`:209](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L209)
- **Qoidalar** [BR-PADDON-002](../rules/paddon.md#br-paddon-002)

## API-127

`POST /v1/mobile/admin/production-maps/paddons/qr/confirm` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_map_paddon_print_confirm`:253](../../../src/http/router/mobile/admin_route_parts/production.rs#L253) → [`production_map_paddon_print_confirm`:105](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L105) · `authorize_any_capability`, `require_paddon_visible`, `ApparatusQueueManage`
- **V2** [`_printPaddonQr`:66](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_print_workflow.dart#L66) → [`confirmPaddonPrint`:250](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L250)
- **Qoidalar** [BR-PADDON-006](../rules/paddon.md#br-paddon-006)

## API-128

`POST /v1/mobile/admin/production-maps/paddons/qr/print` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_qr_print`:258](../../../src/http/router/mobile/admin_route_parts/production.rs#L258) → [`production_map_paddon_qr_print`:252](../../../src/http/handlers/admin/production_maps/paddons.rs#L252) · `ApparatusQueueManage`
- **V2** [`_printPaddonQr`:41](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_print_workflow.dart#L41) → [`adminPaddonPrintQr`:421](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L421)
- **Qoidalar** [BR-PADDON-006](../rules/paddon.md#br-paddon-006)

## API-129

`GET /v1/mobile/admin/production-maps/paddons/qr/report` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_paddon_qr_report`:249](../../../src/http/router/mobile/admin_route_parts/production.rs#L249) → [`production_map_paddon_qr_report`:212](../../../src/http/handlers/admin/production_maps/paddons.rs#L212) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`_reload`:61](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/transfer/paddon_transfer_actions.dart#L61) → [`adminPaddonQrReport`:396](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L396) (yig‘ma) · [`_reload`:63](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/transfer/paddon_transfer_actions.dart#L63) → [`adminPaddonQrReport`:396](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L396) (yig‘ma)
- **Qoidalar** [BR-PADDON-001](../rules/paddon.md#br-paddon-001) · [BR-PADDON-009](../rules/paddon.md#br-paddon-009)

## API-130

`POST /v1/mobile/admin/production-maps/paddons/unlock` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_paddon_unlock`:256](../../../src/http/router/mobile/admin_route_parts/production.rs#L256) → [`production_map_paddon_unlock`:44](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L44) · `authorize_any_capability`, `require_paddon_visible`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_unlockPaddon`:19](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_print_workflow.dart#L19) → [`unlockPaddon`:171](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L171)
- **Qoidalar** [BR-PADDON-008](../rules/paddon.md#br-paddon-008)

## API-131

`POST /v1/mobile/admin/production-maps/print-preflight` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_print_preflight`:181](../../../src/http/router/mobile/admin_route_parts/production.rs#L181) → [`production_map_print_preflight`:21](../../../src/http/handlers/admin/production_maps/print_preflight.rs#L21) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_runPrintPreflight`:1653](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1653) → [`adminPrintPreflight`:103](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_print_preflight.dart#L103) · [`_confirmPrintPreflightReopen`:120](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/print_preflight_reopen.dart#L120) → [`adminPrintPreflight`:103](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_print_preflight.dart#L103)
- **Qoidalar** [BR-RUN-002](../rules/run.md#br-run-002) · [BR-RUN-003](../rules/run.md#br-run-003)

## API-132

`POST /v1/mobile/admin/production-maps/progress-qr/correct` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_map_progress_batch_correct`:225](../../../src/http/router/mobile/admin_route_parts/production.rs#L225) → [`production_map_progress_batch_correct`:405](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L405) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`_editWip`:371](../../../../accord_mobile_v2/lib/src/features/shared/presentation/worker_daily_work_screen_state.dart#L371) → [`adminProgressBatchCorrect`:372](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L372)
- **Qoidalar** [BR-QR-003](../rules/qr.md#br-qr-003) · [BR-QOLIP-014](../rules/qolip.md#br-qolip-014)

## API-133

`GET /v1/mobile/admin/production-maps/progress-qr/history` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_progress_qr_history`:221](../../../src/http/router/mobile/admin_route_parts/production.rs#L221) → [`production_map_progress_qr_history`:315](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L315) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`_load`:230](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_history_sheet.dart#L230) → [`adminProgressQrHistory`:238](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L238) · [`_loadHistory`:130](../../../../accord_mobile_v2/lib/src/features/shared/presentation/worker_daily_work_screen_state.dart#L130) → [`adminProgressQrHistory`:238](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L238)
- **Qoidalar** [BR-HISTORY-001](../rules/history.md#br-history-001)

## API-134

`POST /v1/mobile/admin/production-maps/progress-qr/lookup` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_progress_qr_lookup`:217](../../../src/http/router/mobile/admin_route_parts/production.rs#L217) → [`production_map_progress_qr_lookup`:24](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L24) · `authorize_any_capability`, `require_order_scope`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueManage`
- **V2** [`_stageScannedQr`:90](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_qr_addition.dart#L90) → [`adminProgressQrLookup`:69](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L69) · [`_fetchInputProgressBatches`:3762](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3762) → [`adminProgressQrLookup`:69](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L69)
- **Qoidalar** [BR-ACCESS-006](../rules/access.md#br-access-006) · [BR-WIP-001](../rules/wip.md#br-wip-001) · [BR-QR-001](../rules/qr.md#br-qr-001)

## API-135

`POST /v1/mobile/admin/production-maps/progress-qr/report` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_map_progress_qr_report`:229](../../../src/http/router/mobile/admin_route_parts/production.rs#L229) → [`production_map_progress_qr_report`:219](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L219) · `authorize_any_capability`, `require_order_scope`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `ApparatusQueueManage`
- **V2** [`lookupProgressQr`:16](../../../../accord_mobile_v2/lib/src/features/production/data/progress_qr_lookup.dart#L16) → [`adminProgressQrReport`:542](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L542)
- **Qoidalar** [BR-QR-002](../rules/qr.md#br-qr-002)

## API-136

`POST /v1/mobile/admin/production-maps/progress-qr/reprint` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_progress_qr_reprint`:233](../../../src/http/router/mobile/admin_route_parts/production.rs#L233) → [`production_map_progress_qr_reprint`:1](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L1) · `authorize_any_capability_or_werka`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueRead`, `ApparatusQueueManage`, `WerkaAccess`
- **V2** [`reprintWipQr`:12](../../../../accord_mobile_v2/lib/src/features/production/data/wip_qr_reprint.dart#L12) → [`adminProgressQrReprint`:469](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L469) · [`_performRezkaFramePrint`:691](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_frame_print.dart#L691) → [`adminProgressQrReprint`:469](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L469)
- **Qoidalar** [BR-QR-004](../rules/qr.md#br-qr-004)

## API-137

`GET /v1/mobile/admin/production-maps/qolip-start-settings` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_maps::production_map_qolip_start_settings`:3](../../../src/http/router/mobile/admin_route_parts/production.rs#L3) → [`production_map_qolip_start_settings`:10](../../../src/http/handlers/admin/production_maps/qolip_start.rs#L10) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapRead`
- **V2** [`build`:16](../../../../accord_mobile_v2/lib/src/features/admin/presentation/widgets/admin_qolip_start_settings_card.dart#L16) → [`qolipStartSettings`:108](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_qolip_start_settings.dart#L108)
- **Qoidalar** [BR-QOLIP-002](../rules/qolip.md#br-qolip-002)

## API-138

`PUT /v1/mobile/admin/production-maps/qolip-start-settings` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_maps::production_map_qolip_start_settings`:3](../../../src/http/router/mobile/admin_route_parts/production.rs#L3) → [`production_map_qolip_start_settings`:10](../../../src/http/handlers/admin/production_maps/qolip_start.rs#L10) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapRead`
- **V2** [`build`:26](../../../../accord_mobile_v2/lib/src/features/admin/presentation/widgets/admin_qolip_start_settings_card.dart#L26) → [`setQolipAutomaticConfirmationEnabled`:118](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_qolip_start_settings.dart#L118)
- **Qoidalar** [BR-QOLIP-002](../rules/qolip.md#br-qolip-002)

## API-139

`POST /v1/mobile/admin/production-maps/qolip-validate` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_qolip_validate`:213](../../../src/http/router/mobile/admin_route_parts/production.rs#L213) → [`production_map_qolip_validate`:18](../../../src/http/handlers/admin/production_maps/qolip_validation.rs#L18) · `authorize_any_capability`, `require_qolips_available_for_production_map`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_loadQolipRequirements`:1400](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1400) → [`adminProductionMapQolipRequirements`:209](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_qolip_orders.dart#L209) → [`adminValidateProductionMapQolipDetails`:278](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_qolip_orders.dart#L278)
- **Qoidalar** [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) · [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) · [BR-QOLIP-003](../rules/qolip.md#br-qolip-003)

## API-140

`POST /v1/mobile/admin/production-maps/queue-action` · B R I S **✓ ✓ × ×**

- **ERP** [`ANY · admin::production_map_queue_action`:177](../../../src/http/router/mobile/admin_route_parts/production.rs#L177) → [`production_map_queue_action`:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ApparatusQueueManage`
- **V2** [`_submitAdminApparatusQueueAction`:117](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L117) → [`adminApparatusQueueActionResult`:161](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result.dart#L161) → [`_adminApparatusQueueActionResultBackend`:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77)
- **Qoidalar** [BR-ACCESS-002](../rules/access.md#br-access-002) · [BR-ACCESS-006](../rules/access.md#br-access-006) · [BR-QUEUE-002](../rules/queue.md#br-queue-002) · [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-003](../rules/run.md#br-run-003) · [BR-RUN-004](../rules/run.md#br-run-004) · [BR-RUN-005](../rules/run.md#br-run-005) · [BR-RUN-006](../rules/run.md#br-run-006) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-RUN-008](../rules/run.md#br-run-008) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-008](../rules/pause.md#br-pause-008) · [BR-CLOSE-005](../rules/close.md#br-close-005) · [BR-MAP-003](../rules/map.md#br-map-003) · [BR-WIP-001](../rules/wip.md#br-wip-001) · [BR-REZKA-002](../rules/rezka.md#br-rezka-002) · [BR-REZKA-004](../rules/rezka.md#br-rezka-004) · [BR-MATERIAL-001](../rules/material.md#br-material-001) · [BR-CALC-003](../rules/calc.md#br-calc-003) · [BR-CALC-005](../rules/calc.md#br-calc-005) · [BR-PADDON-003](../rules/paddon.md#br-paddon-003) · [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) · [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) · [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) · [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) · [BR-WASTE-005](../rules/waste.md#br-waste-005) · [BR-PAINT-001](../rules/paint.md#br-paint-001) · [BR-PAINT-002](../rules/paint.md#br-paint-002) · [BR-SYNC-006](../rules/sync.md#br-sync-006) · [BR-TRAIN-001](../rules/train.md#br-train-001) · [BR-TRAIN-004](../rules/train.md#br-train-004) · [BR-TRAIN-005](../rules/train.md#br-train-005) · [BR-CLOSE-007](../rules/close.md#br-close-007)

## API-141

`GET /v1/mobile/admin/production-maps/queue-policies` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_queue_policies`:145](../../../src/http/router/mobile/admin_route_parts/production.rs#L145) → [`production_map_queue_policies`:3](../../../src/http/handlers/admin/production_maps_parts/production_map_queue_policies.rs#L3) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`
- **V2** [`_load`:91](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_queue_policy_screen_widgets_part_01.dart#L91) → [`adminApparatusQueuePolicies`:250](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L250)
- **Qoidalar** [BR-QUEUE-003](../rules/queue.md#br-queue-003)

## API-142

`PUT /v1/mobile/admin/production-maps/queue-policies` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_queue_policies`:145](../../../src/http/router/mobile/admin_route_parts/production.rs#L145) → [`production_map_queue_policies`:3](../../../src/http/handlers/admin/production_maps_parts/production_map_queue_policies.rs#L3) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`
- **V2** [`_updatePolicy`:135](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_queue_policy_screen_widgets_part_01.dart#L135) → [`adminUpdateApparatusQueuePolicy`:291](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L291)
- **Qoidalar** [BR-QUEUE-003](../rules/queue.md#br-queue-003)

## API-143

`POST /v1/mobile/admin/production-maps/re-pause` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_map_re_pause`:11](../../../src/http/router/mobile/admin_route_parts/production.rs#L11) → [`production_map_re_pause`:11](../../../src/http/handlers/admin/production_maps/re_pause.rs#L11) · `authorize_capability`, `ApparatusQueueManage`
- **V2** [`_runWorkerRePause`:40](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/re_pause.dart#L40) → [`adminRePauseResumedWork`:53](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_re_pause.dart#L53)
- **Qoidalar** [BR-PAUSE-006](../rules/pause.md#br-pause-006)

## API-144

`POST /v1/mobile/admin/production-maps/reactivation` · B R I S **✓ ✓ × ×**

- **ERP** [`POST · admin::production_map_reactivation`:9](../../../src/http/router/mobile/admin_route_parts/production.rs#L9) → [`production_map_reactivation`:27](../../../src/http/handlers/admin/production_maps/reactivation.rs#L27) · `authorize_capability`, `require_qolips_available_for_production_map`, `ApparatusQueueManage`
- **V2** [`_showWorkerWorkReactivation`:247](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation.dart#L247) → [`adminReactivateCompletedWork`:154](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_reactivation.dart#L154) (yig‘ma)
- **Qoidalar** [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-CLOSE-003](../rules/close.md#br-close-003)
