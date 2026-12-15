# HTTP · API-385 – API-408

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-385

`GET /v1/mobile/qolip/shared-sets` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::shared_sets`:301](../../../src/http/router/mobile/core.rs#L301) → [`shared_sets`:34](../../../src/http/handlers/qolip/shared_sets.rs#L34) · `authenticated_principal`
- **V2** [`reuseSelectedQolipSet`:61](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_management_dialogs.dart#L61) → [`qolipResolveSet`:283](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart#L283) · [`reuseQolipSetInput`:108](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_management_dialogs.dart#L108) → [`qolipResolveSet`:283](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart#L283) · [`_loadAttachedQolips`:1118](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1118) → [`qolipProductMolds`:361](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart#L361) · [`_load`:34](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sequence/sequence_qolip_sheet.dart#L34) → [`qolipProductMolds`:361](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart#L361)
- **Qoidalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)

## API-386

`POST /v1/mobile/qolip/shared-sets` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::shared_sets`:301](../../../src/http/router/mobile/core.rs#L301) → [`shared_sets`:34](../../../src/http/handlers/qolip/shared_sets.rs#L34) · `authenticated_principal`
- **V2** [`reuseSelectedQolipSet`:58](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_management_dialogs.dart#L58) → [`qolipReuseSet`:325](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart#L325)
- **Qoidalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)

## API-387

`GET /v1/mobile/qolip/storage/revision` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::storage_revision`:328](../../../src/http/router/mobile/core.rs#L328) → [`storage_revision`:10](../../../src/http/handlers/qolip/paddons.rs#L10) · `authenticated_principal`
- **V2** [`initState`:75](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_set_suggestions.dart#L75) → [`addListener`:37](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart#L37) → [`_start`:66](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart#L66) → [`_watch`:85](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart#L85) → [`_waitQolipStorageRevision`:112](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart#L112) · [`initState`:103](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_products_screen.dart#L103) → [`retain`:48](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart#L48) → [`_start`:66](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart#L66) → [`_watch`:85](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart#L85) → [`_waitQolipStorageRevision`:112](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart#L112)
- **Qoidalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## API-388

`GET /v1/mobile/qolip/workers` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::workers`:353](../../../src/http/router/mobile/core.rs#L353) → [`workers`:472](../../../src/http/handlers/qolip_parts/part_01.rs#L472) · `authenticated_principal`
- **V2** [`_showQolipWorkerPicker`:74](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen_widgets_part_04.dart#L74) → [`qolipWorkers`:447](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L447)
- **Qoidalar** [BR-QOLIP-004](../rules/qolip.md#br-qolip-004)

## API-389

`GET /v1/mobile/raw-material-paddons` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::raw_material_paddons`:24](../../../src/http/router/mobile/core.rs#L24) → [`raw_material_paddons`:112](../../../src/http/handlers/preparation/paddons.rs#L112)
- **V2** [`_findExistingPaddon`:275](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_paddon_picker.dart#L275) → [`materialPaddons`:41](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L41) · [`request`:429](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L429) → [`materialPaddons`:41](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L41)
- **Qoidalar** [BR-PADDON-012](../rules/paddon.md#br-paddon-012)

## API-390

`POST /v1/mobile/raw-material-paddons` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::receive_raw_material_paddon`:24](../../../src/http/router/mobile/core.rs#L24) → [`receive_raw_material_paddon`:133](../../../src/http/handlers/preparation/paddons.rs#L133)
- **V2** [`_submit`:224](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_receipt_dialog.dart#L224) → [`receiveMaterialPaddon`:85](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L85) (yig‘ma)
- **Qoidalar** [BR-PADDON-012](../rules/paddon.md#br-paddon-012)

## API-391

`GET /v1/mobile/raw-material-paddons/issues` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::raw_material_paddon_issues`:32](../../../src/http/router/mobile/core.rs#L32) → [`raw_material_paddon_issues`:201](../../../src/http/handlers/preparation/paddons.rs#L201)
- **V2** [`_MaterialPaddonIssueHistoryState`:420](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_details_sheet.dart#L420) → [`materialPaddonIssues`:399](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L399) · [`build`:443](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_details_sheet.dart#L443) → [`materialPaddonIssues`:399](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L399)
- **Qoidalar** [BR-PADDON-014](../rules/paddon.md#br-paddon-014)

## API-392

`POST /v1/mobile/raw-material-paddons/issues` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::issue_raw_material_paddon`:32](../../../src/http/router/mobile/core.rs#L32) → [`issue_raw_material_paddon`:217](../../../src/http/handlers/preparation/paddons.rs#L217) · `InventoryMovementManage`
- **V2** [`_save`:177](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_issue_dialog.dart#L177) → [`issueMaterialPaddon`:304](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L304) · [`_MaterialPaddonIssueHistoryState`:420](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_details_sheet.dart#L420) → [`materialPaddonIssues`:399](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L399) · [`build`:443](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_details_sheet.dart#L443) → [`materialPaddonIssues`:399](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L399)
- **Qoidalar** [BR-PADDON-014](../rules/paddon.md#br-paddon-014)

## API-393

`POST /v1/mobile/raw-material-paddons/issues/print` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::track_paddon_print`:37](../../../src/http/router/mobile/core.rs#L37) → [`track_paddon_print`:258](../../../src/http/handlers/preparation/paddons.rs#L258)
- **V2** [`_confirm`:570](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_details_sheet.dart#L570) → [`trackPaddonLabel`:372](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L372) · [`_print`:599](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_details_sheet.dart#L599) → [`trackPaddonLabel`:372](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L372)
- **Qoidalar** [BR-PADDON-015](../rules/paddon.md#br-paddon-015)

## API-394

`POST /v1/mobile/raw-material-paddons/roll-attach` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::attach_inventory_rolls`:30](../../../src/http/router/mobile/core.rs#L30) → [`attach_inventory_rolls`:97](../../../src/http/handlers/preparation/paddons.rs#L97)
- **V2** [`_save`:370](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_paddon_picker.dart#L370) → [`attachInventoryRollsToPaddon`:172](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L172)
- **Qoidalar** [BR-PADDON-013](../rules/paddon.md#br-paddon-013)

## API-395

`PATCH /v1/mobile/raw-material-paddons/roll-notes` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::save_inventory_roll_notes`:31](../../../src/http/router/mobile/core.rs#L31) → [`save_inventory_roll_notes`:75](../../../src/http/handlers/preparation/paddons.rs#L75)
- **V2** [`_editProductionBatchNotes`:208](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_notes.dart#L208) → [`savePreparationBatchNotes`:190](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L190) → [`_savePreparationOutputNotes`:260](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L260) · [`_editRollNotes`:81](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_notes.dart#L81) → [`savePreparationRollNotes`:198](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L198) → [`_savePreparationOutputNotes`:260](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L260)
- **Qoidalar** [BR-HISTORY-007](../rules/history.md#br-history-007)

## API-396

`POST /v1/mobile/raw-material-paddons/roll-options` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::inventory_paddon_options`:29](../../../src/http/router/mobile/core.rs#L29) → [`inventory_paddon_options`:87](../../../src/http/handlers/preparation/paddons.rs#L87)
- **V2** [`_load`:201](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_paddon_picker.dart#L201) → [`inventoryPaddonOptions`:152](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L152) · [`_findExistingPaddon`:272](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_paddon_picker.dart#L272) → [`inventoryPaddonOptions`:152](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L152)
- **Qoidalar** [BR-PADDON-013](../rules/paddon.md#br-paddon-013)

## API-397

`POST /v1/mobile/raw-material-split/issues` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::raw_material_split::report_issue`:23](../../../src/http/router/mobile/core.rs#L23) → [`report_issue`:131](../../../src/http/handlers/raw_material_split.rs#L131) · `authorize`
- **V2** [`_saveIssue`:352](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L352) → [`rawSplitReportIssue`:65](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L65)
- **Qoidalar** [BR-SPLIT-004](../rules/split.md#br-split-004)

## API-398

`POST /v1/mobile/raw-material-split/print` · B R I S **× × ✓ ×**

- **ERP** [`POST · crate::http::handlers::raw_material_split::print`:22](../../../src/http/router/mobile/core.rs#L22) → [`print`:145](../../../src/http/handlers/raw_material_split.rs#L145) · `authorize`
- **V2** [`_reprint`:89](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_history_screen.dart#L89) → [`rawSplitPrint`:193](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L193) · [`_print`:425](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L425) → [`rawSplitPrint`:193](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L193)
- **Qoidalar** [BR-SPLIT-006](../rules/split.md#br-split-006)

## API-399

`GET /v1/mobile/raw-material-split/snapshot` · B R I S **× × ✓ ×**

- **ERP** [`GET · crate::http::handlers::raw_material_split::snapshot`:19](../../../src/http/router/mobile/core.rs#L19) → [`snapshot`:59](../../../src/http/handlers/raw_material_split.rs#L59) · `authorize`
- **V2** [`_reload`:49](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_history_screen.dart#L49) → [`rawSplitSnapshot`:118](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L118) (yig‘ma) · [`_reload`:125](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L125) → [`rawSplitSnapshot`:118](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L118) (yig‘ma)
- **Qoidalar** [BR-SPLIT-001](../rules/split.md#br-split-001)

## API-400

`GET /v1/mobile/raw-material-split/source` · B R I S **× × ✓ ×**

- **ERP** [`GET · crate::http::handlers::raw_material_split::source`:20](../../../src/http/router/mobile/core.rs#L20) → [`source`:76](../../../src/http/handlers/raw_material_split.rs#L76) · `authorize`
- **V2** [`_sourceLookup`:158](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L158) → [`rawSplitSource`:121](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L121) (yig‘ma)
- **Qoidalar** [BR-SPLIT-001](../rules/split.md#br-split-001) · [BR-SPLIT-003](../rules/split.md#br-split-003)

## API-401

`POST /v1/mobile/raw-material-split/split` · B R I S **× × ✓ ×**

- **ERP** [`POST · crate::http::handlers::raw_material_split::split`:21](../../../src/http/router/mobile/core.rs#L21) → [`split`:104](../../../src/http/handlers/raw_material_split.rs#L104) · `authorize`
- **V2** [`_save`:289](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L289) → [`rawSplitSave`:153](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L153)
- **Qoidalar** [BR-SPLIT-002](../rules/split.md#br-split-002) · [BR-SPLIT-003](../rules/split.md#br-split-003) · [BR-SPLIT-004](../rules/split.md#br-split-004) · [BR-SPLIT-005](../rules/split.md#br-split-005)

## API-402

`DELETE /v1/mobile/returned-paint/images` · B R I S **✓ × × ×**

- **ERP** [`ANY · returned_paint::images`:180](../../../src/http/router/mobile/core.rs#L180) → [`images`:103](../../../src/http/handlers/returned_paint.rs#L103) · `authorize`, `require_capability`, `ReturnedPaintRequestCreate`
- **V2** [`_pickImage`:314](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/widgets/returned_paint_sheet__ReturnedPaintSheetState_methods_01.dart#L314) → [`deleteReturnedPaintImage`:143](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L143) · [`_removeImage`:338](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/widgets/returned_paint_sheet__ReturnedPaintSheetState_methods_01.dart#L338) → [`deleteReturnedPaintImage`:143](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L143)
- **Qoidalar** [BR-PAINT-003](../rules/paint.md#br-paint-003)

## API-403

`POST /v1/mobile/returned-paint/images` · B R I S **✓ × × ×**

- **ERP** [`ANY · returned_paint::images`:180](../../../src/http/router/mobile/core.rs#L180) → [`images`:103](../../../src/http/handlers/returned_paint.rs#L103) · `authorize`, `require_capability`, `ReturnedPaintRequestCreate`
- **V2** [`_pickImage`:304](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/widgets/returned_paint_sheet__ReturnedPaintSheetState_methods_01.dart#L304) → [`uploadReturnedPaintImage`:99](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L99)
- **Qoidalar** [BR-PAINT-003](../rules/paint.md#br-paint-003)

## API-404

`GET /v1/mobile/returned-paint/images/view` · B R I S **✓ × × ×**

- **ERP** [`ANY · returned_paint::image_view`:184](../../../src/http/router/mobile/core.rs#L184) → [`image_view`:164](../../../src/http/handlers/returned_paint.rs#L164) · `authorize`, `ReturnedPaintRequestRead`
- **V2** [`_download`:277](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/widgets/returned_paint_sheet_helpers_part_01.dart#L277) → [`downloadReturnedPaintImage`:224](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L224) (javobdagi URL)
- **Qoidalar** [BR-PAINT-003](../rules/paint.md#br-paint-003)

## API-405

`GET /v1/mobile/returned-paint/requests` · B R I S **✓ × × ×**

- **ERP** [`ANY · returned_paint::requests`:172](../../../src/http/router/mobile/core.rs#L172) → [`requests`:38](../../../src/http/handlers/returned_paint.rs#L38) · `authorize`, `require_capability`, `ReturnedPaintRequestCreate`, `ReturnedPaintRequestRead`
- **V2** [`_load`:35](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/boyoqchi_astatka_screen.dart#L35) → [`boyoqchiReturnedPaintRequests`:265](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L265) · [`_load`:31](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/boyoqchi_home_screen_widgets_part_01.dart#L31) → [`boyoqchiReturnedPaintRequests`:265](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L265)
- **Qoidalar** [BR-PAINT-004](../rules/paint.md#br-paint-004)

## API-406

`POST /v1/mobile/returned-paint/requests` · B R I S **✓ × × ×**

- **ERP** [`ANY · returned_paint::requests`:172](../../../src/http/router/mobile/core.rs#L172) → [`requests`:38](../../../src/http/handlers/returned_paint.rs#L38) · `authorize`, `require_capability`, `ReturnedPaintRequestCreate`, `ReturnedPaintRequestRead`
- **V2** [`submitReturnedPaint`:49](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L49)
- **Qoidalar** [BR-PAINT-001](../rules/paint.md#br-paint-001) · [BR-PAINT-002](../rules/paint.md#br-paint-002)

## API-407

`POST /v1/mobile/returned-paint/requests/complete` · B R I S **✓ × × ×**

- **ERP** [`ANY · returned_paint::complete_request`:176](../../../src/http/router/mobile/core.rs#L176) → [`complete_request`:80](../../../src/http/handlers/returned_paint.rs#L80) · `authorize`, `require_capability`, `ReturnedPaintRequestRead`
- **V2** [`_openReturnedPaintInput`:67](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/boyoqchi_astatka_screen.dart#L67) → [`completeReturnedPaint`:193](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L193)
- **Qoidalar** [BR-PAINT-002](../rules/paint.md#br-paint-002) · [BR-PAINT-004](../rules/paint.md#br-paint-004)

## API-408

`GET /v1/mobile/rezka-master/order-settings` · B R I S **× ✓ × ×**

- **ERP** [`GET · rezka_master::read_order_settings`:21](../../../src/http/router/mobile/rezka_master.rs#L21) → [`read_order_settings`:65](../../../src/http/handlers/admin/rezka_master.rs#L65) · `authorize_master`, `require_order_scope`
- **V2** [`_openSettings`:151](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_orders_page.dart#L151) → [`rezkaMasterOrderSettings`:74](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L74)
- **Qoidalar** [BR-MACHINE-003](../rules/machine.md#br-machine-003)
