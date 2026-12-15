# HTTP · API-001 – API-024

[Filtr belgilari va qidiruv](../HTTP.md) · [Rollar](../roles.md) · [Indeks](../INDEX.md)

## API-001

`GET /v1/mobile/admin/apparatus` · B R I S **✓ ✓ × ✓**

- **ERP** [`ANY · admin::apparatus`:122](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L122) → [`apparatus`:62](../../../src/http/handlers/admin/system/apparatus.rs#L62) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** [`FactoryMapBindings`:19](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_bindings.dart#L19) → [`adminApparatus`:391](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L391) · [`_load`:26](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_01.dart#L26) → [`adminApparatus`:391](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L391)
- **Qoidalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-MACHINE-011](../rules/machine.md#br-machine-011)

## API-002

`POST /v1/mobile/admin/apparatus` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::apparatus`:122](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L122) → [`apparatus`:62](../../../src/http/handlers/admin/system/apparatus.rs#L62) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** [`_showEditor`:172](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_01.dart#L172) → [`adminCreateApparatus`:173](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L173) · [`_saveTraining`:35](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_02.dart#L35) → [`adminSetTrainingApparatusMode`:65](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L65) → [`adminCreateApparatus`:173](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L173)
- **Qoidalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007)

## API-003

`GET /v1/mobile/admin/apparatus-collections` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::apparatus_collections`:123](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L123) → [`apparatus_collections`:3](../../../src/http/handlers/admin/system/apparatus_collections.rs#L3) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** [`_load`:28](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_01.dart#L28) → [`adminApparatusCollections`:449](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L449)
- **Qoidalar** [BR-MACHINE-009](../rules/machine.md#br-machine-009)

## API-004

`POST /v1/mobile/admin/apparatus-collections` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::apparatus_collections`:123](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L123) → [`apparatus_collections`:3](../../../src/http/handlers/admin/system/apparatus_collections.rs#L3) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** [`_showCollectionEditor`:157](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_02.dart#L157) → [`adminCreateApparatusCollection`:38](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L38)
- **Qoidalar** [BR-MACHINE-009](../rules/machine.md#br-machine-009)

## API-005

`DELETE /v1/mobile/admin/apparatus-collections/{id}` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::apparatus_collection`:127](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L127) → [`apparatus_collection`:31](../../../src/http/handlers/admin/system/apparatus_collections.rs#L31) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** [`_deleteCollection`:321](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_02.dart#L321) → [`adminDeleteApparatusCollection`:158](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L158) (yig‘ma)
- **Qoidalar** [BR-MACHINE-009](../rules/machine.md#br-machine-009)

## API-006

`PUT /v1/mobile/admin/apparatus-collections/{id}` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::apparatus_collection`:127](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L127) → [`apparatus_collection`:31](../../../src/http/handlers/admin/system/apparatus_collections.rs#L31) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** [`_showCollectionEditor`:161](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_02.dart#L161) → [`adminUpdateApparatusCollection`:109](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L109) (yig‘ma)
- **Qoidalar** [BR-MACHINE-009](../rules/machine.md#br-machine-009)

## API-007

`DELETE /v1/mobile/admin/apparatus/{id}` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::apparatus_detail`:131](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L131) → [`apparatus_detail`:103](../../../src/http/handlers/admin/system/apparatus.rs#L103) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007)

## API-008

`GET /v1/mobile/admin/apparatus/{id}` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::apparatus_detail`:131](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L131) → [`apparatus_detail`:103](../../../src/http/handlers/admin/system/apparatus.rs#L103) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** [`FactoryMapBindings`:20](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_bindings.dart#L20) → [`adminCanonicalApparatus`:262](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L262) (yig‘ma)
- **Qoidalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-MACHINE-011](../rules/machine.md#br-machine-011)

## API-009

`PATCH /v1/mobile/admin/apparatus/{id}` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::apparatus_detail`:131](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L131) → [`apparatus_detail`:103](../../../src/http/handlers/admin/system/apparatus.rs#L103) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** [`_showEditor`:172](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_01.dart#L172) → [`adminCreateApparatus`:206](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L206) (yig‘ma) · [`_saveTraining`:35](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_02.dart#L35) → [`adminSetTrainingApparatusMode`:65](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_training_MobileApiAdminTrainingWorkspace_methods_01.dart#L65) → [`adminCreateApparatus`:206](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L206) (yig‘ma) · [`FactoryMapBindings`:23](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_bindings.dart#L23) → [`adminPatchCanonicalApparatus`:293](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L293) (yig‘ma) · [`_saveWorkerMaterialAssignment`:9](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_02.dart#L9) → [`adminPatchCanonicalApparatus`:293](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L293) (yig‘ma)
- **Qoidalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-MACHINE-011](../rules/machine.md#br-machine-011)

## API-010

`PUT /v1/mobile/admin/apparatus/{id}` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::apparatus_detail`:131](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L131) → [`apparatus_detail`:103](../../../src/http/handlers/admin/system/apparatus.rs#L103) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007)

## API-011

`GET /v1/mobile/admin/apparatus/{id}/aasx` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::apparatus_aasx`:135](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L135) → [`apparatus_aasx`:13](../../../src/http/handlers/admin/system/apparatus_aasx.rs#L13) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-MACHINE-008](../rules/machine.md#br-machine-008)

## API-012

`POST /v1/mobile/admin/apparatus/{id}/aasx` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::apparatus_aasx`:135](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L135) → [`apparatus_aasx`:13](../../../src/http/handlers/admin/system/apparatus_aasx.rs#L13) · `authorize_apparatus`, `require_capability`, `ProductionMapManage`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-MACHINE-008](../rules/machine.md#br-machine-008)

## API-013

`GET /v1/mobile/admin/apparatus/options` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::apparatus_options`:118](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L118) → [`apparatus_options`:7](../../../src/http/handlers/admin/system/apparatus.rs#L7) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `CatalogItemRead`, `ApparatusQueueRead`, `RawMaterialAssign`, `QolipManage`, `ProductionMapRead`
- **V2** [`_load`:27](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_01.dart#L27) → [`adminApparatusMasterOptions`:181](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L181)
- **Qoidalar** [BR-MACHINE-007](../rules/machine.md#br-machine-007)

## API-014

`GET /v1/mobile/admin/calculate-materials` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::calculate_materials`:11](../../../src/http/router/mobile/admin_route_parts/material.rs#L11) → [`calculate_materials`:40](../../../src/http/handlers/admin/calculate_materials.rs#L40) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`
- **V2** [`_load`:33](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_calculate_materials_screen_widgets_part_01.dart#L33) → [`calculateMaterials`:69](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L69) · [`_edit`:77](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_calculate_materials_screen_widgets_part_01.dart#L77) → [`calculateMaterials`:69](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L69)
- **Qoidalar** [BR-CALC-006](../rules/calc.md#br-calc-006)

## API-015

`PUT /v1/mobile/admin/calculate-materials` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::calculate_materials`:11](../../../src/http/router/mobile/admin_route_parts/material.rs#L11) → [`calculate_materials`:40](../../../src/http/handlers/admin/calculate_materials.rs#L40) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionMapRead`
- **V2** [`_edit`:59](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_calculate_materials_screen_widgets_part_01.dart#L59) → [`upsertCalculateMaterial`:120](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L120) · [`_edit`:28](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/material_editor.dart#L28) → [`upsertCalculateMaterial`:120](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L120)
- **Qoidalar** [BR-CALC-006](../rules/calc.md#br-calc-006)

## API-016

`PUT /v1/mobile/admin/calculate-materials/sequence` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::calculate_material_sequence`:15](../../../src/http/router/mobile/admin_route_parts/material.rs#L15) → [`calculate_material_sequence`:19](../../../src/http/handlers/admin/calculate_materials.rs#L19) · `authorize_any_capability`, `AdminAccess`
- **V2** [`_reorder`:117](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_calculate_materials_screen_widgets_part_01.dart#L117) → [`reorderCalculateMaterials`:178](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L178)
- **Qoidalar** [BR-CALC-007](../rules/calc.md#br-calc-007)

## API-017

`GET /v1/mobile/admin/capabilities` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::capabilities`:23](../../../src/http/router/mobile/admin_route_parts/identity.rs#L23) → [`capabilities`:3](../../../src/http/handlers/admin/system/roles.rs#L3) · `authorize_capability`, `RoleCapabilityRead`
- **V2** [`_fetch`:33](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart#L33) → [`adminCapabilities`:43](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L43)
- **Qoidalar** [BR-ACCESS-007](../rules/access.md#br-access-007)

## API-018

`GET /v1/mobile/admin/combos` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::combos`:3](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L3) → [`combos`:89](../../../src/http/handlers/admin/combos.rs#L89) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionOrderCreate`, `CatalogItemCreate`, `QolipManage`, `ProductionMapRead`
- **V2** [`_load`:33](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_combo.dart#L33) → [`adminProductionCombo`:142](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_combos.dart#L142) · [`_selectCatalogCombo`:75](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/combo.dart#L75) → [`adminProductionCombo`:142](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_combos.dart#L142)
- **Qoidalar** [BR-PLAN-007](../rules/plan.md#br-plan-007)

## API-019

`POST /v1/mobile/admin/combos` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::combos`:3](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L3) → [`combos`:89](../../../src/http/handlers/admin/combos.rs#L89) · `authorize_any_capability`, `require_capability`, `AdminAccess`, `ProductionMapManage`, `ProductionOrderCreate`, `CatalogItemCreate`, `QolipManage`, `ProductionMapRead`
- **V2** [`_persistCalculatedCombo`:41](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/combo.dart#L41) → [`adminSaveProductionCombo`:101](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_combos.dart#L101)
- **Qoidalar** [BR-PLAN-005](../rules/plan.md#br-plan-005) · [BR-PLAN-006](../rules/plan.md#br-plan-006)

## API-020

`GET /v1/mobile/admin/customers` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::customers`:63](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L63) → [`customers`:6](../../../src/http/handlers/admin/customers.rs#L6) · `authorize_any_capability`, `require_capability`, `CustomerDirectoryRead`, `CustomerDirectoryManage`
- **V2** Mos usuldagi yo‘l tasdiqlanmadi
- **Qoidalar** [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)

## API-021

`POST /v1/mobile/admin/customers` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::customers`:63](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L63) → [`customers`:6](../../../src/http/handlers/admin/customers.rs#L6) · `authorize_any_capability`, `require_capability`, `CustomerDirectoryRead`, `CustomerDirectoryManage`
- **V2** [`createDirectoryCustomer`:40](../../../../accord_mobile_v2/lib/src/features/directory/data/user_creation_repository.dart#L40) → [`adminCreateCustomer`:363](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L363) · [`createRoleAccount`:93](../../../../accord_mobile_v2/lib/src/features/directory/data/user_creation_repository.dart#L93) → [`adminCreateCustomer`:363](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L363)
- **Qoidalar** [BR-CATALOG-009](../rules/catalog.md#br-catalog-009)

## API-022

`GET /v1/mobile/admin/customers/detail` · B R I S **✓ × × ✓**

- **ERP** [`ANY · admin::customer_detail`:85](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L85) → [`customer_detail`:119](../../../src/http/handlers/admin/customers.rs#L119) · `authorize_capability`, `CustomerDirectoryRead`
- **V2** [`_openProductPicker`:49](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/calculation_actions.dart#L49) → [`adminCustomerDetail`:106](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L106) · [`_loadDetail`:10](../../../../accord_mobile_v2/lib/src/features/directory/presentation/party/party_actions.dart#L10) → [`adminCustomerDetail`:106](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L106)
- **Qoidalar** [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)

## API-023

`POST /v1/mobile/admin/customers/items/add` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::customer_item_add`:97](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L97) → [`customer_item_add`:66](../../../src/http/handlers/admin/customers_mutations.rs#L66) · `authorize_capability`, `CustomerItemAssign`
- **V2** [`_assignItem`:185](../../../../accord_mobile_v2/lib/src/features/directory/presentation/party/party_actions.dart#L185) → [`adminAssignCustomerItem`:103](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L103) · [`_setCustomerAssigned`:271](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_models_part_02.dart#L271) → [`adminSetItemCustomerAssigned`:181](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart#L181) → [`adminAssignCustomerItem`:103](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L103)
- **Qoidalar** [BR-CATALOG-003](../rules/catalog.md#br-catalog-003)

## API-024

`DELETE /v1/mobile/admin/customers/items/remove` · B R I S **✓ × × ×**

- **ERP** [`ANY · admin::customer_item_remove`:101](../../../src/http/router/mobile/admin_route_parts/catalog.rs#L101) → [`customer_item_remove`:90](../../../src/http/handlers/admin/customers_mutations.rs#L90) · `authorize_capability`, `CustomerItemAssign`
- **V2** [`_removeItem`:261](../../../../accord_mobile_v2/lib/src/features/directory/presentation/party/party_actions.dart#L261) → [`adminRemoveCustomerItem`:129](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L129) · [`_setCustomerAssigned`:271](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_item_detail_screen_models_part_02.dart#L271) → [`adminSetItemCustomerAssigned`:183](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart#L183) → [`adminRemoveCustomerItem`:129](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L129)
- **Qoidalar** [BR-CATALOG-003](../rules/catalog.md#br-catalog-003)
