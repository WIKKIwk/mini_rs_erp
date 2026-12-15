# HTTP · API-241 – API-264

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-241

`GET /v1/mobile/gscale/items` · B R I S **✓ × × ×**

- **ERP** [`ANY · gscale::items`:260](../../../src/http/router/mobile/core.rs#L260) → [`items`:77](../../../src/http/handlers/gscale.rs#L77) · `authenticated_principal`, `GscaleCatalogRead`, `RezkaSplitManage`
- **V2** [`fetchGScaleItemWarehouses`:149](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_catalog.dart#L149) → [`gscaleItemsPage`:46](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L46) · [`fetchGScaleDefaultWarehouses`:247](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_catalog.dart#L247) → [`gscaleItemsPage`:46](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L46)
- **Qoidalar** [BR-BATCH-001](../rules/batch.md#br-batch-001)

## API-242

`POST /v1/mobile/gscale/material-receipt/print` · B R I S **✓ × × ×**

- **ERP** [`ANY · gscale::material_receipt_print`:262](../../../src/http/router/mobile/core.rs#L262) → [`material_receipt_print`:327](../../../src/http/handlers/gscale.rs#L327) · `authenticated_principal`, `require_material_warehouse_access`, `GscalePrint`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-BATCH-007](../rules/batch.md#br-batch-007)

## API-243

`POST /v1/mobile/gscale/material-receipt/simple` · B R I S **✓ × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::gscale_simple_receipt`:266](../../../src/http/router/mobile/core.rs#L266) → [`gscale_simple_receipt`:417](../../../src/http/handlers/preparation.rs#L417) · `authorize`, `GscalePrint`
- **V2** [`_submitSimpleReceipt`:74](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_03.dart#L74) → [`gscaleSimpleMaterialReceipt`:273](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L273)
- **Qoidalar** [BR-PREP-011](../rules/prep.md#br-prep-011) · [BR-PREP-015](../rules/prep.md#br-prep-015)

## API-244

`POST /v1/mobile/gscale/material-tasks` · B R I S **× × × ×**

- **ERP** [`ANY · gscale::material_tasks`:261](../../../src/http/router/mobile/core.rs#L261) → [`material_tasks`:21](../../../src/http/handlers/gscale.rs#L21) · `authenticated_principal`, `RawMaterialAssign`
- **V2** [`_load`:167](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/qolip_tasks.dart#L167) → [`gscaleMaterialTasks`:10](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L10)
- **Qoidalar** [BR-BATCH-001](../rules/batch.md#br-batch-001)

## API-245

`GET /v1/mobile/layer-roll-readings` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::layer_roll_readings`:3](../../../src/http/router/mobile/admin_route_parts/material.rs#L3) → [`layer_roll_readings`:4](../../../src/http/handlers/admin/production_maps/layer_roll_readings.rs#L4) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapRead`, `ApparatusQueueManage`
- **V2** [`showMixedRollJournalAfterStart`:40](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/layer_roll_journal.dart#L40) → [`layerRollJournal`:116](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_layer_roll_journal.dart#L116) · [`_load`:125](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/layer_roll_journal.dart#L125) → [`layerRollJournal`:116](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_layer_roll_journal.dart#L116)
- **Qoidalar** [BR-MATERIAL-008](../rules/material.md#br-material-008) · [BR-CALC-003](../rules/calc.md#br-calc-003)

## API-246

`POST /v1/mobile/layer-roll-readings` · B R I S **× × × ×**

- **ERP** [`ANY · admin::layer_roll_readings`:3](../../../src/http/router/mobile/admin_route_parts/material.rs#L3) → [`layer_roll_readings`:4](../../../src/http/handlers/admin/production_maps/layer_roll_readings.rs#L4) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapRead`, `ApparatusQueueManage`
- **V2** [`showMixedRollJournalAfterStart`:40](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/layer_roll_journal.dart#L40) → [`layerRollJournal`:116](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_layer_roll_journal.dart#L116) · [`_load`:125](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/layer_roll_journal.dart#L125) → [`layerRollJournal`:116](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_layer_roll_journal.dart#L116)
- **Qoidalar** [BR-MATERIAL-008](../rules/material.md#br-material-008)

## API-247

`GET /v1/mobile/material-link-requests` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::material_link_requests`:5](../../../src/http/router/mobile/admin_route_parts/material.rs#L5) → [`material_link_requests`:148](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L148) · `authorize_any_capability`, `require_capability`, `ApparatusQueueManage`, `RawMaterialAssign`, `AdminAccess`
- **V2** [`_readOverview`:153](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/material_link_request_panel.dart#L153) → [`materialLinkRequests`:12](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L12) · [`_send`:199](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/material_link_request_panel.dart#L199) → [`materialLinkRequests`:12](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L12) · [`_readRequest`:87](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/material_link_request_card.dart#L87) → [`materialLinkRequest`:24](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L24)
- **Qoidalar** [BR-MATERIAL-006](../rules/material.md#br-material-006)

## API-248

`POST /v1/mobile/material-link-requests` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::material_link_requests`:5](../../../src/http/router/mobile/admin_route_parts/material.rs#L5) → [`material_link_requests`:148](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L148) · `authorize_any_capability`, `require_capability`, `ApparatusQueueManage`, `RawMaterialAssign`, `AdminAccess`
- **V2** [`_send`:234](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/material_link_request_panel.dart#L234) → [`createMaterialLinkRequests`:43](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L43) → [`_materialLinkCommand`:73](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L73) · [`_decide`:130](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/material_link_request_card.dart#L130) → [`decideMaterialLinkRequest`:61](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L61) → [`_materialLinkCommand`:73](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L73)
- **Qoidalar** [BR-MATERIAL-006](../rules/material.md#br-material-006)

## API-249

`GET /v1/mobile/me` · B R I S **✓ ✓ ✓ ✓**

- **ERP** [`ANY · auth::me`:167](../../../src/http/router/mobile/core.rs#L167) → [`me`:197](../../../src/http/handlers/auth.rs#L197)
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-ACCESS-014](../rules/access.md#br-access-014)

## API-250

`POST /v1/mobile/metalayzer/complete` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::metalayzer::complete`:16](../../../src/http/router/mobile/core.rs#L16) → [`complete`:224](../../../src/http/handlers/metalayzer.rs#L224) · `authorize`
- **V2** [`_lookup`:104](../../../../accord_mobile_v2/lib/src/features/metalayzer/presentation/metalayzer_screen.dart#L104) → [`metalayzerMaterial`:64](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L64) → [`_metalayzerRequest`:115](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L115) (yig‘ma) · [`_complete`:138](../../../../accord_mobile_v2/lib/src/features/metalayzer/presentation/metalayzer_screen.dart#L138) → [`metalayzerComplete`:67](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L67) → [`_metalayzerRequest`:115](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L115) (yig‘ma)
- **Qoidalar** [BR-METAL-002](../rules/metal.md#br-metal-002)

## API-251

`GET /v1/mobile/metalayzer/material` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::metalayzer::material`:14](../../../src/http/router/mobile/core.rs#L14) → [`material`:185](../../../src/http/handlers/metalayzer.rs#L185) · `authorize`
- **V2** [`_lookup`:104](../../../../accord_mobile_v2/lib/src/features/metalayzer/presentation/metalayzer_screen.dart#L104) → [`metalayzerMaterial`:64](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L64) → [`_metalayzerRequest`:115](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L115) (yig‘ma) · [`_complete`:138](../../../../accord_mobile_v2/lib/src/features/metalayzer/presentation/metalayzer_screen.dart#L138) → [`metalayzerComplete`:67](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L67) → [`_metalayzerRequest`:115](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L115) (yig‘ma)
- **Qoidalar** [BR-METAL-001](../rules/metal.md#br-metal-001)

## API-252

`GET /v1/mobile/metalayzer/materials` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::metalayzer::materials`:15](../../../src/http/router/mobile/core.rs#L15) → [`materials`:126](../../../src/http/handlers/metalayzer.rs#L126) · `authorize`
- **V2** [`_load`:82](../../../../accord_mobile_v2/lib/src/features/metalayzer/presentation/metalayzer_materials_screen.dart#L82) → [`metalayzerMaterials`:73](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L73) · [`build`:128](../../../../accord_mobile_v2/lib/src/features/metalayzer/presentation/metalayzer_materials_screen.dart#L128) → [`metalayzerMaterials`:73](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L73)
- **Qoidalar** [BR-METAL-003](../rules/metal.md#br-metal-003)

## API-253

`GET /v1/mobile/preparation/apparatus-settings` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::apparatus_settings`:43](../../../src/http/router/mobile/core.rs#L43) → [`apparatus_settings`:21](../../../src/http/handlers/preparation/apparatus_settings.rs#L21) · `authorize`
- **V2** [`_loadSettings`:53](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_apparatus_workers_screen.dart#L53) → [`preparationApparatusSettings`:43](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L43) (yig‘ma) · [`_load`:88](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_edit_screen.dart#L88) → [`preparationApparatusSettings`:43](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L43) (yig‘ma)
- **Qoidalar** [BR-PREP-003](../rules/prep.md#br-prep-003)

## API-254

`PATCH /v1/mobile/preparation/apparatus-settings` · B R I S **× × × ×**

- **ERP** [`PATCH · crate::http::handlers::preparation::patch_apparatus_settings`:43](../../../src/http/router/mobile/core.rs#L43) → [`patch_apparatus_settings`:52](../../../src/http/handlers/preparation/apparatus_settings.rs#L52) · `authorize`
- **V2** [`_setWorkerRequirement`:147](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_apparatus_workers_screen.dart#L147) → [`savePreparationWorkerRequirement`:62](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L62) → [`_patchPreparationApparatusSettings`:76](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L76) (yig‘ma) · [`_setRezkaApparatus`:167](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_apparatus_workers_screen.dart#L167) → [`savePreparationRezkaApparatus`:65](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L65) → [`_patchPreparationApparatusSettings`:76](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L76) (yig‘ma)
- **Qoidalar** [BR-PREP-003](../rules/prep.md#br-prep-003)

## API-255

`PUT /v1/mobile/preparation/apparatus-settings` · B R I S **× × × ×**

- **ERP** [`PUT · crate::http::handlers::preparation::save_apparatus_settings`:43](../../../src/http/router/mobile/core.rs#L43) → [`save_apparatus_settings`:39](../../../src/http/handlers/preparation/apparatus_settings.rs#L39) · `authorize`
- **V2** [`_saveSettings`:112](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_apparatus_workers_screen.dart#L112) → [`savePreparationApparatusSettings`:53](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L53) (yig‘ma)
- **Qoidalar** [BR-PREP-003](../rules/prep.md#br-prep-003)

## API-256

`POST /v1/mobile/preparation/consumptions` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::consumption`:135](../../../src/http/router/mobile/core.rs#L135) → [`consumption`:441](../../../src/http/handlers/preparation.rs#L441) · `authorize`
- **V2** [`_createMaterial`:102](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_materials_screen.dart#L102) → [`preparationSubmit`:226](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L226) (yig‘ma) · [`_submit`:183](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_consumption.dart#L183) → [`preparationSubmit`:226](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L226) (yig‘ma)
- **Qoidalar** [BR-PREP-014](../rules/prep.md#br-prep-014) · [BR-PREP-015](../rules/prep.md#br-prep-015)

## API-257

`GET /v1/mobile/preparation/cutting/daily` · B R I S **× × ✓ ×**

- **ERP** [`GET · crate::http::handlers::preparation::cutting_daily`:91](../../../src/http/router/mobile/core.rs#L91) → [`cutting_daily`:319](../../../src/http/handlers/preparation/cutting_work.rs#L319)
- **V2** [`_loadHistory`:124](../../../../accord_mobile_v2/lib/src/features/shared/presentation/worker_daily_work_screen_state.dart#L124) → [`preparationCuttingDaily`:206](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L206) (yig‘ma)
- **Qoidalar** [BR-CUT-011](../rules/cut.md#br-cut-011)

## API-258

`GET /v1/mobile/preparation/cutting/history` · B R I S **× × ✓ ×**

- **ERP** [`GET · crate::http::handlers::preparation::cutting_history`:90](../../../src/http/router/mobile/core.rs#L90) → [`cutting_history`:286](../../../src/http/handlers/preparation/cutting_work.rs#L286)
- **V2** [`_readHistory`:247](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L247) → [`preparationCuttingHistory`:35](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L35) (yig‘ma)
- **Qoidalar** [BR-CUT-011](../rules/cut.md#br-cut-011)

## API-259

`GET /v1/mobile/preparation/cutting/live` · B R I S **× × WS ×**

- **ERP** [`GET · crate::http::handlers::preparation::cutting_live`:94](../../../src/http/router/mobile/core.rs#L94) → [`cutting_live`:167](../../../src/http/handlers/preparation/cutting_work.rs#L167)
- **V2** [`PreparationCuttingLive`:14](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_live.dart#L14) → [`preparationCuttingLive`:66](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L66)
- **Qoidalar** [BR-CUT-011](../rules/cut.md#br-cut-011) · [BR-SYNC-003](../rules/sync.md#br-sync-003)

## API-260

`GET /v1/mobile/preparation/cutting/queue` · B R I S **× × ✓ ×**

- **ERP** [`GET · crate::http::handlers::preparation::cutting_queue`:89](../../../src/http/router/mobile/core.rs#L89) → [`cutting_queue`:271](../../../src/http/handlers/preparation/cutting_work.rs#L271)
- **V2** [`_read`:289](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L289) → [`preparationCuttingQueue`:20](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L20) (yig‘ma)
- **Qoidalar** [BR-CUT-004](../rules/cut.md#br-cut-004)

## API-261

`POST /v1/mobile/preparation/cutting/queue/{id}/action` · B R I S **× × ✓ ×**

- **ERP** [`POST · crate::http::handlers::preparation::apply_cutting_action`:92](../../../src/http/router/mobile/core.rs#L92) → [`apply_cutting_action`:350](../../../src/http/handlers/preparation/cutting_work.rs#L350)
- **V2** [`_loadHistory`:124](../../../../accord_mobile_v2/lib/src/features/shared/presentation/worker_daily_work_screen_state.dart#L124) → [`preparationCuttingDaily`:247](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L247) (yig‘ma)
- **Qoidalar** [BR-ACCESS-005](../rules/access.md#br-access-005) · [BR-CUT-004](../rules/cut.md#br-cut-004) · [BR-CUT-005](../rules/cut.md#br-cut-005) · [BR-CUT-006](../rules/cut.md#br-cut-006) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-CUT-009](../rules/cut.md#br-cut-009)

## API-262

`POST /v1/mobile/preparation/cutting/queue/{id}/label` · B R I S **× × ✓ ×**

- **ERP** [`POST · crate::http::handlers::preparation::cutting_roll_label`:93](../../../src/http/router/mobile/core.rs#L93) → [`cutting_roll_label`:397](../../../src/http/handlers/preparation/cutting_work.rs#L397)
- **V2** [`_reprint`:115](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_history_sheet.dart#L115) → [`preparationCuttingRollLabel`:48](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L48) (yig‘ma)
- **Qoidalar** [BR-CUT-009](../rules/cut.md#br-cut-009)

## API-263

`POST /v1/mobile/preparation/cutting/submit` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::submit_cutting_job`:88](../../../src/http/router/mobile/core.rs#L88) → [`submit_cutting_job`:64](../../../src/http/handlers/preparation/cutting_work.rs#L64)
- **V2** [`_submitCut`:654](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_cutting.dart#L654) → [`preparationSubmitCutting`:7](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L7) (yig‘ma)
- **Qoidalar** [BR-CUT-001](../rules/cut.md#br-cut-001) · [BR-CUT-012](../rules/cut.md#br-cut-012)

## API-264

`GET /v1/mobile/preparation/cutting/work-map` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::cutting_work_map`:97](../../../src/http/router/mobile/core.rs#L97) → [`cutting_work_map`:77](../../../src/http/handlers/preparation/cutting_work.rs#L77)
- **V2** [`_move`:252](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L252) → [`preparationMoveCuttingSequence`:178](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L178) → [`_preparationWorkMap`:60](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L60) (yig‘ma)
- **Qoidalar** [BR-CUT-003](../rules/cut.md#br-cut-003)
