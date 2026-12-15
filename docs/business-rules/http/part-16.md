# HTTP · API-361 – API-384

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-361

`PUT /v1/mobile/qolip/paddons/information` · B R I S **× × × ×**

- **ERP** [`PUT · qolip::save_paddon_information`:303](../../../src/http/router/mobile/core.rs#L303) → [`save_paddon_information`:127](../../../src/http/handlers/qolip/product_information.rs#L127) · `authorize_paddon`
- **V2** [`_save`:180](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_information_sheet.dart#L180) → [`qolipSaveInformation`:83](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L83) (yig‘ma)
- **Qoidalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## API-362

`GET /v1/mobile/qolip/paddons/information/attachment` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::paddon_attachment`:309](../../../src/http/router/mobile/core.rs#L309) → [`paddon_attachment`:144](../../../src/http/handlers/qolip/product_information.rs#L144) · `authorize_paddon`
- **V2** [`_download`:203](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_information_sheet.dart#L203) → [`qolipDownloadInformationAttachment`:112](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L112) (yig‘ma)
- **Qoidalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## API-363

`GET /v1/mobile/qolip/paddons/molds` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::paddon_molds`:324](../../../src/http/router/mobile/core.rs#L324) → [`paddon_molds`:83](../../../src/http/handlers/qolip/paddons.rs#L83)
- **V2** [`_load`:230](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_picker.dart#L230) → [`qolipStorageMolds`:214](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L214) (yig‘ma) · [`_loadProduct`:195](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_picker_products.dart#L195) → [`qolipStorageMolds`:214](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L214) (yig‘ma)
- **Qoidalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## API-364

`POST /v1/mobile/qolip/paddons/qr/print` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::paddon_qr_print`:326](../../../src/http/router/mobile/core.rs#L326) → [`paddon_qr_print`:146](../../../src/http/handlers/qolip/paddons.rs#L146) · `authenticated_principal`
- **V2** [`printQolipPaddonQr`:18](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_paddon_print.dart#L18) → [`qolipPrintPaddonQr`:12](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_print.dart#L12) (yig‘ma)
- **Qoidalar** [BR-QOLIP-012](../rules/qolip.md#br-qolip-012)

## API-365

`POST /v1/mobile/qolip/product-molds` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::product_molds`:337](../../../src/http/router/mobile/core.rs#L337) → [`product_molds`:88](../../../src/http/handlers/qolip/management.rs#L88) · `authenticated_principal`
- **V2** [`_addProductMold`:44](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_products_management.dart#L44) → [`qolipAddProductMold`:345](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L345) → [`_editProductMolds`:445](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L445) · [`_deleteSelection`:202](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_products_screen__QolipProductsScreenState_methods_01.dart#L202) → [`qolipRemoveProductMolds`:358](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L358) → [`_editProductMolds`:445](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L445)
- **Qoidalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)

## API-366

`DELETE /v1/mobile/qolip/product-specs` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::product_specs`:300](../../../src/http/router/mobile/core.rs#L300) → [`product_specs`:291](../../../src/http/handlers/qolip_parts/part_01.rs#L291) · `authenticated_principal`
- **V2** [`qolipDeleteProductSpecs`:417](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L417)
- **Qoidalar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008)

## API-367

`POST /v1/mobile/qolip/product-specs` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::product_specs`:300](../../../src/http/router/mobile/core.rs#L300) → [`product_specs`:291](../../../src/http/handlers/qolip_parts/part_01.rs#L291) · `authenticated_principal`
- **V2** [`_editQolip`:152](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_products_screen__QolipProductsScreenState_methods_02.dart#L152) → [`qolipSaveProductSpec`:260](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L260) · [`_save`:372](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipAttachSheetState_methods_06.dart#L372) → [`qolipSaveProductSpecsBatch`:313](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L313) → [`qolipSaveProductSpec`:260](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L260)
- **Qoidalar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008)

## API-368

`POST /v1/mobile/qolip/product-specs/batch` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::product_specs_batch`:339](../../../src/http/router/mobile/core.rs#L339) → [`product_specs_batch`:360](../../../src/http/handlers/qolip_parts/part_01.rs#L360) · `authenticated_principal`
- **V2** [`_save`:372](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipAttachSheetState_methods_06.dart#L372) → [`qolipSaveProductSpecsBatch`:337](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L337)
- **Qoidalar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008)

## API-369

`POST /v1/mobile/qolip/product-transfer` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::product_transfer`:338](../../../src/http/router/mobile/core.rs#L338) → [`product_transfer`:5](../../../src/http/handlers/qolip/product_transfer.rs#L5) · `authenticated_principal`
- **V2** [`_move`:229](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_transfer_actions.dart#L229) → [`qolipTransferProducts`:101](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_transfer.dart#L101)
- **Qoidalar** [BR-QOLIP-010](../rules/qolip.md#br-qolip-010)

## API-370

`GET /v1/mobile/qolip/products` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::products`:285](../../../src/http/router/mobile/core.rs#L285) → [`products`:185](../../../src/http/handlers/qolip_parts/part_01.rs#L185) · `authenticated_principal`
- **V2** [`_loadPlacementProducts`:72](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipAttachSheetState_methods_06.dart#L72) → [`qolipPlacementProducts`:42](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L42) · [`_printTrainingMaterialAndQolip`:184](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_training_screen__AdminTrainingScreenState_methods_03.dart#L184) → [`qolipProducts`:418](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L418) → [`_readQolipProducts`:73](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_products_cache.dart#L73) → [`_fetchQolipProducts`:99](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_products_cache.dart#L99)
- **Qoidalar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008)

## API-371

`GET /v1/mobile/qolip/products/cover` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::catalog_cover_image`:288](../../../src/http/router/mobile/core.rs#L288) → [`catalog_cover_image`:54](../../../src/http/handlers/qolip/catalog.rs#L54) · `authenticated_principal`
- **V2** [`_forUrl`:163](../../../../accord_mobile_v2/lib/src/features/shared/presentation/widgets/order_image_thumb.dart#L163) → [`orderImageRequestUri`:36](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L36) · [`update`:189](../../../../accord_mobile_v2/lib/src/features/shared/presentation/widgets/order_image_thumb.dart#L189) → [`orderImageRequestUri`:36](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L36)
- **Qoidalar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008)

## API-372

`GET /v1/mobile/qolip/products/detail` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::catalog_detail`:287](../../../src/http/router/mobile/core.rs#L287) → [`catalog_detail`:164](../../../src/http/handlers/qolip/catalog.rs#L164) · `authenticated_principal`
- **V2** [`_ensureDetails`:194](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_products_catalog.dart#L194) → [`loadDetails`:164](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_catalog_store.dart#L164) → [`qolipCatalogDetails`:147](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_catalog.dart#L147)
- **Qoidalar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008)

## API-373

`GET /v1/mobile/qolip/products/information` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::product_information`:289](../../../src/http/router/mobile/core.rs#L289) → [`product_information`:64](../../../src/http/handlers/qolip/product_information.rs#L64) · `authorize_product`
- **V2** [`_load`:124](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_information_sheet.dart#L124) → [`qolipInformation`:73](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L73) (yig‘ma)
- **Qoidalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## API-374

`PUT /v1/mobile/qolip/products/information` · B R I S **× × × ×**

- **ERP** [`PUT · qolip::save_product_information`:289](../../../src/http/router/mobile/core.rs#L289) → [`save_product_information`:73](../../../src/http/handlers/qolip/product_information.rs#L73) · `authorize_product`
- **V2** [`_save`:180](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_information_sheet.dart#L180) → [`qolipSaveInformation`:83](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L83) (yig‘ma)
- **Qoidalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## API-375

`GET /v1/mobile/qolip/products/information/attachment` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::product_attachment`:295](../../../src/http/router/mobile/core.rs#L295) → [`product_attachment`:89](../../../src/http/handlers/qolip/product_information.rs#L89) · `authorize_product`
- **V2** [`_download`:203](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_information_sheet.dart#L203) → [`qolipDownloadInformationAttachment`:112](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L112) (yig‘ma)
- **Qoidalar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013)

## API-376

`GET /v1/mobile/qolip/products/page` · B R I S **✓ × × ×**

- **ERP** [`GET · qolip::catalog_page`:286](../../../src/http/router/mobile/core.rs#L286) → [`catalog_page`:81](../../../src/http/handlers/qolip/catalog.rs#L81) · `authenticated_principal`
- **V2** [`_selectedApparatus`:53](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel.dart#L53) → [`first`:108](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_catalog_store.dart#L108) → [`_read`:129](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_catalog_store.dart#L129) → [`qolipCatalogPage`:79](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_catalog.dart#L79)
- **Qoidalar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008)

## API-377

`GET /v1/mobile/qolip/reworks` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::reworks`:330](../../../src/http/router/mobile/core.rs#L330) → [`reworks`:9](../../../src/http/handlers/qolip/reworks.rs#L9) · `authenticated_principal`
- **V2** [`_load`:73](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_products_catalog.dart#L73) → [`qolipReworks`:171](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L171) · [`_load`:57](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_reworks_screen.dart#L57) → [`qolipReworks`:171](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L171)
- **Qoidalar** [BR-QOLIP-011](../rules/qolip.md#br-qolip-011)

## API-378

`POST /v1/mobile/qolip/reworks/return` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::return_reworks`:332](../../../src/http/router/mobile/core.rs#L332) → [`return_reworks`:66](../../../src/http/handlers/qolip/reworks.rs#L66) · `authenticated_principal`
- **V2** [`_returnSelected`:124](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_reworks_screen.dart#L124) → [`qolipReturnFromRework`:351](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L351)
- **Qoidalar** [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) · [BR-QOLIP-014](../rules/qolip.md#br-qolip-014)

## API-379

`POST /v1/mobile/qolip/reworks/send` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::send_reworks`:331](../../../src/http/router/mobile/core.rs#L331) → [`send_reworks`:40](../../../src/http/handlers/qolip/reworks.rs#L40) · `authenticated_principal`
- **V2** [`_sendSelectionToRework`:55](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_products_reworks.dart#L55) → [`qolipSendToRework`:261](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L261)
- **Qoidalar** [BR-QOLIP-011](../rules/qolip.md#br-qolip-011)

## API-380

`GET /v1/mobile/qolip/scan` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::scan`:349](../../../src/http/router/mobile/core.rs#L349) → [`scan`:1](../../../src/http/handlers/qolip_print_scan.rs#L1) · `authenticated_principal`
- **V2** [`_scanQolipQr`:251](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipAttachSheetState_methods_06.dart#L251) → [`qolipScanQr`:369](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L369) · [`_scanQolipOrCell`:243](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_03.dart#L243) → [`qolipScanQr`:369](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L369)
- **Qoidalar** [BR-QOLIP-007](../rules/qolip.md#br-qolip-007)

## API-381

`GET /v1/mobile/qolip/sets` · B R I S **✓ × × ×**

- **ERP** [`ANY · qolip::sets`:334](../../../src/http/router/mobile/core.rs#L334) → [`sets`:43](../../../src/http/handlers/qolip/management.rs#L43) · `authenticated_principal`
- **V2** [`initState`:44](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_sets_screen.dart#L44) → [`qolipManagedSets`:164](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L164) · [`_refreshAvailability`:57](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_sets_screen.dart#L57) → [`qolipManagedSets`:164](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L164)
- **Qoidalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)

## API-382

`POST /v1/mobile/qolip/sets` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::sets`:334](../../../src/http/router/mobile/core.rs#L334) → [`sets`:43](../../../src/http/handlers/qolip/management.rs#L43) · `authenticated_principal`
- **V2** [`_add`:119](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_sets_screen.dart#L119) → [`qolipEditSet`:321](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L321) · [`_remove`:195](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_sets_screen.dart#L195) → [`qolipEditSet`:321](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L321)
- **Qoidalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)

## API-383

`POST /v1/mobile/qolip/sets/create` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::create_set`:335](../../../src/http/router/mobile/core.rs#L335) → [`create_set`:23](../../../src/http/handlers/qolip/management.rs#L23) · `authenticated_principal`
- **V2** [`_save`:355](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipAttachSheetState_methods_06.dart#L355) → [`qolipCreateSet`:119](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L119)
- **Qoidalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)

## API-384

`POST /v1/mobile/qolip/sets/rename` · B R I S **× × × ×**

- **ERP** [`ANY · qolip::rename_set`:336](../../../src/http/router/mobile/core.rs#L336) → [`rename_set`:3](../../../src/http/handlers/qolip/management.rs#L3) · `authenticated_principal`
- **V2** [`_save`:34](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_set_name_dialog.dart#L34) → [`qolipRenameSet`:211](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L211)
- **Qoidalar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)
