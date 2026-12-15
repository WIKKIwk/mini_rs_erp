# HTTP · API-289 – API-312

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-289

`PATCH /v1/mobile/preparation/formulas/saved` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::saved_formula_update`:115](../../../src/http/router/mobile/core.rs#L115) → [`saved_formula_update`:162](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L162) · `authorize`
- **V2** [`_save`:767](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L767) → [`preparationUpsertFormula`:550](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L550) (yig‘ma)
- **Qoidalar** [BR-FORMULA-002](../rules/formula.md#br-formula-002)

## API-290

`PATCH /v1/mobile/preparation/formulas/saved/shares` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::saved_formula_shares_update`:119](../../../src/http/router/mobile/core.rs#L119) → [`saved_formula_shares_update`:63](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L63) · `authorize`
- **V2** [`_save`:95](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_shares_sheet.dart#L95) → [`preparationUpdateFormulaShares`:652](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L652) (yig‘ma)
- **Qoidalar** [BR-FORMULA-005](../rules/formula.md#br-formula-005)

## API-291

`PATCH /v1/mobile/preparation/formulas/shares` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::formula_shares_update`:118](../../../src/http/router/mobile/core.rs#L118) → [`formula_shares_update`:56](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L56) · `authorize`
- **V2** [`_save`:95](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_shares_sheet.dart#L95) → [`preparationUpdateFormulaShares`:652](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L652) (yig‘ma)
- **Qoidalar** [BR-FORMULA-005](../rules/formula.md#br-formula-005)

## API-292

`GET /v1/mobile/preparation/history` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::history`:74](../../../src/http/router/mobile/core.rs#L74) → [`history`:273](../../../src/http/handlers/preparation.rs#L273) · `authorize`
- **V2** [`_load`:138](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/preparation_history_tab.dart#L138) → [`preparationHistory`:21](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_history.dart#L21)
- **Qoidalar** [BR-PREP-016](../rules/prep.md#br-prep-016)

## API-293

`GET /v1/mobile/preparation/material-stock` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::material_stock`:75](../../../src/http/router/mobile/core.rs#L75) → [`material_stock`:3](../../../src/http/handlers/preparation/material_stock.rs#L3) · `authorize`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-PREP-016](../rules/prep.md#br-prep-016)

## API-294

`DELETE /v1/mobile/preparation/materials` · B R I S **× × × ×**

- **ERP** [`DELETE · crate::http::handlers::preparation::delete_material`:120](../../../src/http/router/mobile/core.rs#L120) → [`delete_material`:327](../../../src/http/handlers/preparation.rs#L327) · `authorize`
- **V2** [`_actions`:192](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_materials_screen.dart#L192) → [`preparationDeleteMaterial`:28](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_materials.dart#L28) (yig‘ma)
- **Qoidalar** [BR-PREP-008](../rules/prep.md#br-prep-008)

## API-295

`GET /v1/mobile/preparation/materials` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::list_materials`:120](../../../src/http/router/mobile/core.rs#L120) → [`list_materials`:302](../../../src/http/handlers/preparation.rs#L302) · `authorize`
- **V2** [`_load`:49](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_materials_screen.dart#L49) → [`preparationOwnedMaterials`:5](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_materials.dart#L5) (yig‘ma)
- **Qoidalar** [BR-PREP-008](../rules/prep.md#br-prep-008)

## API-296

`PATCH /v1/mobile/preparation/materials` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::rename_material`:120](../../../src/http/router/mobile/core.rs#L120) → [`rename_material`:314](../../../src/http/handlers/preparation.rs#L314) · `authorize`
- **V2** [`_actions`:177](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_materials_screen.dart#L177) → [`preparationRenameMaterial`:14](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_materials.dart#L14) (yig‘ma)
- **Qoidalar** [BR-PREP-008](../rules/prep.md#br-prep-008)

## API-297

`POST /v1/mobile/preparation/materials` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::material`:120](../../../src/http/router/mobile/core.rs#L120) → [`material`:289](../../../src/http/handlers/preparation.rs#L289) · `authorize`
- **V2** [`_createMaterial`:102](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_materials_screen.dart#L102) → [`preparationSubmit`:226](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L226) (yig‘ma) · [`_submit`:183](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_consumption.dart#L183) → [`preparationSubmit`:226](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L226) (yig‘ma)
- **Qoidalar** [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-015](../rules/prep.md#br-prep-015)

## API-298

`GET /v1/mobile/preparation/materials/warehouses` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::material_warehouse_options`:124](../../../src/http/router/mobile/core.rs#L124) → [`material_warehouse_options`:353](../../../src/http/handlers/preparation.rs#L353) · `authorize`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-PREP-009](../rules/prep.md#br-prep-009)

## API-299

`PATCH /v1/mobile/preparation/materials/warehouses` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::update_material_warehouses`:124](../../../src/http/router/mobile/core.rs#L124) → [`update_material_warehouses`:340](../../../src/http/handlers/preparation.rs#L340) · `authorize`
- **V2** [`_editWarehouses`:298](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_materials_screen.dart#L298) → [`preparationSetMaterialWarehouses`:40](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_materials.dart#L40) (yig‘ma)
- **Qoidalar** [BR-PREP-009](../rules/prep.md#br-prep-009)

## API-300

`GET /v1/mobile/preparation/order-materials` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::order_materials`:142](../../../src/http/router/mobile/core.rs#L142) → [`order_materials`:202](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L202) · `authorize`
- **V2** [`_loadEstimatedMaterialKg`:281](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L281) → [`preparationOrderMaterials`:867](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L867) · [`_openForOrder`:994](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/detail_widgets.dart#L994) → [`preparationOrderMaterials`:867](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L867)
- **Qoidalar** [BR-PREP-002](../rules/prep.md#br-prep-002)

## API-301

`GET /v1/mobile/preparation/orders` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::order_list`:87](../../../src/http/router/mobile/core.rs#L87) → [`order_list`:312](../../../src/http/handlers/preparation/orders_parts/read_list.rs#L312) · `authorize_orders`
- **V2** [`_addOrder`:131](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_edit_screen.dart#L131) → [`preparationOrders`:451](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L451) · [`_loadLegacyMaterialTabs`:173](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_list.dart#L173) → [`preparationOrders`:451](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L451)
- **Qoidalar** [BR-PREP-002](../rules/prep.md#br-prep-002)

## API-302

`GET /v1/mobile/preparation/orders/{order_id}` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::order_detail`:102](../../../src/http/router/mobile/core.rs#L102) → [`order_detail`:365](../../../src/http/handlers/preparation/orders_parts/read_list.rs#L365) · `authorize_orders`
- **V2** [`_showDetail`:628](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_list.dart#L628) → [`preparationOrderDetail`:510](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L510)
- **Qoidalar** [BR-PREP-002](../rules/prep.md#br-prep-002)

## API-303

`GET /v1/mobile/preparation/orders/live` · B R I S **× × WS ×**

- **ERP** [`GET · crate::http::handlers::preparation::order_list_live`:101](../../../src/http/router/mobile/core.rs#L101) → [`order_list_live`:471](../../../src/http/handlers/preparation/orders_parts/read_list.rs#L471) · `require_preparation_access`
- **V2** [`_connectLive`:429](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_list.dart#L429) → [`preparationOrdersLive`:535](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L535)
- **Qoidalar** [BR-PREP-002](../rules/prep.md#br-prep-002) · [BR-SYNC-003](../rules/sync.md#br-sync-003)

## API-304

`GET /v1/mobile/preparation/production/batch` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::production_batch`:79](../../../src/http/router/mobile/core.rs#L79) → [`production_batch`:105](../../../src/http/handlers/preparation/production_journal.rs#L105) · `authorize`
- **V2** [`request`:977](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L977) → [`preparationProductionBatch`:335](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L335) (yig‘ma)
- **Qoidalar** [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-006](../rules/history.md#br-history-006)

## API-305

`GET /v1/mobile/preparation/production/batches` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::production_batches`:80](../../../src/http/router/mobile/core.rs#L80) → [`production_batches`:58](../../../src/http/handlers/preparation/production_journal.rs#L58) · `authorize`
- **V2** [`request`:421](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L421) → [`preparationProductionBatches`:81](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L81) (yig‘ma)
- **Qoidalar** [BR-HISTORY-005](../rules/history.md#br-history-005)

## API-306

`PATCH /v1/mobile/preparation/production/notes` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::update_output_notes`:85](../../../src/http/router/mobile/core.rs#L85) → [`update_output_notes`:255](../../../src/http/handlers/preparation/production_journal.rs#L255) · `authorize`
- **V2** [`_editProductionBatchNotes`:208](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_notes.dart#L208) → [`savePreparationBatchNotes`:190](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L190) → [`_savePreparationOutputNotes`:261](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L261) · [`_editRollNotes`:81](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_notes.dart#L81) → [`savePreparationRollNotes`:198](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L198) → [`_savePreparationOutputNotes`:261](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L261)
- **Qoidalar** [BR-HISTORY-007](../rules/history.md#br-history-007)

## API-307

`GET /v1/mobile/preparation/production/notes/scan` · B R I S **✓ ✓ × ×**

- **ERP** [`GET · crate::http::handlers::preparation::scanned_roll_notes`:86](../../../src/http/router/mobile/core.rs#L86) → [`scanned_roll_notes`:157](../../../src/http/handlers/preparation/production_journal.rs#L157)
- **V2** [`showScannedPreparationRollNotes`:18](../../../../accord_mobile_v2/lib/src/features/shared/presentation/scanned_preparation_roll_notes.dart#L18) → [`preparationRollNotesForScan`:25](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L25)
- **Qoidalar** [BR-HISTORY-008](../rules/history.md#br-history-008)

## API-308

`GET /v1/mobile/preparation/production/order` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::production_order`:77](../../../src/http/router/mobile/core.rs#L77) → [`production_order`:82](../../../src/http/handlers/preparation/production_journal.rs#L82) · `authorize`
- **V2** [`request`:894](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L894) → [`preparationProductionOrder`:321](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L321) (yig‘ma)
- **Qoidalar** [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-HISTORY-006](../rules/history.md#br-history-006)

## API-309

`PATCH /v1/mobile/preparation/production/order/note` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::update_production_note`:78](../../../src/http/router/mobile/core.rs#L78) → [`update_production_note`:139](../../../src/http/handlers/preparation/production_journal.rs#L139) · `authorize`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-HISTORY-007](../rules/history.md#br-history-007)

## API-310

`GET /v1/mobile/preparation/production/orders` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::production_orders`:76](../../../src/http/router/mobile/core.rs#L76) → [`production_orders`:38](../../../src/http/handlers/preparation/production_journal.rs#L38) · `authorize`
- **V2** [`request`:417](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L417) → [`preparationProductionOrders`:72](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L72) (yig‘ma)
- **Qoidalar** [BR-HISTORY-005](../rules/history.md#br-history-005)

## API-311

`POST /v1/mobile/preparation/production/paddon-attach` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::attach_prepared_rolls`:83](../../../src/http/router/mobile/core.rs#L83) → [`attach_prepared_rolls`:179](../../../src/http/handlers/preparation/paddons.rs#L179) · `authorize`
- **V2** [`_save`:372](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_paddon_picker.dart#L372) → [`attachPreparationRollsToPaddon`:265](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L265)
- **Qoidalar** [BR-PADDON-013](../rules/paddon.md#br-paddon-013)

## API-312

`POST /v1/mobile/preparation/production/paddon-options` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::production_paddon_options`:82](../../../src/http/router/mobile/core.rs#L82) → [`production_paddon_options`:164](../../../src/http/handlers/preparation/paddons.rs#L164) · `authorize`
- **V2** [`_load`:204](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_paddon_picker.dart#L204) → [`preparationPaddonOptions`:183](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L183) → [`_preparationPaddonOptions`:241](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L241) · [`_load`:203](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_paddon_picker.dart#L203) → [`preparationBatchPaddonOptions`:207](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L207) → [`_preparationPaddonOptions`:241](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L241)
- **Qoidalar** [BR-PADDON-013](../rules/paddon.md#br-paddon-013)
