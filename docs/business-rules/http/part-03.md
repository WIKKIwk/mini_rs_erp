# HTTP · API-049 – API-072

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-049

`GET /v1/mobile/admin/items/detail` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::item_detail`:111](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L111) → [`item_detail`:123](../../../src/http/handlers/admin/items.rs#L123) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `CatalogItemRead`
- **V2** [`_loadName`:350](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_combo.dart#L350) → [`adminItemDetail`:409](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L409) · [`_load`:25](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_models_part_02.dart#L25) → [`adminItemDetail`:409](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L409)
- **Qoidalar** [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)

## API-050

`PUT /v1/mobile/admin/items/detail` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::item_detail`:111](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L111) → [`item_detail`:123](../../../src/http/handlers/admin/items.rs#L123) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `CatalogItemRead`
- **V2** [`_edit`:94](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_models_part_02.dart#L94) → [`adminUpdateItem`:71](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart#L71)
- **Qoidalar** [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## API-051

`PUT /v1/mobile/admin/items/image` · B R I S **✓ × × ×**

- **ERP** [`PUT · admin::replace_item_cover`:113](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L113) → [`replace_item_cover`:12](../../../src/http/handlers/admin/items.rs#L12) · `authorize_capability`, `AdminAccess`
- **V2** [`_replaceCover`:78](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_cover_edit.dart#L78) → [`adminReplaceItemCover`:25](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart#L25)
- **Qoidalar** [BR-CATALOG-008](../rules/catalog.md#br-catalog-008)

## API-052

`GET /v1/mobile/admin/items/image/view` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::item_cover_image`:112](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L112) → [`item_cover_image`:59](../../../src/http/handlers/admin/items.rs#L59) · `authorize_any_capability`, `AdminAccess`, `CatalogItemRead`
- **V2** [`build`:20](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_finished.dart#L20) → [`adminItemCoverImageUrl`:25](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L25) · [`build`:622](../../../../accord_mobile_v2/lib/src/features/catalog/presentation/widgets/item_catalog_list.dart#L622) → [`adminItemCoverImageUrl`:25](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L25) · [`_forUrl`:163](../../../../accord_mobile_v2/lib/src/features/shared/presentation/widgets/order_image_thumb.dart#L163) → [`orderImageRequestUri`:35](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L35) · [`update`:189](../../../../accord_mobile_v2/lib/src/features/shared/presentation/widgets/order_image_thumb.dart#L189) → [`orderImageRequestUri`:35](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L35)
- **Qoidalar** [BR-CATALOG-008](../rules/catalog.md#br-catalog-008)

## API-053

`GET /v1/mobile/admin/items/uoms` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::item_uoms`:110](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L110) → [`item_uoms`:101](../../../src/http/handlers/admin/items.rs#L101) · `authorize_any_capability`, `AdminAccess`, `CatalogItemRead`
- **V2** [`_loadItemUoms`:12](../../../../accord_mobile_v2/lib/src/features/catalog/presentation/item_creation_actions.dart#L12) → [`adminItemUoms`:23](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L23)
- **Qoidalar** [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)

## API-054

`GET /v1/mobile/admin/material-taminotchilar` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::material_taminotchilar`:64](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L64) → [`material_taminotchilar`:73](../../../src/http/handlers/admin/customers.rs#L73) · `authorize_any_capability`, `require_capability`, `CustomerDirectoryRead`, `CustomerDirectoryManage`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-ACCESS-012](../rules/access.md#br-access-012)

## API-055

`POST /v1/mobile/admin/material-taminotchilar` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::material_taminotchilar`:64](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L64) → [`material_taminotchilar`:73](../../../src/http/handlers/admin/customers.rs#L73) · `authorize_any_capability`, `require_capability`, `CustomerDirectoryRead`, `CustomerDirectoryManage`
- **V2** [`createRoleAccount`:84](../../../../accord_mobile_v2/lib/src/features/directory/data/user_creation_repository.dart#L84) → [`adminCreateMaterialTaminotchi`:13](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_02.dart#L13)
- **Qoidalar** [BR-ACCESS-012](../rules/access.md#br-access-012)

## API-056

`POST /v1/mobile/admin/material-taminotchilar/code/regenerate` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::material_taminotchi_code_regenerate`:80](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L80) → [`material_taminotchi_code_regenerate`:192](../../../src/http/handlers/admin/customers.rs#L192) · `authorize_capability`, `CustomerCodeManage`
- **V2** [`PartyDetailScreen`:103](../../../../accord_mobile_v2/lib/src/features/directory/presentation/party/party_detail_screen.dart#L103) → [`adminRegenerateMaterialTaminotchiCode`:222](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L222)
- **Qoidalar** [BR-ACCESS-012](../rules/access.md#br-access-012)

## API-057

`GET /v1/mobile/admin/material-taminotchilar/detail` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::material_taminotchi_detail`:68](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L68) → [`material_taminotchi_detail`:144](../../../src/http/handlers/admin/customers.rs#L144) · `authorize_capability`, `CustomerDirectoryRead`
- **V2** [`PartyDetailScreen`:101](../../../../accord_mobile_v2/lib/src/features/directory/presentation/party/party_detail_screen.dart#L101) → [`adminMaterialTaminotchiDetail`:137](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L137) · [`_loadDetail`:9](../../../../accord_mobile_v2/lib/src/features/directory/presentation/party/party_actions.dart#L9) → [`adminMaterialTaminotchiDetail`:137](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L137)
- **Qoidalar** [BR-ACCESS-012](../rules/access.md#br-access-012)

## API-058

`PUT /v1/mobile/admin/material-taminotchilar/item-groups` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::material_taminotchi_item_groups`:76](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L76) → [`material_taminotchi_item_groups`:216](../../../src/http/handlers/admin/customers.rs#L216) · `authorize_capability`, `AdminAccess`
- **V2** [`_editMaterialItemGroups`:328](../../../../accord_mobile_v2/lib/src/features/directory/presentation/party/party_actions.dart#L328) → [`adminUpdateMaterialTaminotchiItemGroups`:257](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L257)
- **Qoidalar** [BR-ACCESS-012](../rules/access.md#br-access-012)

## API-059

`PUT /v1/mobile/admin/material-taminotchilar/phone` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::material_taminotchi_phone`:72](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L72) → [`material_taminotchi_phone`:165](../../../src/http/handlers/admin/customers.rs#L165) · `authorize_capability`, `CustomerDirectoryManage`
- **V2** [`PartyDetailScreen`:102](../../../../accord_mobile_v2/lib/src/features/directory/presentation/party/party_detail_screen.dart#L102) → [`adminUpdateMaterialTaminotchiPhone`:200](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L200)
- **Qoidalar** [BR-ACCESS-012](../rules/access.md#br-access-012)

## API-060

`GET /v1/mobile/admin/pending-orders` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::pending_orders`:20](../../../src/http/router/mobile/admin_route_parts/production.rs#L20) → [`pending_orders`:26](../../../src/http/handlers/admin/pending_orders.rs#L26) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`
- **V2** [`_showPendingOrderRow`:223](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/management/orders_detail.dart#L223) → [`pendingOrderDetail`:772](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_page.dart#L772) · [`_refreshPendingOrders`:162](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L162) → [`pendingOrders`:34](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_pending_orders.dart#L34) · [`_readAdminWindow`:312](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/management/order_paging.dart#L312) → [`pendingOrders`:34](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_pending_orders.dart#L34)
- **Qoidalar** [BR-MAP-007](../rules/map.md#br-map-007)

## API-061

`GET /v1/mobile/admin/pending-orders/image` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::pending_order_image`:24](../../../src/http/router/mobile/admin_route_parts/production.rs#L24) → [`pending_order_image`:55](../../../src/http/handlers/admin/pending_orders.rs#L55) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`
- **V2** [`_PendingOrderDetailSheetState`:175](../../../../accord_mobile_v2/lib/src/features/production/presentation/widgets/pending_order_widgets.dart#L175) → [`pendingOrderImage`:46](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_pending_orders.dart#L46)
- **Qoidalar** [BR-MAP-007](../rules/map.md#br-map-007)

## API-062

`GET /v1/mobile/admin/preparation-teams` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::admin_preparation_teams`:38](../../../src/http/router/mobile/admin_route_parts/identity.rs#L38) → [`admin_preparation_teams`:239](../../../src/http/handlers/preparation/apparatus_settings.rs#L239) · `authorize_team_admin`
- **V2** [`_AdminPreparationTeamsTabState`:14](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_preparation_teams_tab.dart#L14) → [`adminPreparationTeams`:82](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L82) (yig‘ma) · [`_refresh`:21](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_preparation_teams_tab.dart#L21) → [`adminPreparationTeams`:82](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L82) (yig‘ma)
- **Qoidalar** [BR-PREP-007](../rules/prep.md#br-prep-007)

## API-063

`PUT /v1/mobile/admin/preparation-teams/{team_id}` · B R I S **× × × ×**

- **ERP** [`PUT · crate::http::handlers::preparation::admin_replace_team_master`:42](../../../src/http/router/mobile/admin_route_parts/identity.rs#L42) → [`admin_replace_team_master`:283](../../../src/http/handlers/preparation/apparatus_settings.rs#L283) · `authorize_team_admin`
- **V2** [`_replaceMaster`:145](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_preparation_teams_tab.dart#L145) → [`adminReplacePreparationTeamMaster`:124](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L124) (yig‘ma)
- **Qoidalar** [BR-PREP-007](../rules/prep.md#br-prep-007)

## API-064

`PUT /v1/mobile/admin/preparation-teams/workers/{worker_id}` · B R I S **× × × ×**

- **ERP** [`PUT · crate::http::handlers::preparation::admin_assign_team_worker`:46](../../../src/http/router/mobile/admin_route_parts/identity.rs#L46) → [`admin_assign_team_worker`:256](../../../src/http/handlers/preparation/apparatus_settings.rs#L256) · `authorize_team_admin`
- **V2** [`_assign`:127](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_preparation_teams_tab.dart#L127) → [`adminAssignPreparationWorker`:112](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L112) (yig‘ma)
- **Qoidalar** [BR-PREP-007](../rules/prep.md#br-prep-007)

## API-065

`DELETE /v1/mobile/admin/preparation/responsibilities` · B R I S **× × × ×**

- **ERP** [`DELETE · crate::http::handlers::preparation::responsibilities_unassign`:146](../../../src/http/router/mobile/core.rs#L146) → [`responsibilities_unassign`:279](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L279) · `authorize_admin`
- **V2** [`_removeResponsibility`:145](../../../../accord_mobile_v2/lib/src/features/directory/presentation/widgets/preparation_responsibility_editor.dart#L145) → [`preparationUnassignResponsibility`:952](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L952)
- **Qoidalar** [BR-PREP-001](../rules/prep.md#br-prep-001)

## API-066

`GET /v1/mobile/admin/preparation/responsibilities` · B R I S **× × × ×**

- **ERP** [`GET · crate::http::handlers::preparation::responsibilities_list`:146](../../../src/http/router/mobile/core.rs#L146) → [`responsibilities_list`:253](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L253) · `authorize_admin`
- **V2** [`_loadAssignedResponsibilities`:108](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/worker_actions.dart#L108) → [`preparationResponsibilities`:910](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L910)
- **Qoidalar** [BR-PREP-001](../rules/prep.md#br-prep-001)

## API-067

`POST /v1/mobile/admin/preparation/responsibilities` · B R I S **× × × ×**

- **ERP** [`POST · crate::http::handlers::preparation::responsibilities_assign`:146](../../../src/http/router/mobile/core.rs#L146) → [`responsibilities_assign`:266](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L266) · `authorize_admin`
- **V2** [`_addResponsibility`:94](../../../../accord_mobile_v2/lib/src/features/directory/presentation/widgets/preparation_responsibility_editor.dart#L94) → [`preparationAssignResponsibility`:931](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L931)
- **Qoidalar** [BR-PREP-001](../rules/prep.md#br-prep-001)

## API-068

`GET /v1/mobile/admin/production-maps` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::production_maps`:25](../../../src/http/router/mobile/admin_route_parts/production.rs#L25) → [`production_maps`:193](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L193) · `authorize_any_capability`, `require_order_scope`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `QolipManage`, `PreparationAccess`, `ProductionMapEdit`
- **V2** [`FactoryMapLive`:18](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_live.dart#L18) → [`adminProductionMaps`:61](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L61) · [`_load`:16](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart#L16) → [`adminProductionMaps`:61](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L61) · [`initState`:52](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_reservation_details.dart#L52) → [`adminProductionMap`:124](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L124) · [`build`:74](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_reservation_details.dart#L74) → [`adminProductionMap`:124](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L124)
- **Qoidalar** [BR-MAP-001](../rules/map.md#br-map-001)

## API-069

`PUT /v1/mobile/admin/production-maps` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_maps`:25](../../../src/http/router/mobile/admin_route_parts/production.rs#L25) → [`production_maps`:193](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L193) · `authorize_any_capability`, `require_order_scope`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `QolipManage`, `PreparationAccess`, `ProductionMapEdit`
- **V2** [`_saveMap`:180](../../../../accord_mobile_v2/lib/src/features/production/presentation/map_editor/map_definition.dart#L180) → [`adminSaveProductionMap`:185](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L185) · [`_saveProductionMapDefinitions`:242](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/transfer/move_helpers.dart#L242) → [`adminSaveProductionMap`:185](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L185)
- **Qoidalar** [BR-MAP-001](../rules/map.md#br-map-001) · [BR-WIP-001](../rules/wip.md#br-wip-001) · [BR-PLAN-008](../rules/plan.md#br-plan-008)

## API-070

`POST /v1/mobile/admin/production-maps/apparatus-transfer` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::production_map_apparatus_transfer`:125](../../../src/http/router/mobile/admin_route_parts/production.rs#L125) → [`production_map_apparatus_transfer`:30](../../../src/http/handlers/admin/production_maps/move_run.rs#L30) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`
- **V2** [`_performOrdersBetweenApparatusMove`:700](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/transfer/move_state.dart#L700) → [`adminTransferProductionMapOrder`:304](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L304)
- **Qoidalar** [BR-MAP-011](../rules/map.md#br-map-011)

## API-071

`GET /v1/mobile/admin/production-maps/audit` · B R I S **✓ × × ✓**

- **ERP** [`GET · admin::production_map_audit`:33](../../../src/http/router/mobile/admin_route_parts/production.rs#L33) → [`production_map_audit`:1](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L1) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`
- **V2** [`_refreshWorkflowAudit`:1466](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L1466) → [`adminProductionMapAudit`:88](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L88)
- **Qoidalar** [BR-HISTORY-004](../rules/history.md#br-history-004)

## API-072

`POST /v1/mobile/admin/production-maps/auto-open` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::production_map_auto_open`:57](../../../src/http/router/mobile/admin_route_parts/production.rs#L57) → [`production_map_auto_open`:389](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L389) · `authorize_any_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionOrderCreate`
- **V2** [`_openAutomaticProductionMap`:176](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/order_actions.dart#L176) → [`adminAutoOpenProductionMap`:486](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L486)
- **Qoidalar** [BR-MAP-006](../rules/map.md#br-map-006) · [BR-MAP-016](../rules/map.md#br-map-016) · [BR-PLAN-005](../rules/plan.md#br-plan-005)
