# Testlar · 09

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-08.md) · [Keyingi](test-10.md)

## TST-0217

[`src/telegram/automatic_orders/tests.rs`](../../../src/telegram/automatic_orders/tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`automatic_telegram_intake_is_atomic_retry_safe_and_preserves_pending_failures`:16](../../../src/telegram/automatic_orders/tests.rs#L16) | ignore, ishlatilmadi | [BR-MAP-014](../rules/map.md#br-map-014) · [BR-MAP-015](../rules/map.md#br-map-015) |

## TST-0218

[`src/telegram/order_tests.rs`](../../../src/telegram/order_tests.rs)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`telegram::order::tests::image_upload_requires_one_of_four_sides_before_review`:130](../../../src/telegram/order_tests.rs#L130) | o‘tdi [E24](../test-runs.md#e24) | [BR-MAP-014](../rules/map.md#br-map-014) |

## TST-0219

[`test/account_switch_controller_test.dart`](../../../../accord_mobile_v2/test/account_switch_controller_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`logout removes only the active profile and clears its session`:149](../../../../accord_mobile_v2/test/account_switch_controller_test.dart#L149) | o‘tdi [V13](../test-runs.md#v13) | [BR-ACCESS-016](../rules/access.md#br-access-016) |
| [`logout clears AppSession even when account removal fails`:303](../../../../accord_mobile_v2/test/account_switch_controller_test.dart#L303) | o‘tdi [V13](../test-runs.md#v13) | [BR-ACCESS-016](../rules/access.md#br-access-016) |

## TST-0220

[`test/active_rezka_paddon_test.dart`](../../../../accord_mobile_v2/test/active_rezka_paddon_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`late old-apparatus response cannot replace current selection`:227](../../../../accord_mobile_v2/test/active_rezka_paddon_test.dart#L227) | o‘tdi [V02](../test-runs.md#v02) | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) |

## TST-0221

[`test/admin_aparatchi_assignment_test.dart`](../../../../accord_mobile_v2/test/admin_aparatchi_assignment_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`material apparatus update preserves role and item-group scope`:6](../../../../accord_mobile_v2/test/admin_aparatchi_assignment_test.dart#L6) | o‘tdi [V06](../test-runs.md#v06) | [BR-ACCESS-008](../rules/access.md#br-access-008) |

## TST-0222

[`test/admin_apparatus_master_data_test_cases_resplit_part_01.dart`](../../../../accord_mobile_v2/test/admin_apparatus_master_data_test_cases_resplit_part_01.dart)

`part` uchun kirish fayli — [`test/admin_apparatus_master_data_test.dart`](../../../../accord_mobile_v2/test/admin_apparatus_master_data_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`custom apparatus collections CRUD does not mutate canonical apparatus`:69](../../../../accord_mobile_v2/test/admin_apparatus_master_data_test_cases_resplit_part_01.dart#L69) | o‘tdi [V04](../test-runs.md#v04) | [BR-MACHINE-009](../rules/machine.md#br-machine-009) |
| [`custom apparatus keeps its stable id while being renamed`:198](../../../../accord_mobile_v2/test/admin_apparatus_master_data_test_cases_resplit_part_01.dart#L198) | o‘tdi [V04](../test-runs.md#v04) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) |

## TST-0223

[`test/admin_calculate_materials_screen_test.dart`](../../../../accord_mobile_v2/test/admin_calculate_materials_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`shows and edits material density and microns`:41](../../../../accord_mobile_v2/test/admin_calculate_materials_screen_test.dart#L41) | o‘tdi [V06](../test-runs.md#v06) | [BR-CALC-006](../rules/calc.md#br-calc-006) |

## TST-0224

[`test/admin_calculate_order_store_test.dart`](../../../../accord_mobile_v2/test/admin_calculate_order_store_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`loads and mutates calculate orders through the server client`:10](../../../../accord_mobile_v2/test/admin_calculate_order_store_test.dart#L10) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-003](../rules/plan.md#br-plan-003) |
| [`account switch reloads archive and ignores an older pending response`:118](../../../../accord_mobile_v2/test/admin_calculate_order_store_test.dart#L118) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-001](../rules/plan.md#br-plan-001) |
| [`save responses from the old account do not enter the new cache`:152](../../../../accord_mobile_v2/test/admin_calculate_order_store_test.dart#L152) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-002](../rules/plan.md#br-plan-002) |

## TST-0225

[`test/admin_calculate_screen_combo_tests.dart`](../../../../accord_mobile_v2/test/admin_calculate_screen_combo_tests.dart)

`part` uchun kirish fayli — [`test/admin_calculate_screen_test.dart`](../../../../accord_mobile_v2/test/admin_calculate_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`planner recalculates an unchanged combo without a catalog create request`:4](../../../../accord_mobile_v2/test/admin_calculate_screen_combo_tests.dart#L4) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-006](../rules/plan.md#br-plan-006) |
| [`combo prompt opens once and KG recalculation retains name and revision`:242](../../../../accord_mobile_v2/test/admin_calculate_screen_combo_tests.dart#L242) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-006](../rules/plan.md#br-plan-006) |

## TST-0226

[`test/admin_calculate_screen_products_tests.dart`](../../../../accord_mobile_v2/test/admin_calculate_screen_products_tests.dart)

`part` uchun kirish fayli — [`test/admin_calculate_screen_test.dart`](../../../../accord_mobile_v2/test/admin_calculate_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`multi-product calculation becomes stale when any product changes`:112](../../../../accord_mobile_v2/test/admin_calculate_screen_products_tests.dart#L112) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-005](../rules/plan.md#br-plan-005) |

## TST-0227

[`test/admin_canonical_apparatus_contract_test.dart`](../../../../accord_mobile_v2/test/admin_canonical_apparatus_contract_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`legacy display-only apparatus cannot synthesize an identity`:167](../../../../accord_mobile_v2/test/admin_canonical_apparatus_contract_test.dart#L167) | o‘tdi [V04](../test-runs.md#v04) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) |

## TST-0228

[`test/admin_combo_item_detail_screen_test.dart`](../../../../accord_mobile_v2/test/admin_combo_item_detail_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`combo item shows its photo, product names and consolidated info`:124](../../../../accord_mobile_v2/test/admin_combo_item_detail_screen_test.dart#L124) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-007](../rules/plan.md#br-plan-007) |
| [`combo item keeps its details and retries a failed catalog read`:264](../../../../accord_mobile_v2/test/admin_combo_item_detail_screen_test.dart#L264) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-007](../rules/plan.md#br-plan-007) |

## TST-0229

[`test/admin_factory_locations_test.dart`](../../../../accord_mobile_v2/test/admin_factory_locations_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`apparatus replacement preserves state identity and name`:82](../../../../accord_mobile_v2/test/admin_factory_locations_test.dart#L82) | o‘tdi [V06](../test-runs.md#v06) | [BR-MACHINE-010](../rules/machine.md#br-machine-010) |
| [`factory state route requires its dedicated capability`:121](../../../../accord_mobile_v2/test/admin_factory_locations_test.dart#L121) | o‘tdi [V06](../test-runs.md#v06) | [BR-MACHINE-010](../rules/machine.md#br-machine-010) |

## TST-0230

[`test/admin_finished_item_detail_image_test.dart`](../../../../accord_mobile_v2/test/admin_finished_item_detail_image_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`cover replacement saves only after confirmation`:57](../../../../accord_mobile_v2/test/admin_finished_item_detail_image_test.dart#L57) | o‘tdi [V08](../test-runs.md#v08) | [BR-CATALOG-008](../rules/catalog.md#br-catalog-008) |
| [`finished item list loads visible thumbnails and keeps selection`:138](../../../../accord_mobile_v2/test/admin_finished_item_detail_image_test.dart#L138) | o‘tdi [V08](../test-runs.md#v08) | [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) |

## TST-0231

[`test/admin_item_create_screen_test_auto_code_part.dart`](../../../../accord_mobile_v2/test/admin_item_create_screen_test_auto_code_part.dart)

`part` uchun kirish fayli — [`test/admin_item_create_screen_test.dart`](../../../../accord_mobile_v2/test/admin_item_create_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`$group hides manual code and creates an item without it`:5](../../../../accord_mobile_v2/test/admin_item_create_screen_test_auto_code_part.dart#L5) | o‘tdi [V07](../test-runs.md#v07) | [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) |

## TST-0232

[`test/admin_item_detail_screen_test.dart`](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`shows full item details and edits name and code`:35](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L35) | o‘tdi [V07](../test-runs.md#v07) | [BR-CATALOG-004](../rules/catalog.md#br-catalog-004) |
| [`changes item group and refreshes finished goods state`:137](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L137) | o‘tdi [V07](../test-runs.md#v07) | [BR-CATALOG-007](../rules/catalog.md#br-catalog-007) |
| [`links and unlinks a customer from finished item`:216](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L216) | o‘tdi [V07](../test-runs.md#v07) | [BR-CATALOG-003](../rules/catalog.md#br-catalog-003) |
| [`asks for confirmation and deletes an unused item`:441](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L441) | o‘tdi [V07](../test-runs.md#v07) | [BR-CATALOG-005](../rules/catalog.md#br-catalog-005) |
| [`keeps item detail open when backend blocks deletion`:491](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L491) | o‘tdi [V07](../test-runs.md#v07) | [BR-CATALOG-005](../rules/catalog.md#br-catalog-005) |

## TST-0233

[`test/admin_item_group_customer_policy_test.dart`](../../../../accord_mobile_v2/test/admin_item_group_customer_policy_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`customer rule terminates safely on cyclic group data`:42](../../../../accord_mobile_v2/test/admin_item_group_customer_policy_test.dart#L42) | o‘tdi [V07](../test-runs.md#v07) | [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) |

## TST-0234

[`test/admin_opening_wip_api_test.dart`](../../../../accord_mobile_v2/test/admin_opening_wip_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`serializes the complete Opening WIP roll passport`:29](../../../../accord_mobile_v2/test/admin_opening_wip_api_test.dart#L29) | o‘tdi [V02](../test-runs.md#v02) | [BR-WIP-002](../rules/wip.md#br-wip-002) |

## TST-0235

[`test/admin_opening_wip_wizard_test.dart`](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`admin creates distinct measured batches from selectable fields`:49](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L49) | o‘tdi [V10](../test-runs.md#v10) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`source selector keeps map alternatives and excludes the final stage`:579](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L579) | o‘tdi [V10](../test-runs.md#v10) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`rezka Opening WIP requires diameter per roll`:613](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L613) | o‘tdi [V10](../test-runs.md#v10) | [BR-WIP-002](../rules/wip.md#br-wip-002) |
| [`tapping Opening WIP opens details and reprints its QR`:831](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L831) | o‘tdi [V10](../test-runs.md#v10) | [BR-WIP-003](../rules/wip.md#br-wip-003) |
| [`long press cancel keeps WIP and confirm deletes unused WIP`:907](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L907) | o‘tdi [V10](../test-runs.md#v10) | [BR-WIP-004](../rules/wip.md#br-wip-004) |

## TST-0236

[`test/admin_order_page_api_test.dart`](../../../../accord_mobile_v2/test/admin_order_page_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`admin page validates size, duplicates and continuation`:25](../../../../accord_mobile_v2/test/admin_order_page_api_test.dart#L25) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-010](../rules/sync.md#br-sync-010) |
| [`admin page forwards only its scope and accepts conditional 304`:44](../../../../accord_mobile_v2/test/admin_order_page_api_test.dart#L44) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-010](../rules/sync.md#br-sync-010) |
| [`closed detail fetches one order only`:73](../../../../accord_mobile_v2/test/admin_order_page_api_test.dart#L73) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-012](../rules/sync.md#br-sync-012) |
| [`audit page keeps complete counts while decoding twenty findings`:88](../../../../accord_mobile_v2/test/admin_order_page_api_test.dart#L88) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-010](../rules/sync.md#br-sync-010) |

## TST-0237

[`test/admin_order_page_cache_test.dart`](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`admin page cache preserves server pages within one session`:31](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L31) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |
| [`admin page cache expires without extending age on repeated reads`:44](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L44) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |
| [`admin page cache rejects clock rollback`:54](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L54) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |
| [`admin page cache clears on scope change and cannot resurrect an old visit`:79](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L79) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |

## TST-0238

[`test/admin_order_page_window_test.dart`](../../../../accord_mobile_v2/test/admin_order_page_window_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`page gaps, epoch, scope, malformed paths and mixed versions reject atomically`:61](../../../../accord_mobile_v2/test/admin_order_page_window_test.dart#L61) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |

## TST-0239

[`test/admin_production_map_cancel_start_test_part.dart`](../../../../accord_mobile_v2/test/admin_production_map_cancel_start_test_part.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`cancel start returns WIP through long press on $station`:55](../../../../accord_mobile_v2/test/admin_production_map_cancel_start_test_part.dart#L55) | o‘tdi [V02](../test-runs.md#v02) | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) |
| [`cancel start is hidden for $scenario`:97](../../../../accord_mobile_v2/test/admin_production_map_cancel_start_test_part.dart#L97) | o‘tdi [V02](../test-runs.md#v02) | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) |
| [`cancel start reconciles rejection or a lost response: lost=$lost`:115](../../../../accord_mobile_v2/test/admin_production_map_cancel_start_test_part.dart#L115) | o‘tdi [V02](../test-runs.md#v02) | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) |

## TST-0240

[`test/admin_production_map_live_delta_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`parses delta with canonical_apparatus_id fallback from replay API`:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) | o‘tdi [V03](../test-runs.md#v03) | [BR-SYNC-005](../rules/sync.md#br-sync-005) |
| [`clamped move preserves active order at head and matches server sequence`:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126) | o‘tdi [V03](../test-runs.md#v03) | [BR-SYNC-005](../rules/sync.md#br-sync-005) |

## TST-0241

[`test/admin_production_map_order_alert_test_part.dart`](../../../../accord_mobile_v2/test/admin_production_map_order_alert_test_part.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`order alerts require print apparatus and empty assignments: ${scenario.apparatus}, material=${scenario.materialAssigned}, qolips=${scenario.qolipCount}`:118](../../../../accord_mobile_v2/test/admin_production_map_order_alert_test_part.dart#L118) | o‘tdi [V02](../test-runs.md#v02) | [BR-SYNC-008](../rules/sync.md#br-sync-008) |

## TST-0242

[`test/admin_production_map_order_delete_test_part.dart`](../../../../accord_mobile_v2/test/admin_production_map_order_delete_test_part.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`order delete from $tab: $outcome with immutable sequences`:11](../../../../accord_mobile_v2/test/admin_production_map_order_delete_test_part.dart#L11) | o‘tdi [V02](../test-runs.md#v02) | [BR-MAP-017](../rules/map.md#br-map-017) |

## TST-0243

[`test/admin_production_map_queue_snapshot_test_cases_resplit_part_03.dart`](../../../../accord_mobile_v2/test/admin_production_map_queue_snapshot_test_cases_resplit_part_03.dart)

`part` uchun kirish fayli — [`test/admin_production_map_queue_snapshot_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_queue_snapshot_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`bosma closing control requires a paused output anchor`:104](../../../../accord_mobile_v2/test/admin_production_map_queue_snapshot_test_cases_resplit_part_03.dart#L104) | o‘tdi [V10](../test-runs.md#v10) | [BR-CLOSE-007](../rules/close.md#br-close-007) |
