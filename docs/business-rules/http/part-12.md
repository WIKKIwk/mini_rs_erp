# HTTP · API-265 – API-288

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-265

`POST /v1/mobile/preparation/cutting/work-map/{id}/control` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::control_cutting_job`:96](../../../src/http/router/mobile/core.rs#L96) → [`control_cutting_job`:146](../../../src/http/handlers/preparation/cutting_work.rs#L146)
- **V2** [`_showRollActions`:477](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L477) → [`preparationControlCutting`:119](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L119) (yig‘ma)
- **Qoidalar** [BR-CUT-007](../rules/cut.md#br-cut-007)

## API-266

`GET /v1/mobile/preparation/cutting/work-map/{id}/edit` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::cutting_edit_source`:100](../../../src/http/router/mobile/core.rs#L100) → [`cutting_edit_source`:85](../../../src/http/handlers/preparation/cutting_work.rs#L85)
- **V2** [`_edit`:353](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L353) → [`preparationCuttingEditSource`:145](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L145) (yig‘ma)
- **Qoidalar** [BR-CUT-002](../rules/cut.md#br-cut-002)

## API-267

`PATCH /v1/mobile/preparation/cutting/work-map/{id}/edit` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::set_legacy_cutting_warehouse`:100](../../../src/http/router/mobile/core.rs#L100) → [`set_legacy_cutting_warehouse`:113](../../../src/http/handlers/preparation/cutting_work.rs#L113)
- **V2** [`_assignLegacyWarehouse`:333](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L333) → [`preparationSetLegacyCuttingWarehouse`:167](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L167) (yig‘ma)
- **Qoidalar** [BR-CUT-002](../rules/cut.md#br-cut-002)

## API-268

`PUT /v1/mobile/preparation/cutting/work-map/{id}/edit` · B R I S **× × × ×**

- **ERP** [`PUT · crate::http::handlers::preparation::edit_cutting_plan`:100](../../../src/http/router/mobile/core.rs#L100) → [`edit_cutting_plan`:95](../../../src/http/handlers/preparation/cutting_work.rs#L95)
- **V2** [`_save`:287](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_edit_screen.dart#L287) → [`preparationSaveCuttingEdit`:154](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L154) (yig‘ma)
- **Qoidalar** [BR-CUT-002](../rules/cut.md#br-cut-002) · [BR-CUT-012](../rules/cut.md#br-cut-012)

## API-269

`POST /v1/mobile/preparation/cutting/work-map/{id}/seriyo` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::replace_cutting_seriyo`:95](../../../src/http/router/mobile/core.rs#L95) → [`replace_cutting_seriyo`:135](../../../src/http/handlers/preparation/cutting_work.rs#L135)
- **V2** [`_changeSeriyo`:520](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L520) → [`preparationReplaceCuttingSeriyo`:134](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L134) (yig‘ma)
- **Qoidalar** [BR-CUT-002](../rules/cut.md#br-cut-002)

## API-270

`GET /v1/mobile/preparation/cutting/work-map/completed` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::completed_cutting_work`:99](../../../src/http/router/mobile/core.rs#L99) → [`completed_cutting_work`:258](../../../src/http/handlers/preparation/cutting_work.rs#L258)
- **V2** [`_readClosed`:216](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L216) → [`preparationCompletedCuttingWork`:191](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L191) (yig‘ma)
- **Qoidalar** [BR-CUT-011](../rules/cut.md#br-cut-011)

## API-271

`POST /v1/mobile/preparation/cutting/work-map/sequence` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::move_cutting_sequence`:98](../../../src/http/router/mobile/core.rs#L98) → [`move_cutting_sequence`:126](../../../src/http/handlers/preparation/cutting_work.rs#L126)
- **V2** [`_move`:252](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L252) → [`preparationMoveCuttingSequence`:179](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L179) (yig‘ma)
- **Qoidalar** [BR-CUT-003](../rules/cut.md#br-cut-003)

## API-272

`GET /v1/mobile/preparation/formula-catalog` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::formula_catalog`:104](../../../src/http/router/mobile/core.rs#L104) → [`formula_catalog`:125](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L125) · `authorize`
- **V2** [`_reuse`:153](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_variants_screen.dart#L153) → [`preparationFormulaCatalog`:431](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L431) · [`showPreparationCuttingFormulaPicker`:49](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/widgets/preparation_cutting_formula_picker.dart#L49) → [`preparationFormulaCatalog`:431](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L431)
- **Qoidalar** [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-006](../rules/formula.md#br-formula-006)

## API-273

`GET /v1/mobile/preparation/formula-orders` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::formula_orders`:103](../../../src/http/router/mobile/core.rs#L103) → [`formula_orders`:89](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L89) · `authorize`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-FORMULA-001](../rules/formula.md#br-formula-001)

## API-274

`GET /v1/mobile/preparation/formula-sets` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::formula_sets`:106](../../../src/http/router/mobile/core.rs#L106) → [`formula_sets`:101](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L101) · `authorize`
- **V2** [`_read`:202](../../../../accord_mobile_v2/lib/src/features/preparation/state/preparation_formula_library_store.dart#L202) → [`preparationFormulaSets`:460](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L460)
- **Qoidalar** [BR-FORMULA-001](../rules/formula.md#br-formula-001)

## API-275

`PATCH /v1/mobile/preparation/formula-sets` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::rename_formula_set`:106](../../../src/http/router/mobile/core.rs#L106) → [`rename_formula_set`:143](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L143) · `authorize`
- **V2** [`_actions`:203](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_orders_screen.dart#L203) → [`preparationRenameFormulaSet`:518](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L518)
- **Qoidalar** [BR-FORMULA-003](../rules/formula.md#br-formula-003)

## API-276

`GET /v1/mobile/preparation/formula-variants` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::formula_variants`:108](../../../src/http/router/mobile/core.rs#L108) → [`formula_variants`:500](../../../src/http/handlers/preparation.rs#L500) · `authorize`
- **V2** [`_load`:66](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_variants_screen.dart#L66) → [`preparationFormulaVariants`:680](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L680)
- **Qoidalar** [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-004](../rules/formula.md#br-formula-004)

## API-277

`PATCH /v1/mobile/preparation/formula-variants` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::formula_variant_rename`:108](../../../src/http/router/mobile/core.rs#L108) → [`formula_variant_rename`:1](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L1) · `authorize`
- **V2** [`_startProduction`:347](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L347) → [`preparationSelectFormulaVariant`:705](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L705) → [`_writePreparationFormulaVariant`:731](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L731) (yig‘ma) · [`showPreparationFormulaRenameDialog`:391](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_variants_screen.dart#L391) → [`preparationRenameFormulaVariant`:717](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L717) → [`_writePreparationFormulaVariant`:731](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L731) (yig‘ma)
- **Qoidalar** [BR-FORMULA-003](../rules/formula.md#br-formula-003)

## API-278

`POST /v1/mobile/preparation/formula-variants` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::formula_variant_create`:108](../../../src/http/router/mobile/core.rs#L108) → [`formula_variant_create`:508](../../../src/http/handlers/preparation.rs#L508) · `authorize`
- **V2** [`showPreparationFormulaCreateDialog`:367](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_variants_screen.dart#L367) → [`preparationCreateFormulaVariant`:780](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L780)
- **Qoidalar** [BR-FORMULA-003](../rules/formula.md#br-formula-003)

## API-279

`PATCH /v1/mobile/preparation/formula-variants/additives` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::formula_variant_additives_update`:111](../../../src/http/router/mobile/core.rs#L111) → [`formula_variant_additives_update`:11](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L11) · `authorize`
- **V2** [`_saveRecipeAdditives`:585](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L585) → [`preparationUpdateRecipeAdditives`:610](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L610)
- **Qoidalar** [BR-FORMULA-005](../rules/formula.md#br-formula-005)

## API-280

`DELETE /v1/mobile/preparation/formula-variants/order` · B R I S **× × × ×**

- **ERP** [`DELETE · crate::http::handlers::preparation::formula_variant_remove_from_order`:113](../../../src/http/router/mobile/core.rs#L113) → [`formula_variant_remove_from_order`:29](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L29) · `authorize`
- **V2** [`_remove`:266](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_variants_screen.dart#L266) → [`preparationRemoveFormulaVariantFromOrder`:837](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L837)
- **Qoidalar** [BR-FORMULA-004](../rules/formula.md#br-formula-004)

## API-281

`POST /v1/mobile/preparation/formula-variants/order` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::formula_variant_select`:113](../../../src/http/router/mobile/core.rs#L113) → [`formula_variant_select`:515](../../../src/http/handlers/preparation.rs#L515) · `authorize`
- **V2** [`_startProduction`:347](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L347) → [`preparationSelectFormulaVariant`:705](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L705) → [`_writePreparationFormulaVariant`:731](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L731) (yig‘ma) · [`showPreparationFormulaRenameDialog`:391](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_variants_screen.dart#L391) → [`preparationRenameFormulaVariant`:717](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L717) → [`_writePreparationFormulaVariant`:731](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L731) (yig‘ma)
- **Qoidalar** [BR-FORMULA-004](../rules/formula.md#br-formula-004)

## API-282

`POST /v1/mobile/preparation/formula-variants/reuse` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::formula_variant_reuse`:112](../../../src/http/router/mobile/core.rs#L112) → [`formula_variant_reuse`:21](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L21) · `authorize`
- **V2** [`_reuse`:175](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_variants_screen.dart#L175) → [`preparationReuseFormulaVariant`:804](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L804)
- **Qoidalar** [BR-FORMULA-006](../rules/formula.md#br-formula-006)

## API-283

`DELETE /v1/mobile/preparation/formulas` · B R I S **× × × ×**

- **ERP** [`DELETE · crate::http::handlers::preparation::formula_delete`:136](../../../src/http/router/mobile/core.rs#L136) → [`formula_delete`:182](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L182) · `authorize`
- **V2** [`_actions`:658](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_orders_screen.dart#L658) → [`preparationDeleteFormula`:578](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L578) (yig‘ma) · [`_deleteFormula`:810](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L810) → [`preparationDeleteFormula`:578](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L578) (yig‘ma)
- **Qoidalar** [BR-FORMULA-002](../rules/formula.md#br-formula-002)

## API-284

`GET /v1/mobile/preparation/formulas` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::formula_show`:136](../../../src/http/router/mobile/core.rs#L136) → [`formula_show`:70](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L70) · `authorize`
- **V2** [`build`:382](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_navigation.dart#L382) → [`preparationFormulas`:402](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L402) (yig‘ma) · [`_appRouterStaticDockRoutes`:75](../../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_staticDockRoutes.dart#L75) → [`preparationFormulas`:402](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L402) (yig‘ma)
- **Qoidalar** [BR-FORMULA-002](../rules/formula.md#br-formula-002)

## API-285

`POST /v1/mobile/preparation/formulas` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::formula_upsert`:136](../../../src/http/router/mobile/core.rs#L136) → [`formula_upsert`:42](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L42) · `authorize`
- **V2** [`_save`:767](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L767) → [`preparationUpsertFormula`:550](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L550) (yig‘ma)
- **Qoidalar** [BR-FORMULA-002](../rules/formula.md#br-formula-002)

## API-286

`GET /v1/mobile/preparation/formulas/live` · B R I S **× × WS ×**

- **ERP** [`GET · crate::http::handlers::preparation::formula_library_live`:105](../../../src/http/router/mobile/core.rs#L105) → [`formula_library_live`:33](../../../src/http/handlers/preparation/formula_library.rs#L33) · `require_preparation_access`
- **V2** [`PreparationFormulaLibraryStore`:20](../../../../accord_mobile_v2/lib/src/features/preparation/state/preparation_formula_library_store.dart#L20) → [`preparationFormulaLibraryLive`:501](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L501)
- **Qoidalar** [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-SYNC-003](../rules/sync.md#br-sync-003)

## API-287

`DELETE /v1/mobile/preparation/formulas/saved` · B R I S **× × × ×**

- **ERP** [`DELETE · crate::http::handlers::preparation::saved_formula_delete`:115](../../../src/http/router/mobile/core.rs#L115) → [`saved_formula_delete`:172](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L172) · `authorize`
- **V2** [`_actions`:658](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_formula_orders_screen.dart#L658) → [`preparationDeleteFormula`:578](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L578) (yig‘ma) · [`_deleteFormula`:810](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L810) → [`preparationDeleteFormula`:578](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L578) (yig‘ma)
- **Qoidalar** [BR-FORMULA-002](../rules/formula.md#br-formula-002)

## API-288

`GET /v1/mobile/preparation/formulas/saved` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::saved_formula_show`:115](../../../src/http/router/mobile/core.rs#L115) → [`saved_formula_show`:152](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L152) · `authorize`
- **V2** [`build`:382](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_navigation.dart#L382) → [`preparationFormulas`:402](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L402) (yig‘ma) · [`_appRouterStaticDockRoutes`:75](../../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_staticDockRoutes.dart#L75) → [`preparationFormulas`:402](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L402) (yig‘ma)
- **Qoidalar** [BR-FORMULA-002](../rules/formula.md#br-formula-002)
