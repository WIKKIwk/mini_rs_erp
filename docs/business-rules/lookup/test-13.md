# Testlar · 13

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-12.md) · [Keyingi](test-14.md)

## TST-0325

[`test/qolip_bulk_issue_flow_test.dart`](../../../../accord_mobile_v2/test/qolip_bulk_issue_flow_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`qolipchi issues multiple selected qolips to one worker`:55](../../../../accord_mobile_v2/test/qolip_bulk_issue_flow_test.dart#L55) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) |

## TST-0326

[`test/qolip_cell_qr_flow_test.dart`](../../../../accord_mobile_v2/test/qolip_cell_qr_flow_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`universal qolip scan resolves both qolip location and cell`:133](../../../../accord_mobile_v2/test/qolip_cell_qr_flow_test.dart#L133) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-007](../rules/qolip.md#br-qolip-007) |

## TST-0327

[`test/qolip_paddon_print_api_test.dart`](../../../../accord_mobile_v2/test/qolip_paddon_print_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`printing uses scoped mold pallet endpoint without lifecycle writes`:194](../../../../accord_mobile_v2/test/qolip_paddon_print_api_test.dart#L194) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |

## TST-0328

[`test/qolip_product_information_test.dart`](../../../../accord_mobile_v2/test/qolip_product_information_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`qolipchi attaches a file to an unavailable product and reopens it`:79](../../../../accord_mobile_v2/test/qolip_product_information_test.dart#L79) | o‘tdi [V08](../test-runs.md#v08) | [BR-QOLIP-013](../rules/qolip.md#br-qolip-013) |

## TST-0329

[`test/qolip_product_molds_api_test.dart`](../../../../accord_mobile_v2/test/qolip_product_molds_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`product molds sends the exact code and keeps every returned mold`:30](../../../../accord_mobile_v2/test/qolip_product_molds_api_test.dart#L30) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) |

## TST-0330

[`test/qolip_product_transfer_test.dart`](../../../../accord_mobile_v2/test/qolip_product_transfer_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`qolipchi selects EPCs and moves to another product without changing stock`:99](../../../../accord_mobile_v2/test/qolip_product_transfer_test.dart#L99) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-010](../rules/qolip.md#br-qolip-010) |
| [`API sends stable QR identities and rejects an incomplete transfer response`:401](../../../../accord_mobile_v2/test/qolip_product_transfer_test.dart#L401) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-010](../rules/qolip.md#br-qolip-010) |

## TST-0331

[`test/qolip_qr_mileage_test.dart`](../../../../accord_mobile_v2/test/qolip_qr_mileage_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`untracked molds do not display a misleading zero distance`:177](../../../../accord_mobile_v2/test/qolip_qr_mileage_test.dart#L177) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) |
| [`a mileage failure preserves QR and copy without inventing zero`:228](../../../../accord_mobile_v2/test/qolip_qr_mileage_test.dart#L228) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) |

## TST-0332

[`test/qolip_set_lookup_test.dart`](../../../../accord_mobile_v2/test/qolip_set_lookup_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`ambiguous partial name opens choice cards and attaches only the chosen set`:201](../../../../accord_mobile_v2/test/qolip_set_lookup_test.dart#L201) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) |

## TST-0333

[`test/qolip_set_names_test.dart`](../../../../accord_mobile_v2/test/qolip_set_names_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`invalid and duplicate names keep the dialog open for correction`:124](../../../../accord_mobile_v2/test/qolip_set_names_test.dart#L124) | o‘tdi [V08](../test-runs.md#v08) | [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) |

## TST-0334

[`test/qolip_storage_test.dart`](../../../../accord_mobile_v2/test/qolip_storage_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`a locked paddon can save and reopen its own information`:106](../../../../accord_mobile_v2/test/qolip_storage_test.dart#L106) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-013](../rules/qolip.md#br-qolip-013) |
| [`archived locked pallet restores without unlocking or editing`:548](../../../../accord_mobile_v2/test/qolip_storage_test.dart#L548) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |
| [`old pallet archive visit cannot restore a newer visit`:597](../../../../accord_mobile_v2/test/qolip_storage_test.dart#L597) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) |

## TST-0335

[`test/qolip_warehouse_ownership_test.dart`](../../../../accord_mobile_v2/test/qolip_warehouse_ownership_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`single and batch receipts send and restore persisted warehouse`:29](../../../../accord_mobile_v2/test/qolip_warehouse_ownership_test.dart#L29) | o‘tdi [V04](../test-runs.md#v04) | [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) |

## TST-0336

[`test/raw_material_assignment_logic_test.dart`](../../../../accord_mobile_v2/test/raw_material_assignment_logic_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`consumption overrides stock status and forbids unlinking`:90](../../../../accord_mobile_v2/test/raw_material_assignment_logic_test.dart#L90) | o‘tdi [V03](../test-runs.md#v03) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |
| [`stock status takes priority, with lookup status as the fallback`:97](../../../../accord_mobile_v2/test/raw_material_assignment_logic_test.dart#L97) | o‘tdi [V03](../test-runs.md#v03) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |
| [`unlinking keeps the roll identity but clears the order association`:111](../../../../accord_mobile_v2/test/raw_material_assignment_logic_test.dart#L111) | o‘tdi [V03](../test-runs.md#v03) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |

## TST-0337

[`test/raw_material_split_test.dart`](../../../../accord_mobile_v2/test/raw_material_split_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`issue retry survives lost or invalid response and stays separate from stock`:189](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L189) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-004](../rules/split.md#br-split-004) |
| [`issue completion preserves exact net, measured waste and signed discrepancy`:231](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L231) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-004](../rules/split.md#br-split-004) |
| [`saved issue permits measured stock and printing; edited measurements need a new report`:311](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L311) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-004](../rules/split.md#br-split-004) |
| [`width plans enforce 355 mm, exact total and usable remainder`:495](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L495) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-002](../rules/split.md#br-split-002) |
| [`a narrow planned width can be cut only for its selected order`:524](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L524) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-002](../rules/split.md#br-split-002) |
| [`independent role, home, admin kind and fail closed route`:686](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L686) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-001](../rules/split.md#br-split-001) |
| [`split labels replace source dimensions and preserve measured weights`:733](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L733) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-006](../rules/split.md#br-split-006) |
| [`lost response survives restart and reuses exactly the saved command`:926](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L926) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-005](../rules/split.md#br-split-005) |
| [`malformed success and proxy failure preserve retry; domain rejection clears it`:951](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L951) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-005](../rules/split.md#br-split-005) |
| [`uncertain commands are isolated per account`:971](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L971) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-005](../rules/split.md#br-split-005) |
| [`parallel saves blocked; auth denial keeps retry key`:981](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L981) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-005](../rules/split.md#br-split-005) |
| [`printer failure and reprint do not submit stock again`:1003](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1003) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-006](../rules/split.md#br-split-006) |
| [`legacy daily response uses the assigned small machine on the selected day`:1033](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1033) | o‘tdi [V02](../test-runs.md#v02) | [BR-CUT-011](../rules/cut.md#br-cut-011) |
| [`legacy daily response never reports a truncated day as complete`:1140](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1140) | o‘tdi [V02](../test-runs.md#v02) | [BR-CUT-011](../rules/cut.md#br-cut-011) |
| [`guided QR sets widths and prefills editable lengths`:1385](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1385) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-003](../rules/split.md#br-split-003) |
| [`roll lookup shows preparation notes and keeps measured weights`:1559](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1559) | o‘tdi [V02](../test-runs.md#v02) | [BR-SPLIT-001](../rules/split.md#br-split-001) |

## TST-0338

[`test/resume_re_pause_api_test.dart`](../../../../accord_mobile_v2/test/resume_re_pause_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`re-pause decodes the Rezka master and matches both role and ref`:57](../../../../accord_mobile_v2/test/resume_re_pause_api_test.dart#L57) | o‘tdi [V01](../test-runs.md#v01) | [BR-PAUSE-005](../rules/pause.md#br-pause-005) |
| [`re-pause command sends only identity and the expected resume`:82](../../../../accord_mobile_v2/test/resume_re_pause_api_test.dart#L82) | o‘tdi [V01](../test-runs.md#v01) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |

## TST-0339

[`test/returned_paint_draft_store_test.dart`](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`returned paint draft restores named fields, tab and image`:13](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L13) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAINT-005](../rules/paint.md#br-paint-005) |
| [`returned paint draft rejects malformed or over-precision values`:41](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L41) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAINT-005](../rules/paint.md#br-paint-005) |
| [`pantone hybrid keeps paint and mix fields separate`:57](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L57) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAINT-005](../rules/paint.md#br-paint-005) |

## TST-0340

[`test/returned_paint_models_test.dart`](../../../../accord_mobile_v2/test/returned_paint_models_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`astatka values become the aggregate return ink amount`:68](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L68) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAINT-002](../rules/paint.md#br-paint-002) |
| [`image-only report keeps waiting status and image metadata`:94](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L94) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAINT-003](../rules/paint.md#br-paint-003) |
| [`close rule requires three fields in each tab or image-only input`:122](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L122) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAINT-001](../rules/paint.md#br-paint-001) |

## TST-0341

[`test/rezka_astatka_api_test.dart`](../../../../accord_mobile_v2/test/rezka_astatka_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`rezka astatka snapshot binds session and reconciles saved receipt`:115](../../../../accord_mobile_v2/test/rezka_astatka_api_test.dart#L115) | o‘tdi [V01](../test-runs.md#v01) | [BR-REZKA-006](../rules/rezka.md#br-rezka-006) |
| [`full rezka report still requires all waste categories`:186](../../../../accord_mobile_v2/test/rezka_astatka_api_test.dart#L186) | o‘tdi [V01](../test-runs.md#v01) | [BR-REZKA-005](../rules/rezka.md#br-rezka-005) |

## TST-0342

[`test/rezka_master_role_test.dart`](../../../../accord_mobile_v2/test/rezka_master_role_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`Rezka master enters the reused operator workspace and scoped settings`:20](../../../../accord_mobile_v2/test/rezka_master_role_test.dart#L20) | o‘tdi [V01](../test-runs.md#v01) | [BR-ACCESS-004](../rules/access.md#br-access-004) |
| [`master can move or add cutting apparatus and cannot save none`:65](../../../../accord_mobile_v2/test/rezka_master_role_test.dart#L65) | o‘tdi [V01](../test-runs.md#v01) | [BR-MACHINE-002](../rules/machine.md#br-machine-002) |

## TST-0343

[`test/rezka_output_deviation_test.dart`](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`reports omitted decimal and both deviation directions`:6](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L6) | o‘tdi [V01](../test-runs.md#v01) | [BR-REZKA-003](../rules/rezka.md#br-rezka-003) |
| [`accepts equal measurements and inclusive ten percent boundaries`:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17) | o‘tdi [V01](../test-runs.md#v01) | [BR-REZKA-003](../rules/rezka.md#br-rezka-003) |
| [`warns immediately outside either boundary at stored precision`:37](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L37) | o‘tdi [V01](../test-runs.md#v01) | [BR-REZKA-003](../rules/rezka.md#br-rezka-003) |
| [`leaves invalid and missing measurements to form validation`:48](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L48) | o‘tdi [V01](../test-runs.md#v01) | [BR-REZKA-003](../rules/rezka.md#br-rezka-003) |
| [`keeps extreme positive deviations finite for the warning display`:68](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L68) | o‘tdi [V01](../test-runs.md#v01) | [BR-REZKA-003](../rules/rezka.md#br-rezka-003) |

## TST-0344

[`test/rezka_output_report_api_test.dart`](../../../../accord_mobile_v2/test/rezka_output_report_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`individual issue sends only note and restores a locked slot without QR`:74](../../../../accord_mobile_v2/test/rezka_output_report_api_test.dart#L74) | o‘tdi [V02](../test-runs.md#v02) | [BR-REZKA-002](../rules/rezka.md#br-rezka-002) |

## TST-0345

[`test/route_access_test.dart`](../../../../accord_mobile_v2/test/route_access_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`sales workspace grants cannot bypass the allowed route list`:32](../../../../accord_mobile_v2/test/route_access_test.dart#L32) | o‘tdi [V01](../test-runs.md#v01) | [BR-ACCESS-006](../rules/access.md#br-access-006) |
| [`brigader and cutting workspaces retain their independent role checks`:53](../../../../accord_mobile_v2/test/route_access_test.dart#L53) | o‘tdi [V01](../test-runs.md#v01) | [BR-ACCESS-004](../rules/access.md#br-access-004) |

## TST-0346

[`test/sales_manager_role_test.dart`](../../../../accord_mobile_v2/test/sales_manager_role_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`sales cannot enter operational administration even with stale grants`:97](../../../../accord_mobile_v2/test/sales_manager_role_test.dart#L97) | o‘tdi [V11](../test-runs.md#v11) | [BR-ACCESS-006](../rules/access.md#br-access-006) |

## TST-0347

[`test/stage_freeze_contract_test.dart`](../../../../accord_mobile_v2/test/stage_freeze_contract_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`stage API sends an exact node and never changes scope implicitly`:83](../../../../accord_mobile_v2/test/stage_freeze_contract_test.dart#L83) | o‘tdi [V03](../test-runs.md#v03) | [BR-MAP-003](../rules/map.md#br-map-003) |

## TST-0348

[`test/stage_work_control_test.dart`](../../../../accord_mobile_v2/test/stage_work_control_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`late upstream closing prompts only an unreported completed execution`:5](../../../../accord_mobile_v2/test/stage_work_control_test.dart#L5) | o‘tdi [V01](../test-runs.md#v01) | [BR-MAP-012](../rules/map.md#br-map-012) |

## TST-0349

[`test/supply_tasks_widget_test.dart`](../../../../accord_mobile_v2/test/supply_tasks_widget_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`compact tasks preserve first N before missing and search filters`:347](../../../../accord_mobile_v2/test/supply_tasks_widget_test.dart#L347) | o‘tdi [V05](../test-runs.md#v05) | [BR-SYNC-007](../rules/sync.md#br-sync-007) |
| [`compact tasks clear rows after live permission rejection`:629](../../../../accord_mobile_v2/test/supply_tasks_widget_test.dart#L629) | o‘tdi [V05](../test-runs.md#v05) | [BR-SYNC-007](../rules/sync.md#br-sync-007) |

## TST-0350

[`test/temporary_pause_api_test.dart`](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`temporary pause sends session authority without output or print data`:122](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L122) | o‘tdi [V01](../test-runs.md#v01) | [BR-PAUSE-003](../rules/pause.md#br-pause-003) |
| [`temporary pause lost response never retries the write`:159](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L159) | o‘tdi [V01](../test-runs.md#v01) | [BR-PAUSE-007](../rules/pause.md#br-pause-007) |
| [`temporary pause rejects training and demo locally`:170](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L170) | o‘tdi [V01](../test-runs.md#v01) | [BR-PAUSE-007](../rules/pause.md#br-pause-007) |
| [`temporary pause ignores completion after scope changes, server=$switchServer`:192](../../../../accord_mobile_v2/test/temporary_pause_api_test.dart#L192) | o‘tdi [V01](../test-runs.md#v01) | [BR-PAUSE-007](../rules/pause.md#br-pause-007) |

## TST-0351

[`test/waste_bins_test.dart`](../../../../accord_mobile_v2/test/waste_bins_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`the waste receiver has its own capability-gated system workspace`:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) | o‘tdi [V02](../test-runs.md#v02) | [BR-WASTE-002](../rules/waste.md#br-waste-002) |
| [`the API does not request operator options without a token and passes QR denial through`:90](../../../../accord_mobile_v2/test/waste_bins_test.dart#L90) | o‘tdi [V02](../test-runs.md#v02) | [BR-WASTE-003](../rules/waste.md#br-waste-003) |
| [`camera codes are reserved and receive/reset target one exact cycle`:123](../../../../accord_mobile_v2/test/waste_bins_test.dart#L123) | o‘tdi [V02](../test-runs.md#v02) | [BR-WASTE-008](../rules/waste.md#br-waste-008) · [BR-WASTE-009](../rules/waste.md#br-waste-009) |
| [`an old receipt retains its measured kg when a destination is assigned`:210](../../../../accord_mobile_v2/test/waste_bins_test.dart#L210) | o‘tdi [V02](../test-runs.md#v02) | [BR-WASTE-009](../rules/waste.md#br-waste-009) |
| [`weighing requires a destination and a reason for a difference outside tolerance`:249](../../../../accord_mobile_v2/test/waste_bins_test.dart#L249) | o‘tdi [V02](../test-runs.md#v02) | [BR-WASTE-008](../rules/waste.md#br-waste-008) |
| [`operator attaches reported waste and swaps the bin`:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) | o‘tdi [V02](../test-runs.md#v02) | [BR-WASTE-004](../rules/waste.md#br-waste-004) · [BR-WASTE-006](../rules/waste.md#br-waste-006) · [BR-WASTE-007](../rules/waste.md#br-waste-007) |
| [`Bosma astatka keeps one request key across an uncertain retry`:480](../../../../accord_mobile_v2/test/waste_bins_test.dart#L480) | o‘tdi [V02](../test-runs.md#v02) | [BR-HISTORY-009](../rules/history.md#br-history-009) |
