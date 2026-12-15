# Testlar · 11

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-10.md) · [Keyingi](test-12.md)

## TST-0271

[`test/factory_map_stock_test.dart`](../../../../accord_mobile_v2/test/factory_map_stock_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`counts physical available Rulon descendants, not kg, item name or order`:76](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L76) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-012](../rules/machine.md#br-machine-012) |
| [`relocation adds, mounting and consumption subtract; return to state restores`:97](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L97) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-012](../rules/machine.md#br-machine-012) |
| [`inactive states, other asset kinds and cyclic non-Rulon groups are excluded`:114](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L114) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-012](../rules/machine.md#br-machine-012) |
| [`missing catalog and duplicate physical IDs fail closed instead of inventing a count`:148](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L148) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-012](../rules/machine.md#br-machine-012) |
| [`paginates past 500 and publishes complete counts; a shared state is not duplicated`:159](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L159) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-012](../rules/machine.md#br-machine-012) |
| [`events refresh mounted rolls without queue/order data; bursts are coalesced`:207](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L207) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-012](../rules/machine.md#br-machine-012) |
| [`partial/failed reads and stale timestamps cannot claim an empty or current pile`:237](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L237) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-012](../rules/machine.md#br-machine-012) |
| [`event during read discards that snapshot and follows up; stop rejects late completion`:265](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L265) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-012](../rules/machine.md#br-machine-012) |

## TST-0272

[`test/gscale_batch_endpoints_test.dart`](../../../../accord_mobile_v2/test/gscale_batch_endpoints_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`batch changes retain their payloads and print decodes a receipt`:53](../../../../accord_mobile_v2/test/gscale_batch_endpoints_test.dart#L53) | o‘tdi [V04](../test-runs.md#v04) | [BR-BATCH-004](../rules/batch.md#br-batch-004) |

## TST-0273

[`test/gscale_catalog_test.dart`](../../../../accord_mobile_v2/test/gscale_catalog_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`material taminotchi always uses dimension-aware catalog`:90](../../../../accord_mobile_v2/test/gscale_catalog_test.dart#L90) | o‘tdi [V04](../test-runs.md#v04) | [BR-BATCH-001](../rules/batch.md#br-batch-001) |
| [`tayyorlov masteri always uses responsibility-scoped catalog`:107](../../../../accord_mobile_v2/test/gscale_catalog_test.dart#L107) | o‘tdi [V04](../test-runs.md#v04) | [BR-BATCH-001](../rules/batch.md#br-batch-001) |

## TST-0274

[`test/gscale_material_receipt_print_test_cases_resplit_part_04.dart`](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_04.dart)

`part` uchun kirish fayli — [`test/gscale_material_receipt_print_test.dart`](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`live monitor does not resurrect stopped RS batch session`:335](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_04.dart#L335) | o‘tdi [V04](../test-runs.md#v04) | [BR-BATCH-006](../rules/batch.md#br-batch-006) |

## TST-0275

[`test/gscale_material_receipt_print_test_cases_resplit_part_05.dart`](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_05.dart)

`part` uchun kirish fayli — [`test/gscale_material_receipt_print_test.dart`](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`auto batch print triggers once per stable scale reading`:102](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_05.dart#L102) | o‘tdi [V04](../test-runs.md#v04) | [BR-BATCH-008](../rules/batch.md#br-batch-008) |

## TST-0276

[`test/inventory_live_screen_test.dart`](../../../../accord_mobile_v2/test/inventory_live_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`authorization reset clears visible rows and reports permission`:111](../../../../accord_mobile_v2/test/inventory_live_screen_test.dart#L111) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-008](../rules/stock.md#br-stock-008) |

## TST-0277

[`test/inventory_movements_test.dart`](../../../../accord_mobile_v2/test/inventory_movements_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`state relocation preserves quantity and custody`:164](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L164) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-002](../rules/stock.md#br-stock-002) |
| [`state assets are shared regardless of who placed them`:182](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L182) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-001](../rules/stock.md#br-stock-001) |
| [`state-located asset cannot be transferred from a warehouse`:213](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L213) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-004](../rules/stock.md#br-stock-004) |
| [`bilateral transfer reaches received without changing quantity`:238](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L238) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-006](../rules/stock.md#br-stock-006) |
| [`transfer between assigned warehouses completes immediately`:276](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L276) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-005](../rules/stock.md#br-stock-005) |
| [`legacy self-transfer completes with one action`:313](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L313) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-005](../rules/stock.md#br-stock-005) |
| [`available warehouse raw material requires confirmation to delete`:469](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L469) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-014](../rules/stock.md#br-stock-014) |
| [`warehouse raw material links only to an eligible order`:837](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L837) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-016](../rules/stock.md#br-stock-016) |
| [`selected state assets return to their own warehouses`:1048](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L1048) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-003](../rules/stock.md#br-stock-003) |

## TST-0278

[`test/inventory_view_store_test.dart`](../../../../accord_mobile_v2/test/inventory_view_store_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`committed write cancels stale initial HTTP before publishing`:245](../../../../accord_mobile_v2/test/inventory_view_store_test.dart#L245) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-008](../rules/stock.md#br-stock-008) |
| [`authorization reset clears all windows and blocks same-scope reuse`:324](../../../../accord_mobile_v2/test/inventory_view_store_test.dart#L324) | o‘tdi [V05](../test-runs.md#v05) | [BR-STOCK-008](../rules/stock.md#br-stock-008) |

## TST-0279

[`test/lamination_layer_remainder_api_test.dart`](../../../../accord_mobile_v2/test/lamination_layer_remainder_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`two-field protocol support and independent label settings are explicit`:125](../../../../accord_mobile_v2/test/lamination_layer_remainder_api_test.dart#L125) | o‘tdi [V03](../test-runs.md#v03) | [BR-MACHINE-005](../rules/machine.md#br-machine-005) |
| [`two kg fields submit source revisions and the same persisted request`:219](../../../../accord_mobile_v2/test/lamination_layer_remainder_api_test.dart#L219) | o‘tdi [V03](../test-runs.md#v03) | [BR-HISTORY-011](../rules/history.md#br-history-011) |

## TST-0280

[`test/laminatsiya_astatka_api_test.dart`](../../../../accord_mobile_v2/test/laminatsiya_astatka_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`laminatsiya astatka preserves apparatus $apparatus and sends remainders and waste $quantity`:28](../../../../accord_mobile_v2/test/laminatsiya_astatka_api_test.dart#L28) | o‘tdi [V04](../test-runs.md#v04) | [BR-HISTORY-010](../rules/history.md#br-history-010) |

## TST-0281

[`test/layer_roll_journal_test.dart`](../../../../accord_mobile_v2/test/layer_roll_journal_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`mount, switch and close PET12 + ${second.$1}${second.$2}`:109](../../../../accord_mobile_v2/test/layer_roll_journal_test.dart#L109) | o‘tdi [V02](../test-runs.md#v02) | [BR-MATERIAL-008](../rules/material.md#br-material-008) |

## TST-0282

[`test/material_link_request_test.dart`](../../../../accord_mobile_v2/test/material_link_request_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`worker selects requested rolls and admin approves only a subset`:649](../../../../accord_mobile_v2/test/material_link_request_test.dart#L649) | o‘tdi [V03](../test-runs.md#v03) | [BR-MATERIAL-006](../rules/material.md#br-material-006) |
| [`card actions limited to ${entry.role.name}/${entry.ref}`:830](../../../../accord_mobile_v2/test/material_link_request_test.dart#L830) | o‘tdi [V03](../test-runs.md#v03) | [BR-MATERIAL-006](../rules/material.md#br-material-006) |

## TST-0283

[`test/material_receipt_batch_order_test.dart`](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`order picker stays locked until state resolves and while active`:73](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart#L73) | o‘tdi [V04](../test-runs.md#v04) | [BR-BATCH-003](../rules/batch.md#br-batch-003) |
| [`a result from an already open order sheet is ignored once locked`:117](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart#L117) | o‘tdi [V04](../test-runs.md#v04) | [BR-BATCH-003](../rules/batch.md#br-batch-003) |
| [`HTTP 409 refresh preserves the other-order conflict message`:435](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart#L435) | o‘tdi [V04](../test-runs.md#v04) | [BR-BATCH-002](../rules/batch.md#br-batch-002) |

## TST-0284

[`test/metalayzer_test.dart`](../../../../accord_mobile_v2/test/metalayzer_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`marked materials can be paged, retried and refreshed`:99](../../../../accord_mobile_v2/test/metalayzer_test.dart#L99) | o‘tdi [V09](../test-runs.md#v09) | [BR-METAL-003](../rules/metal.md#br-metal-003) |
| [`drawer opens the list and switching accounts drops pending pages`:167](../../../../accord_mobile_v2/test/metalayzer_test.dart#L167) | o‘tdi [V09](../test-runs.md#v09) | [BR-METAL-003](../rules/metal.md#br-metal-003) |
| [`API reads and marks only barcode, then reads persisted true`:237](../../../../accord_mobile_v2/test/metalayzer_test.dart#L237) | o‘tdi [V09](../test-runs.md#v09) | [BR-METAL-002](../rules/metal.md#br-metal-002) |
| [`rejects stale-account replies, wrong barcode and false completion`:266](../../../../accord_mobile_v2/test/metalayzer_test.dart#L266) | o‘tdi [V09](../test-runs.md#v09) | [BR-METAL-002](../rules/metal.md#br-metal-002) |
| [`API rejects another role, missing capability and demo sessions before HTTP`:287](../../../../accord_mobile_v2/test/metalayzer_test.dart#L287) | o‘tdi [V09](../test-runs.md#v09) | [BR-METAL-001](../rules/metal.md#br-metal-001) |
| [`failed mark keeps false and allows an explicit retry`:314](../../../../accord_mobile_v2/test/metalayzer_test.dart#L314) | o‘tdi [V09](../test-runs.md#v09) | [BR-METAL-002](../rules/metal.md#br-metal-002) |
| [`account changes clear old material and discard late replies`:441](../../../../accord_mobile_v2/test/metalayzer_test.dart#L441) | o‘tdi [V09](../test-runs.md#v09) | [BR-METAL-001](../rules/metal.md#br-metal-001) |

## TST-0285

[`test/mobile_api_auth_profile_test.dart`](../../../../accord_mobile_v2/test/mobile_api_auth_profile_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`login stores material assigned item groups from response`:24](../../../../accord_mobile_v2/test/mobile_api_auth_profile_test.dart#L24) | o‘tdi [V08](../test-runs.md#v08) | [BR-ACCESS-013](../rules/access.md#br-access-013) |
| [`profile refresh replaces material assigned item groups`:55](../../../../accord_mobile_v2/test/mobile_api_auth_profile_test.dart#L55) | o‘tdi [V08](../test-runs.md#v08) | [BR-ACCESS-014](../rules/access.md#br-access-014) |

## TST-0286

[`test/opened_order_edit_api_test.dart`](../../../../accord_mobile_v2/test/opened_order_edit_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`opened order material restrictions round trip with the exact snapshot`:75](../../../../accord_mobile_v2/test/opened_order_edit_api_test.dart#L75) | o‘tdi [V03](../test-runs.md#v03) | [BR-MAP-002](../rules/map.md#br-map-002) |

## TST-0287

[`test/order_alert_button_test.dart`](../../../../accord_mobile_v2/test/order_alert_button_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`failed delivery retries with the same ID and never claims success early`:130](../../../../accord_mobile_v2/test/order_alert_button_test.dart#L130) | o‘tdi [V05](../test-runs.md#v05) | [BR-SYNC-008](../rules/sync.md#br-sync-008) |

## TST-0288

[`test/order_product_layout_test.dart`](../../../../accord_mobile_v2/test/order_product_layout_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`frame limit applies to each product and to the entire layout`:26](../../../../accord_mobile_v2/test/order_product_layout_test.dart#L26) | o‘tdi [V08](../test-runs.md#v08) | [BR-PLAN-005](../rules/plan.md#br-plan-005) |

## TST-0289

[`test/paddon_and_stock_endpoints_test.dart`](../../../../accord_mobile_v2/test/paddon_and_stock_endpoints_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`fallbacks distinguish a delete from a label reprint`:71](../../../../accord_mobile_v2/test/paddon_and_stock_endpoints_test.dart#L71) | o‘tdi [V09](../test-runs.md#v09) | [BR-STOCK-014](../rules/stock.md#br-stock-014) |

## TST-0290

[`test/paddon_apparatus_scope_test.dart`](../../../../accord_mobile_v2/test/paddon_apparatus_scope_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`scoped route lists and creates only its apparatus paddons`:272](../../../../accord_mobile_v2/test/paddon_apparatus_scope_test.dart#L272) | o‘tdi [V02](../test-runs.md#v02) | [BR-PADDON-001](../rules/paddon.md#br-paddon-001) |

## TST-0291

[`test/paddon_print_workflow_test.dart`](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`Yes seals the old paddon and selects one new paddon; reprint has no prompt`:175](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L175) | o‘tdi [V09](../test-runs.md#v09) | [BR-PADDON-007](../rules/paddon.md#br-paddon-007) |
| [`No keeps the old paddon sealed and leaves no active selection`:197](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L197) | o‘tdi [V09](../test-runs.md#v09) | [BR-PADDON-007](../rules/paddon.md#br-paddon-007) |
| [`a concurrent print confirmation does not repeat the prompt`:241](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L241) | o‘tdi [V09](../test-runs.md#v09) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) |
| [`printer failure does not seal, clear selection or offer another paddon`:268](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L268) | o‘tdi [V09](../test-runs.md#v09) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) |

## TST-0292

[`test/paddon_transfer_test.dart`](../../../../accord_mobile_v2/test/paddon_transfer_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`a pallet locked after selection is rejected and both sides are reloaded`:275](../../../../accord_mobile_v2/test/paddon_transfer_test.dart#L275) | o‘tdi [V09](../test-runs.md#v09) | [BR-PADDON-005](../rules/paddon.md#br-paddon-005) |
| [`visible other-worker destination still requires free movement`:315](../../../../accord_mobile_v2/test/paddon_transfer_test.dart#L315) | o‘tdi [V09](../test-runs.md#v09) | [BR-PADDON-002](../rules/paddon.md#br-paddon-002) |
| [`a lost response reloads committed membership without replaying the transfer`:351](../../../../accord_mobile_v2/test/paddon_transfer_test.dart#L351) | o‘tdi [V09](../test-runs.md#v09) | [BR-PADDON-005](../rules/paddon.md#br-paddon-005) |

## TST-0293

[`test/paddon_unlock_test.dart`](../../../../accord_mobile_v2/test/paddon_unlock_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`a revoked permission keeps the lock and refreshes the disabled action`:161](../../../../accord_mobile_v2/test/paddon_unlock_test.dart#L161) | o‘tdi [V02](../test-runs.md#v02) | [BR-PADDON-008](../rules/paddon.md#br-paddon-008) |
| [`missing unlock permission fails closed`:198](../../../../accord_mobile_v2/test/paddon_unlock_test.dart#L198) | o‘tdi [V02](../test-runs.md#v02) | [BR-PADDON-008](../rules/paddon.md#br-paddon-008) |

## TST-0294

[`test/paddon_weight_totals_test.dart`](../../../../accord_mobile_v2/test/paddon_weight_totals_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`nullable server totals preserve zero and full precision`:21](../../../../accord_mobile_v2/test/paddon_weight_totals_test.dart#L21) | o‘tdi [V02](../test-runs.md#v02) | [BR-CALC-001](../rules/calc.md#br-calc-001) |
| [`unknown differs from zero`:92](../../../../accord_mobile_v2/test/paddon_weight_totals_test.dart#L92) | o‘tdi [V02](../test-runs.md#v02) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) |

## TST-0295

[`test/pending_orders_api_test.dart`](../../../../accord_mobile_v2/test/pending_orders_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`pending list and image are authenticated; completion sends same identity`:38](../../../../accord_mobile_v2/test/pending_orders_api_test.dart#L38) | o‘tdi [V10](../test-runs.md#v10) | [BR-MAP-007](../rules/map.md#br-map-007) |
| [`pending list rejects forbidden responses without a fallback`:113](../../../../accord_mobile_v2/test/pending_orders_api_test.dart#L113) | o‘tdi [V10](../test-runs.md#v10) | [BR-MAP-007](../rules/map.md#br-map-007) |

## TST-0296

[`test/preparation_apparatus_width_range_test.dart`](../../../../accord_mobile_v2/test/preparation_apparatus_width_range_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`configures the dedicated Rezka widths without an apparatus list`:17](../../../../accord_mobile_v2/test/preparation_apparatus_width_range_test.dart#L17) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-003](../rules/prep.md#br-prep-003) |

## TST-0297

[`test/preparation_cutting_edit_screen_test.dart`](../../../../accord_mobile_v2/test/preparation_cutting_edit_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`master edits the saved plan in place and running rolls stay read-only`:18](../../../../accord_mobile_v2/test/preparation_cutting_edit_screen_test.dart#L18) | o‘tdi [V03](../test-runs.md#v03) | [BR-CUT-002](../rules/cut.md#br-cut-002) |
