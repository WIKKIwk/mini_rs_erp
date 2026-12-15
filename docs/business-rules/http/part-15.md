# HTTP · API-337 – API-360

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-337

`GET /v1/mobile/qolip/archive/paddons/information` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::archive_paddon_information`:313](../../../src/http/router/mobile/core.rs#L313) → [`archive_paddon_information`:154](../../../src/http/handlers/qolip/product_information.rs#L154) · `authorize_paddon`
- **V2** [`_load`:124](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_information_sheet.dart#L124) → [`qolipInformation`:73](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L73) (yig‘ma)
- **Qoidalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## API-338

`PUT /v1/mobile/qolip/archive/paddons/information` · B R I S **× × × ×**

- **ERP** [`PUT · qolip::save_archive_paddon_information`:313](../../../src/http/router/mobile/core.rs#L313) → [`save_archive_paddon_information`:164](../../../src/http/handlers/qolip/product_information.rs#L164) · `authorize_paddon`
- **V2** [`_save`:180](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_information_sheet.dart#L180) → [`qolipSaveInformation`:83](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L83) (yig‘ma)
- **Qoidalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## API-339

`GET /v1/mobile/qolip/archive/paddons/information/attachment` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::archive_paddon_attachment`:319](../../../src/http/router/mobile/core.rs#L319) → [`archive_paddon_attachment`:181](../../../src/http/handlers/qolip/product_information.rs#L181) · `authorize_paddon`
- **V2** [`_download`:203](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_information_sheet.dart#L203) → [`qolipDownloadInformationAttachment`:112](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L112) (yig‘ma)
- **Qoidalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## API-340

`DELETE /v1/mobile/qolip/blocks` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::blocks`:284](../../../src/http/router/mobile/core.rs#L284) → [`blocks`:2](../../../src/http/handlers/qolip_parts/part_01.rs#L2) · `authenticated_principal`
- **V2** [`_deleteBlock`:171](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_blocks_screen.dart#L171) → [`qolipDeleteBlock`:219](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L219)
- **Qoidalar** [BR-QOLIP-006](../rules/qolip.md#br-qolip-006)

## API-341

`GET /v1/mobile/qolip/blocks` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::blocks`:284](../../../src/http/router/mobile/core.rs#L284) → [`blocks`:2](../../../src/http/handlers/qolip_parts/part_01.rs#L2) · `authenticated_principal`
- **V2** [`initState`:34](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_blocks_screen.dart#L34) → [`qolipBlocksData`:21](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L21) · [`_reload`:45](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_blocks_screen.dart#L45) → [`qolipBlocksData`:21](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L21)
- **Qoidalar** [BR-QOLIP-006](../rules/qolip.md#br-qolip-006)

## API-342

`POST /v1/mobile/qolip/blocks` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::blocks`:284](../../../src/http/router/mobile/core.rs#L284) → [`blocks`:2](../../../src/http/handlers/qolip_parts/part_01.rs#L2) · `authenticated_principal`
- **V2** [`_save`:114](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen_helpers_part_05.dart#L114) → [`qolipCreateBlock`:83](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L83)
- **Qoidalar** [BR-QOLIP-006](../rules/qolip.md#br-qolip-006)

## API-343

`PUT /v1/mobile/qolip/blocks` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::blocks`:284](../../../src/http/router/mobile/core.rs#L284) → [`blocks`:2](../../../src/http/handlers/qolip_parts/part_01.rs#L2) · `authenticated_principal`
- **V2** [`_editBlock`:134](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_blocks_screen.dart#L134) → [`qolipUpdateBlock`:188](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L188)
- **Qoidalar** [BR-QOLIP-006](../rules/qolip.md#br-qolip-006)

## API-344

`GET /v1/mobile/qolip/cell-qr` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::cell_qr`:350](../../../src/http/router/mobile/core.rs#L350) → [`cell_qr`:83](../../../src/http/handlers/qolip_print_scan.rs#L83) · `authenticated_principal`
- **V2** [`_handleDetect`:132](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_cell_qr_scan_screen_widgets_part_01.dart#L132) → [`qolipCellQrLookup`:284](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L284) · [`_scanQolipQr`:251](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipAttachSheetState_methods_06.dart#L251) → [`qolipScanQr`:309](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L309) → [`qolipCellQrLookup`:284](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L284)
- **Qoidalar** [BR-QOLIP-007](../rules/qolip.md#br-qolip-007)

## API-345

`POST /v1/mobile/qolip/cell-qr/print` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::cell_qr_print`:351](../../../src/http/router/mobile/core.rs#L351) → [`cell_qr_print`:126](../../../src/http/handlers/qolip_print_scan.rs#L126) · `authenticated_principal`
- **V2** [`_printCellQr`:342](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_01.dart#L342) → [`qolipPrintCellQr`:129](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L129)
- **Qoidalar** [BR-QOLIP-007](../rules/qolip.md#br-qolip-007)

## API-346

`GET /v1/mobile/qolip/checkouts` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::checkouts`:354](../../../src/http/router/mobile/core.rs#L354) → [`checkouts`:10](../../../src/http/handlers/qolip_parts/part_02.rs#L10) · `authenticated_principal`
- **V2** [`_loadDebts`:59](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_checkouts_screen_models_part_01.dart#L59) → [`qolipCheckouts`:124](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L124) · [`build`:58](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/widgets/qolip_navigation_drawer.dart#L58) → [`qolipCheckouts`:124](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L124)
- **Qoidalar** [BR-QOLIP-004](../rules/qolip.md#br-qolip-004)

## API-347

`POST /v1/mobile/qolip/checkouts` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::checkouts`:354](../../../src/http/router/mobile/core.rs#L354) → [`checkouts`:10](../../../src/http/handlers/qolip_parts/part_02.rs#L10) · `authenticated_principal`
- **V2** [`_issueSelectedQolips`:45](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_03.dart#L45) → [`qolipIssueCheckout`:74](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L74) · [`_submit`:170](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen_widgets_part_04.dart#L170) → [`qolipIssueCheckout`:74](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L74)
- **Qoidalar** [BR-QOLIP-004](../rules/qolip.md#br-qolip-004)

## API-348

`POST /v1/mobile/qolip/checkouts/return` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::checkout_return`:359](../../../src/http/router/mobile/core.rs#L359) → [`checkout_return`:148](../../../src/http/handlers/qolip_parts/part_02.rs#L148) · `authenticated_principal`
- **V2** [`submit`:15](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_checkout_return.dart#L15) → [`qolipReturnCheckout`:287](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L287)
- **Qoidalar** [BR-QOLIP-005](../rules/qolip.md#br-qolip-005)

## API-349

`GET /v1/mobile/qolip/checkouts/return-preview` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::checkout_return_preview`:355](../../../src/http/router/mobile/core.rs#L355) → [`checkout_return_preview`:118](../../../src/http/handlers/qolip_parts/part_02.rs#L118) · `authenticated_principal`
- **V2** [`_load`:41](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_return_preview_sheet.dart#L41) → [`qolipCheckoutReturnPreview`:164](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L164)
- **Qoidalar** [BR-QOLIP-005](../rules/qolip.md#br-qolip-005)

## API-350

`POST /v1/mobile/qolip/code-qr/print` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::code_qr_print`:352](../../../src/http/router/mobile/core.rs#L352) → [`code_qr_print`:195](../../../src/http/handlers/qolip_print_scan.rs#L195) · `authenticated_principal`
- **V2** [`_printTrainingQolipLabel`:259](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_03.dart#L259) → [`qolipPrintCodeQr`:202](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L202) · [`_reprintAttachedQolipCodeQr`:1483](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/detail_material_widgets.dart#L1483) → [`qolipPrintCodeQr`:202](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L202)
- **Qoidalar** [BR-QOLIP-007](../rules/qolip.md#br-qolip-007)

## API-351

`GET /v1/mobile/qolip/locations` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::locations`:343](../../../src/http/router/mobile/core.rs#L343) → [`locations`:407](../../../src/http/handlers/qolip_parts/part_01.rs#L407) · `authenticated_principal`
- **V2** [`_reload`:338](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipBlockGrid_resplit_class__QolipBlockGrid_resplit2_static_methods_01.dart#L338) → [`qolipLocations`:14](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L14) · [`_loadLocations`:187](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_01.dart#L187) → [`qolipLocations`:14](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L14)
- **Qoidalar** [BR-QOLIP-006](../rules/qolip.md#br-qolip-006)

## API-352

`POST /v1/mobile/qolip/locations` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::locations`:343](../../../src/http/router/mobile/core.rs#L343) → [`locations`:407](../../../src/http/handlers/qolip_parts/part_01.rs#L407) · `authenticated_principal`
- **V2** [`_saveCellProducts`:26](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipAttachSheetState_methods_07.dart#L26) → [`qolipSaveLocation`:111](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L111) · [`_placeScannedQolip`:208](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_04.dart#L208) → [`qolipSaveLocation`:111](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L111)
- **Qoidalar** [BR-QOLIP-006](../rules/qolip.md#br-qolip-006)

## API-353

`POST /v1/mobile/qolip/locations/move` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::location_move`:344](../../../src/http/router/mobile/core.rs#L344) → [`location_move`:187](../../../src/http/handlers/qolip_parts/part_02.rs#L187) · `authenticated_principal`
- **V2** [`_moveQolipToCell`:19](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_02.dart#L19) → [`qolipMoveLocation`:411](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L411) · [`_transfer`:182](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_location_transfer_screen__QolipLocationTransferScreenState_methods_01.dart#L182) → [`qolipMoveLocation`:411](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L411)
- **Qoidalar** [BR-QOLIP-006](../rules/qolip.md#br-qolip-006)

## API-354

`POST /v1/mobile/qolip/locations/move-batch` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::location_move_batch`:345](../../../src/http/router/mobile/core.rs#L345) → [`location_move_batch`:240](../../../src/http/handlers/qolip_parts/part_02.rs#L240) · `authenticated_principal`
- **V2** [`_moveQolips`:187](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_02.dart#L187) → [`qolipMoveLocations`:56](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L56)
- **Qoidalar** [BR-QOLIP-006](../rules/qolip.md#br-qolip-006)

## API-355

`GET /v1/mobile/qolip/mileage` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::mileage`:333](../../../src/http/router/mobile/core.rs#L333) → [`mileage`:9](../../../src/http/handlers/qolip/mileage.rs#L9) · `authenticated_principal`
- **V2** [`showQolipCodeDetailsSheet`:43](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_code_details_sheet.dart#L43) → [`qolipMileage`:396](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L396) · [`initState`:43](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_mileage_sheet.dart#L43) → [`qolipMileage`:396](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L396)
- **Qoidalar** [BR-QOLIP-014](../rules/qolip.md#br-qolip-014)

## API-356

`POST /v1/mobile/qolip/order-products` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::order_products`:299](../../../src/http/router/mobile/core.rs#L299) → [`order_products`:8](../../../src/http/handlers/qolip/order_products.rs#L8) · `authenticated_principal`, `RawMaterialAssign`
- **V2** [`_loadAttachedQolips`:1114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1114) → [`qolipOrderProducts`:12](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_order_products.dart#L12) · [`_load`:171](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/qolip_tasks.dart#L171) → [`qolipOrderProducts`:12](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_order_products.dart#L12)
- **Qoidalar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008)

## API-357

`GET /v1/mobile/qolip/paddons` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::paddons`:302](../../../src/http/router/mobile/core.rs#L302) → [`paddons`:67](../../../src/http/handlers/qolip/paddons.rs#L67)
- **V2** [`_load`:395](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_screen.dart#L395) → [`qolipPaddons`:195](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L195) (yig‘ma) · [`build`:612](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_screen.dart#L612) → [`qolipPaddons`:195](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L195) (yig‘ma)
- **Qoidalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## API-358

`POST /v1/mobile/qolip/paddons/action` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::paddon_action`:325](../../../src/http/router/mobile/core.rs#L325) → [`paddon_action`:128](../../../src/http/handlers/qolip/paddons.rs#L128)
- **V2** [`_act`:172](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_detail.dart#L172) → [`qolipPaddonAction`:272](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L272) (yig‘ma) · [`_restore`:578](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_detail.dart#L578) → [`qolipPaddonAction`:272](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L272) (yig‘ma)
- **Qoidalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## API-359

`GET /v1/mobile/qolip/paddons/detail` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::paddon_detail`:323](../../../src/http/router/mobile/core.rs#L323) → [`paddon_detail`:75](../../../src/http/handlers/qolip/paddons.rs#L75)
- **V2** [`_deletePaddon`:63](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_paddon_actions.dart#L63) → [`qolipPaddonDetail`:211](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L211) (yig‘ma) · [`_load`:61](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_detail.dart#L61) → [`qolipPaddonDetail`:211](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L211) (yig‘ma)
- **Qoidalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## API-360

`GET /v1/mobile/qolip/paddons/information` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::paddon_information`:303](../../../src/http/router/mobile/core.rs#L303) → [`paddon_information`:117](../../../src/http/handlers/qolip/product_information.rs#L117) · `authorize_paddon`
- **V2** [`_load`:124](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_information_sheet.dart#L124) → [`qolipInformation`:73](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L73) (yig‘ma)
- **Qoidalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)
