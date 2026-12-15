# Testlar · 10

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-09.md) · [Keyingi](test-11.md)

## TST-0244

[`test/admin_production_map_re_pause_test_part.dart`](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`Rezka master can re-pause from the order menu`:159](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L159) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`re-pause then resume with immutable snapshot on $station, lost response=$loseResponse`:173](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L173) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`re-pause hidden for absent or other worker checkpoint: $owner`:287](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L287) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAUSE-005](../rules/pause.md#br-pause-005) |
| [`re-pause rejected stale checkpoint refreshes without replay`:297](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L297) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |
| [`re-pause completion is ignored after an account switch`:314](../../../../accord_mobile_v2/test/admin_production_map_re_pause_test_part.dart#L314) | o‘tdi [V02](../test-runs.md#v02) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) |

## TST-0245

[`test/admin_production_map_reactivation_reclose_test_part.dart`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`ordinary finish recloses unstarted work without reports on $station, detail=$detail, lost=$lost`:179](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L179) | o‘tdi [V02](../test-runs.md#v02) | [BR-CLOSE-004](../rules/close.md#br-close-004) |
| [`ordinary finish cannot reclose after resume and another pause`:231](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L231) | o‘tdi [V02](../test-runs.md#v02) | [BR-CLOSE-004](../rules/close.md#br-close-004) |
| [`ordinary finish double tap sends one reclose without reports`:284](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L284) | o‘tdi [V02](../test-runs.md#v02) | [BR-CLOSE-004](../rules/close.md#br-close-004) |
| [`ordinary finish does not reclose after account switch`:307](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L307) | o‘tdi [V02](../test-runs.md#v02) | [BR-CLOSE-004](../rules/close.md#br-close-004) |
| [`stale reclose is refreshed without write replay`:377](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L377) | o‘tdi [V02](../test-runs.md#v02) | [BR-CLOSE-004](../rules/close.md#br-close-004) |

## TST-0246

[`test/admin_production_map_reactivation_test_part.dart`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_test_part.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`assigned next shift can reopen completed work on $station`:196](../../../../accord_mobile_v2/test/admin_production_map_reactivation_test_part.dart#L196) | o‘tdi [V02](../test-runs.md#v02) | [BR-CLOSE-001](../rules/close.md#br-close-001) |
| [`completed reactivation requires exact confirmation on $station`:240](../../../../accord_mobile_v2/test/admin_production_map_reactivation_test_part.dart#L240) | o‘tdi [V02](../test-runs.md#v02) | [BR-CLOSE-001](../rules/close.md#br-close-001) |
| [`completed reactivation explains and blocks $denial on $station`:330](../../../../accord_mobile_v2/test/admin_production_map_reactivation_test_part.dart#L330) | o‘tdi [V02](../test-runs.md#v02) | [BR-CLOSE-001](../rules/close.md#br-close-001) |
| [`completed WIP duplicate long press requests one pending preview on $station`:417](../../../../accord_mobile_v2/test/admin_production_map_reactivation_test_part.dart#L417) | o‘tdi [V02](../test-runs.md#v02) | [BR-CLOSE-001](../rules/close.md#br-close-001) |

## TST-0247

[`test/admin_production_map_scanned_wip_test_part.dart`](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`scanned WIP history loads only from header button on $station`:111](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L111) | o‘tdi [V02](../test-runs.md#v02) | [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) |
| [`scanned WIP long press returns only untouched input on $station lost=$lost`:144](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L144) | o‘tdi [V02](../test-runs.md#v02) | [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) |
| [`scanned WIP read failure retries independently of the order sheet`:192](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L192) | o‘tdi [V02](../test-runs.md#v02) | [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) |
| [`scanned WIP button is absent for printing`:214](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L214) | o‘tdi [V02](../test-runs.md#v02) | [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) |

## TST-0248

[`test/admin_production_map_test_screen_test_cases_resplit_part_06.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test_cases_resplit_part_06.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`opened order can skip, add and edit its document number`:166](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test_cases_resplit_part_06.dart#L166) | o‘tdi [V02](../test-runs.md#v02) | [BR-MAP-008](../rules/map.md#br-map-008) |

## TST-0249

[`test/admin_production_map_worker_qr_window_test_part.dart`](../../../../accord_mobile_v2/test/admin_production_map_worker_qr_window_test_part.dart)

`part` uchun kirish fayli — [`test/admin_production_map_test_screen_test.dart`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`${role.name} sees preparation notes from a scanned roll`:259](../../../../accord_mobile_v2/test/admin_production_map_worker_qr_window_test_part.dart#L259) | o‘tdi [V02](../test-runs.md#v02) | [BR-HISTORY-008](../rules/history.md#br-history-008) |

## TST-0250

[`test/admin_raw_material_api_test.dart`](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`bosma closing-only request sends anchor and accounting without output`:62](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L62) | o‘tdi [V03](../test-runs.md#v03) | [BR-CLOSE-007](../rules/close.md#br-close-007) |
| [`active order raw material intake sends worker contract and parses balance`:1781](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L1781) | o‘tdi [V03](../test-runs.md#v03) | [BR-MATERIAL-010](../rules/material.md#br-material-010) |
| [`raw material assignment unlink uses backend contract`:2165](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L2165) | o‘tdi [V03](../test-runs.md#v03) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |
| [`raw material assignment unlink explains in-use stock and order`:2196](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L2196) | o‘tdi [V03](../test-runs.md#v03) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |
| [`raw material assignment unlink explains consumed stock and order`:2233](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L2233) | o‘tdi [V03](../test-runs.md#v03) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |

## TST-0251

[`test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart`](../../../../accord_mobile_v2/test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart)

`part` uchun kirish fayli — [`test/admin_raw_material_assignment_screen_test.dart`](../../../../accord_mobile_v2/test/admin_raw_material_assignment_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`scanned assignment shows its order and can be safely unlinked`:111](../../../../accord_mobile_v2/test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart#L111) | o‘tdi [V04](../test-runs.md#v04) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |
| [`scanned ${lockedCase.$1} assignment cannot be unlinked`:212](../../../../accord_mobile_v2/test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart#L212) | o‘tdi [V04](../test-runs.md#v04) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |
| [`assignment screen unlinks expanded raw material assignment`:277](../../../../accord_mobile_v2/test/admin_raw_material_assignment_screen_test_cases_resplit_part_02.dart#L277) | o‘tdi [V04](../test-runs.md#v04) | [BR-MATERIAL-011](../rules/material.md#br-material-011) |

## TST-0252

[`test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart`](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart)

`part` uchun kirish fayli — [`test/admin_raw_material_rules_screen_test.dart`](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`group save preserves optional canonical material policy`:32](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart#L32) | o‘tdi [V04](../test-runs.md#v04) | [BR-MATERIAL-009](../rules/material.md#br-material-009) |
| [`canonical queue policy write sends an idempotency key`:177](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart#L177) | o‘tdi [V04](../test-runs.md#v04) | [BR-QUEUE-003](../rules/queue.md#br-queue-003) |
| [`raw material group picker saves alternative requirement groups`:265](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart#L265) | o‘tdi [V04](../test-runs.md#v04) | [BR-MATERIAL-009](../rules/material.md#br-material-009) |

## TST-0253

[`test/admin_raw_material_rules_screen_test_cases_resplit_part_02.dart`](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_02.dart)

`part` uchun kirish fayli — [`test/admin_raw_material_rules_screen_test.dart`](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`required switch does not fake success when backend ignores flag`:5](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_02.dart#L5) | o‘tdi [V04](../test-runs.md#v04) | [BR-MATERIAL-009](../rules/material.md#br-material-009) |

## TST-0254

[`test/admin_training_api_test_cases_resplit_part_01.dart`](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart)

`part` uchun kirish fayli — [`test/admin_training_api_test.dart`](../../../../accord_mobile_v2/test/admin_training_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`missing training generation endpoint does not use legacy map fallback`:26](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart#L26) | o‘tdi [V05](../test-runs.md#v05) | [BR-TRAIN-003](../rules/train.md#br-train-003) |
| [`training raw material is linked to order and apparatus state`:61](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart#L61) | o‘tdi [V05](../test-runs.md#v05) | [BR-TRAIN-004](../rules/train.md#br-train-004) |

## TST-0255

[`test/admin_training_api_test_cases_resplit_part_02.dart`](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_02.dart)

`part` uchun kirish fayli — [`test/admin_training_api_test.dart`](../../../../accord_mobile_v2/test/admin_training_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`training rezka order gets a Laminatsiya input batch on generation`:5](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_02.dart#L5) | o‘tdi [V05](../test-runs.md#v05) | [BR-TRAIN-003](../rules/train.md#br-train-003) |
| [`training input batch set keeps partial and final completion separate`:237](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_02.dart#L237) | o‘tdi [V05](../test-runs.md#v05) | [BR-TRAIN-005](../rules/train.md#br-train-005) |

## TST-0256

[`test/admin_training_mode_bridge_test.dart`](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`training toggle writes the dedicated canonical-id mode switch`:54](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart#L54) | o‘tdi [V09](../test-runs.md#v09) | [BR-TRAIN-001](../rules/train.md#br-train-001) |
| [`training page reads its mode from the dedicated switch`:83](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart#L83) | o‘tdi [V09](../test-runs.md#v09) | [BR-TRAIN-001](../rules/train.md#br-train-001) |

## TST-0257

[`test/admin_training_order_flow_test.dart`](../../../../accord_mobile_v2/test/admin_training_order_flow_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`training order flow includes the selected apparatus stage`:35](../../../../accord_mobile_v2/test/admin_training_order_flow_test.dart#L35) | o‘tdi [V05](../test-runs.md#v05) | [BR-TRAIN-002](../rules/train.md#br-train-002) |
| [`order flow rejects a display name without canonical apparatus id`:72](../../../../accord_mobile_v2/test/admin_training_order_flow_test.dart#L72) | o‘tdi [V05](../test-runs.md#v05) | [BR-TRAIN-002](../rules/train.md#br-train-002) |

## TST-0258

[`test/admin_worker_detail_screen_test.dart`](../../../../accord_mobile_v2/test/admin_worker_detail_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`worker profile detail resolves exact apparatus ids to names`:127](../../../../accord_mobile_v2/test/admin_worker_detail_screen_test.dart#L127) | o‘tdi [V06](../test-runs.md#v06) | [BR-ACCESS-010](../rules/access.md#br-access-010) |

## TST-0259

[`test/aparatchi_daily_work_test.dart`](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`Rezka master loads and pages team output for the selected day`:54](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart#L54) | o‘tdi [V08](../test-runs.md#v08) | [BR-HISTORY-001](../rules/history.md#br-history-001) |
| [`personal daily history reads every page within the Tashkent day`:153](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart#L153) | o‘tdi [V08](../test-runs.md#v08) | [BR-HISTORY-001](../rules/history.md#br-history-001) |
| [`overnight WIPs include midnight in Tashkent, excluding next day`:204](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart#L204) | o‘tdi [V08](../test-runs.md#v08) | [BR-HISTORY-001](../rules/history.md#br-history-001) |

## TST-0260

[`test/aparatchi_paddon_qr_addition_test.dart`](../../../../accord_mobile_v2/test/aparatchi_paddon_qr_addition_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`inline scanner stages unique rolls and confirms one bulk request`:132](../../../../accord_mobile_v2/test/aparatchi_paddon_qr_addition_test.dart#L132) | o‘tdi [V03](../test-runs.md#v03) | [BR-PADDON-004](../rules/paddon.md#br-paddon-004) |

## TST-0261

[`test/aparatchi_paddons_test.dart`](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`paddon with $count rolls remains when server rejects history`:769](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart#L769) | o‘tdi [V03](../test-runs.md#v03) | [BR-PADDON-001](../rules/paddon.md#br-paddon-001) |
| [`manually adds a Peremotka WIP to an empty paddon`:1494](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart#L1494) | o‘tdi [V03](../test-runs.md#v03) | [BR-PADDON-004](../rules/paddon.md#br-paddon-004) |

## TST-0262

[`test/app_route_capability_test.dart`](../../../../accord_mobile_v2/test/app_route_capability_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`apparatus queue route opens read-only with queue capability`:170](../../../../accord_mobile_v2/test/app_route_capability_test.dart#L170) | o‘tdi [V01](../test-runs.md#v01) | [BR-ACCESS-002](../rules/access.md#br-access-002) |

## TST-0263

[`test/app_session_capability_test.dart`](../../../../accord_mobile_v2/test/app_session_capability_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`session profile stores capabilities from login response`:19](../../../../accord_mobile_v2/test/app_session_capability_test.dart#L19) | o‘tdi [V08](../test-runs.md#v08) | [BR-ACCESS-013](../rules/access.md#br-access-013) |

## TST-0264

[`test/app_session_saved_account_test.dart`](../../../../accord_mobile_v2/test/app_session_saved_account_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`loads the active token from secure saved-account storage`:11](../../../../accord_mobile_v2/test/app_session_saved_account_test.dart#L11) | o‘tdi [V08](../test-runs.md#v08) | [BR-ACCESS-016](../rules/access.md#br-access-016) |
| [`profile refresh updates active account metadata without plaintext`:48](../../../../accord_mobile_v2/test/app_session_saved_account_test.dart#L48) | o‘tdi [V08](../test-runs.md#v08) | [BR-ACCESS-014](../rules/access.md#br-access-014) |
| [`failed profile persistence does not mutate the in-memory profile`:81](../../../../accord_mobile_v2/test/app_session_saved_account_test.dart#L81) | o‘tdi [V08](../test-runs.md#v08) | [BR-ACCESS-014](../rules/access.md#br-access-014) |
| [`does not load an active account belonging to another endpoint`:122](../../../../accord_mobile_v2/test/app_session_saved_account_test.dart#L122) | o‘tdi [V08](../test-runs.md#v08) | [BR-ACCESS-014](../rules/access.md#br-access-014) |

## TST-0265

[`test/brigader_role_test.dart`](../../../../accord_mobile_v2/test/brigader_role_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`all requested admin components and their nested action routes are open`:77](../../../../accord_mobile_v2/test/brigader_role_test.dart#L77) | o‘tdi [V09](../test-runs.md#v09) | [BR-ACCESS-003](../rules/access.md#br-access-003) |
| [`omitted administration stays closed even with stale admin grants`:116](../../../../accord_mobile_v2/test/brigader_role_test.dart#L116) | o‘tdi [V09](../test-runs.md#v09) | [BR-ACCESS-003](../rules/access.md#br-access-003) |

## TST-0266

[`test/cancel_start_api_test.dart`](../../../../accord_mobile_v2/test/cancel_start_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`cancel sends only scoped session authority, without output data`:85](../../../../accord_mobile_v2/test/cancel_start_api_test.dart#L85) | o‘tdi [V01](../test-runs.md#v01) | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) |
| [`another worker cannot submit the checkpoint`:103](../../../../accord_mobile_v2/test/cancel_start_api_test.dart#L103) | o‘tdi [V01](../test-runs.md#v01) | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) |
| [`late success cannot cross an account change`:109](../../../../accord_mobile_v2/test/cancel_start_api_test.dart#L109) | o‘tdi [V01](../test-runs.md#v01) | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) |

## TST-0267

[`test/factory_map_binding_api_test.dart`](../../../../accord_mobile_v2/test/factory_map_binding_api_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`real API facade sends authenticated revision PATCH with explicit null; reload persists`:61](../../../../accord_mobile_v2/test/factory_map_binding_api_test.dart#L61) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) |

## TST-0268

[`test/factory_map_bindings_test.dart`](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`attach, unlink, reattach persist and use fresh revisions`:42](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L42) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) |
| [`already applied operations are idempotent without a new write`:55](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L55) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) |
| [`does not steal a placement changed since the card was opened`:63](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L63) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) |
| [`canonical duplicate owner is rejected before PATCH`:72](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L72) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) |
| [`retired equipment can be unlinked but not attached`:79](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L79) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) |
| [`double tap issues only one mutation and refresh cannot race it`:87](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L87) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) |
| [`lost response is reconciled from server without repeating PATCH`:126](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L126) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) |
| [`racing placement change is never overwritten by revision retry`:198](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L198) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) |

## TST-0269

[`test/factory_map_order_filter_test.dart`](../../../../accord_mobile_v2/test/factory_map_order_filter_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`jarayonda filter only keeps active and paused orders`:13](../../../../accord_mobile_v2/test/factory_map_order_filter_test.dart#L13) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-013](../rules/machine.md#br-machine-013) |
| [`tugagan filter only keeps completed orders`:24](../../../../accord_mobile_v2/test/factory_map_order_filter_test.dart#L24) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-013](../rules/machine.md#br-machine-013) |

## TST-0270

[`test/factory_map_status_test.dart`](../../../../accord_mobile_v2/test/factory_map_status_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`waiting input is ready even while its producer is not complete`:39](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L39) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-013](../rules/machine.md#br-machine-013) |
| [`available WIP does not override queue or machine restrictions`:52](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L52) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-013](../rules/machine.md#br-machine-013) |
| [`pending resumable work is explicitly requeued`:78](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L78) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-013](../rules/machine.md#br-machine-013) |
| [`active, frozen, closed and inconsistent states cannot claim ready WIP`:95](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L95) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-013](../rules/machine.md#br-machine-013) |
| [`map readiness stays within its stage occurrence and alternatives`:178](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L178) | o‘tdi [V10](../test-runs.md#v10) | [BR-MACHINE-013](../rules/machine.md#br-machine-013) |
