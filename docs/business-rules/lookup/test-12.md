# Testlar · 12

[Indeks](../INDEX.md) · [Testlar](../TEST-INDEX.md) · [Matritsa](../TESTS.md) · [Oldingi](test-11.md) · [Keyingi](test-13.md)

## TST-0298

[`test/preparation_cutting_test.dart`](../../../../accord_mobile_v2/test/preparation_cutting_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`micron allowance is reserved once per parent and uses the saved range`:38](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L38) | o‘tdi [V09](../test-runs.md#v09) | [BR-CUT-012](../rules/cut.md#br-cut-012) |
| [`2200–2500 mm admits both endpoints and rejects outside layouts`:58](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L58) | o‘tdi [V09](../test-runs.md#v09) | [BR-CUT-012](../rules/cut.md#br-cut-012) |
| [`manual mixed lengths separate variant metres from order output`:125](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L125) | o‘tdi [V09](../test-runs.md#v09) | [BR-CUT-012](../rules/cut.md#br-cut-012) |
| [`automatic mode offers a variant only when the regular plan is narrow`:161](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L161) | o‘tdi [V09](../test-runs.md#v09) | [BR-CUT-012](../rules/cut.md#br-cut-012) |

## TST-0299

[`test/preparation_cutting_work_screen_test.dart`](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`worker swipes tabs, keeps the warehouse action, and reprints from QR`:92](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L92) | o‘tdi [V03](../test-runs.md#v03) | [BR-ACCESS-005](../rules/access.md#br-access-005) · [BR-CUT-004](../rules/cut.md#br-cut-004) · [BR-CUT-005](../rules/cut.md#br-cut-005) · [BR-CUT-006](../rules/cut.md#br-cut-006) · [BR-CUT-009](../rules/cut.md#br-cut-009) |

## TST-0300

[`test/preparation_formula_catalog_test.dart`](../../../../accord_mobile_v2/test/preparation_formula_catalog_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`an account change clears formulas and discards an in-flight read`:732](../../../../accord_mobile_v2/test/preparation_formula_catalog_test.dart#L732) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-001](../rules/formula.md#br-formula-001) |

## TST-0301

[`test/preparation_formula_estimates_test.dart`](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`estimated kg display rounds hundredths without a false zero`:83](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L83) | o‘tdi [V01](../test-runs.md#v01) | [BR-FORMULA-007](../rules/formula.md#br-formula-007) |
| [`additives take their share of the finished mixture`:90](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L90) | o‘tdi [V01](../test-runs.md#v01) | [BR-FORMULA-007](../rules/formula.md#br-formula-007) |
| [`master recipe apportions the residual mass to all screws`:114](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L114) | o‘tdi [V01](../test-runs.md#v01) | [BR-FORMULA-007](../rules/formula.md#br-formula-007) |
| [`unavailable estimate keeps percentages and does not use overall order kg ($failed)`:173](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L173) | o‘tdi [V01](../test-runs.md#v01) | [BR-FORMULA-007](../rules/formula.md#br-formula-007) |

## TST-0302

[`test/preparation_formula_library_test.dart`](../../../../accord_mobile_v2/test/preparation_formula_library_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`both tabs reuse one snapshot and apply live patches across reconnects`:43](../../../../accord_mobile_v2/test/preparation_formula_library_test.dart#L43) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-001](../rules/formula.md#br-formula-001) |

## TST-0303

[`test/preparation_formula_orders_test.dart`](../../../../accord_mobile_v2/test/preparation_formula_orders_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`same formula name in two material scopes deletes only selected scope`:456](../../../../accord_mobile_v2/test/preparation_formula_orders_test.dart#L456) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-002](../rules/formula.md#br-formula-002) |
| [`orphan legacy formulas can be viewed, edited and deleted by exact identity`:500](../../../../accord_mobile_v2/test/preparation_formula_orders_test.dart#L500) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-002](../rules/formula.md#br-formula-002) |

## TST-0304

[`test/preparation_formula_reuse_test.dart`](../../../../accord_mobile_v2/test/preparation_formula_reuse_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`shared product picker searches complete recipes and reuses one in the target scope`:156](../../../../accord_mobile_v2/test/preparation_formula_reuse_test.dart#L156) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-006](../rules/formula.md#br-formula-006) |
| [`selection from an old account cannot be reused in the new account`:236](../../../../accord_mobile_v2/test/preparation_formula_reuse_test.dart#L236) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-006](../rules/formula.md#br-formula-006) |

## TST-0305

[`test/preparation_formula_start_test.dart`](../../../../accord_mobile_v2/test/preparation_formula_start_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`formula library management does not offer order receipt start`:132](../../../../accord_mobile_v2/test/preparation_formula_start_test.dart#L132) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-008](../rules/formula.md#br-formula-008) |

## TST-0306

[`test/preparation_formula_traceability_test.dart`](../../../../accord_mobile_v2/test/preparation_formula_traceability_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`formula receipt sends its recipe identity with the batch start`:46](../../../../accord_mobile_v2/test/preparation_formula_traceability_test.dart#L46) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-008](../rules/formula.md#br-formula-008) |
| [`print history displays the recipe frozen for the printed roll`:69](../../../../accord_mobile_v2/test/preparation_formula_traceability_test.dart#L69) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-008](../rules/formula.md#br-formula-008) |

## TST-0307

[`test/preparation_formula_variant_actions_test.dart`](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`long press renames the same variant for this order`:159](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart#L159) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-003](../rules/formula.md#br-formula-003) |
| [`deletion persists only for the selected order`:191](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart#L191) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-004](../rules/formula.md#br-formula-004) |
| [`account switch cannot remove a formula from the previous order`:248](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart#L248) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-004](../rules/formula.md#br-formula-004) |

## TST-0308

[`test/preparation_formula_variants_test.dart`](../../../../accord_mobile_v2/test/preparation_formula_variants_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`cancel creates nothing and uncertain creation retries the same request`:195](../../../../accord_mobile_v2/test/preparation_formula_variants_test.dart#L195) | o‘tdi [V02](../test-runs.md#v02) | [BR-FORMULA-003](../rules/formula.md#br-formula-003) |

## TST-0309

[`test/preparation_material_management_test.dart`](../../../../accord_mobile_v2/test/preparation_material_management_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`new seriyo is created in an assigned warehouse $assigned`:135](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L135) | o‘tdi [V02](../test-runs.md#v02) | [BR-PREP-008](../rules/prep.md#br-prep-008) |
| [`rename prefilled own material, duplicate=$duplicate`:212](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L212) | o‘tdi [V02](../test-runs.md#v02) | [BR-PREP-008](../rules/prep.md#br-prep-008) |
| [`three-dot warehouse editing uses exclusive choices, blocked=$blocked`:351](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L351) | o‘tdi [V02](../test-runs.md#v02) | [BR-PREP-009](../rules/prep.md#br-prep-009) |
| [`other role cannot list or mutate Tayyorlov materials: $role`:464](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L464) | o‘tdi [V02](../test-runs.md#v02) | [BR-PREP-008](../rules/prep.md#br-prep-008) |

## TST-0310

[`test/preparation_order_consumption_test.dart`](../../../../accord_mobile_v2/test/preparation_order_consumption_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`order consumption reviews only spendable Seriyo and retries the same command`:28](../../../../accord_mobile_v2/test/preparation_order_consumption_test.dart#L28) | o‘tdi [V01](../test-runs.md#v01) | [BR-PREP-014](../rules/prep.md#br-prep-014) |

## TST-0311

[`test/preparation_orders_list_test.dart`](../../../../accord_mobile_v2/test/preparation_orders_list_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`CPP apparatus mixes orders and formulas only in Barchasi`:1118](../../../../accord_mobile_v2/test/preparation_orders_list_test.dart#L1118) | o‘tdi [V03](../test-runs.md#v03) | [BR-CUT-001](../rules/cut.md#br-cut-001) |
| [`master permission rejection withdraws previously visible rows`:1577](../../../../accord_mobile_v2/test/preparation_orders_list_test.dart#L1577) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-002](../rules/prep.md#br-prep-002) |

## TST-0312

[`test/preparation_production_journal_test.dart`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`detail reads retain page limits and validate the returned identity`:229](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L229) | o‘tdi [V01](../test-runs.md#v01) | [BR-HISTORY-005](../rules/history.md#br-history-005) |
| [`order detail separates the planned lanes, shared parent and measured child`:265](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L265) | o‘tdi [V01](../test-runs.md#v01) | [BR-HISTORY-005](../rules/history.md#br-history-005) |
| [`notes and audience apply only to the selected rolls`:2084](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L2084) | o‘tdi [V01](../test-runs.md#v01) | [BR-HISTORY-007](../rules/history.md#br-history-007) |
| [`an unassigned batch note keeps its text when audience changes`:3027](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3027) | o‘tdi [V01](../test-runs.md#v01) | [BR-HISTORY-007](../rules/history.md#br-history-007) |
| [`order opens material, frozen recipe and produced roll QR`:3128](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3128) | o‘tdi [V01](../test-runs.md#v01) | [BR-HISTORY-006](../rules/history.md#br-history-006) |
| [`legacy output has an explicit unknown formula`:3240](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3240) | o‘tdi [V01](../test-runs.md#v01) | [BR-HISTORY-006](../rules/history.md#br-history-006) |
| [`production roll QR reprints the existing label (failure: $printFails)`:3396](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3396) | o‘tdi [V01](../test-runs.md#v01) | [BR-STOCK-015](../rules/stock.md#br-stock-015) |
| [`swiping between tabs keeps their pages and applies journal deltas`:3539](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3539) | o‘tdi [V01](../test-runs.md#v01) | [BR-SYNC-009](../rules/sync.md#br-sync-009) |
| [`late old-account results are discarded`:3662](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3662) | o‘tdi [V01](../test-runs.md#v01) | [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-SYNC-009](../rules/sync.md#br-sync-009) |

## TST-0313

[`test/preparation_scale_receipt_test.dart`](../../../../accord_mobile_v2/test/preparation_scale_receipt_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`explicit scale destination overrides saved default warehouse`:128](../../../../accord_mobile_v2/test/preparation_scale_receipt_test.dart#L128) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-011](../rules/prep.md#br-prep-011) |

## TST-0314

[`test/preparation_screw_shares_test.dart`](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`nested shares round once and require both levels to be valid`:72](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart#L72) | o‘tdi [V01](../test-runs.md#v01) | [BR-FORMULA-007](../rules/formula.md#br-formula-007) |
| [`three screw shares save as one recipe and survive reload (saved=$savedOnly)`:87](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart#L87) | o‘tdi [V01](../test-runs.md#v01) | [BR-FORMULA-005](../rules/formula.md#br-formula-005) |
| [`incomplete allocation hides every screw kg and failed save keeps the editor`:202](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart#L202) | o‘tdi [V01](../test-runs.md#v01) | [BR-FORMULA-005](../rules/formula.md#br-formula-005) |

## TST-0315

[`test/preparation_test.dart`](../../../../accord_mobile_v2/test/preparation_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`exact KG calculation shares ERP precision and rounding`:104](../../../../accord_mobile_v2/test/preparation_test.dart#L104) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-014](../rules/prep.md#br-prep-014) |
| [`receipt retry survives lost response and keeps request id`:116](../../../../accord_mobile_v2/test/preparation_test.dart#L116) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-015](../rules/prep.md#br-prep-015) |
| [`GScale simple receipt uses its isolated endpoint`:143](../../../../accord_mobile_v2/test/preparation_test.dart#L143) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-011](../rules/prep.md#br-prep-011) |
| [`receipt reversal uses its dedicated preparation endpoint`:161](../../../../accord_mobile_v2/test/preparation_test.dart#L161) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-013](../rules/prep.md#br-prep-013) |
| [`receipt history long press exposes cancellation action`:184](../../../../accord_mobile_v2/test/preparation_test.dart#L184) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-013](../rules/prep.md#br-prep-013) |
| [`insufficient stock response is displayed and is not left pending`:210](../../../../accord_mobile_v2/test/preparation_test.dart#L210) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-015](../rules/prep.md#br-prep-015) |
| [`pending commands are isolated by account`:228](../../../../accord_mobile_v2/test/preparation_test.dart#L228) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-015](../rules/prep.md#br-prep-015) |
| [`warehouse list and detail refresh automatically after kirim`:357](../../../../accord_mobile_v2/test/preparation_test.dart#L357) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-016](../rules/prep.md#br-prep-016) |
| [`parallel client saves are blocked and auth errors preserve retry state`:472](../../../../accord_mobile_v2/test/preparation_test.dart#L472) | o‘tdi [V03](../test-runs.md#v03) | [BR-PREP-015](../rules/prep.md#br-prep-015) |

## TST-0316

[`test/preparation_warehouse_management_test.dart`](../../../../accord_mobile_v2/test/preparation_warehouse_management_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`long press renames own child and refreshes selected warehouse`:89](../../../../accord_mobile_v2/test/preparation_warehouse_management_test.dart#L89) | o‘tdi [V02](../test-runs.md#v02) | [BR-PREP-010](../rules/prep.md#br-prep-010) |

## TST-0317

[`test/preparation_work_map_screen_test.dart`](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`cutting socket applies the shared Admin sequence edit and row deltas`:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31) | o‘tdi [V03](../test-runs.md#v03) | [BR-CUT-011](../rules/cut.md#br-cut-011) |
| [`master keeps the active roll fixed and saves the new pending order`:101](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L101) | o‘tdi [V03](../test-runs.md#v03) | [BR-CUT-003](../rules/cut.md#br-cut-003) · [BR-CUT-007](../rules/cut.md#br-cut-007) |

## TST-0318

[`test/preparation_workers_screen_test.dart`](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`preparation creates a worker and sets up login from the profile`:23](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L23) | o‘tdi [V02](../test-runs.md#v02) | [BR-PREP-004](../rules/prep.md#br-prep-004) · [BR-PREP-005](../rules/prep.md#br-prep-005) · [BR-PREP-006](../rules/prep.md#br-prep-006) |
| [`admin attaches an existing worker from the preparation teams tab`:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250) | o‘tdi [V02](../test-runs.md#v02) | [BR-PREP-007](../rules/prep.md#br-prep-007) |

## TST-0319

[`test/private_live_ticket_test.dart`](../../../../accord_mobile_v2/test/private_live_ticket_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`each connect to $route uses a fresh ticket and preserves all filters`:42](../../../../accord_mobile_v2/test/private_live_ticket_test.dart#L42) | bajarilishi tasdiqlanmadi | [BR-SYNC-003](../rules/sync.md#br-sync-003) |
| [`upgrade 401 gets one fresh ticket (denied again = $deniedAgain)`:72](../../../../accord_mobile_v2/test/private_live_ticket_test.dart#L72) | bajarilishi tasdiqlanmadi | [BR-SYNC-003](../rules/sync.md#br-sync-003) |
| [`a changed account is not logged out by an older ticket request`:118](../../../../accord_mobile_v2/test/private_live_ticket_test.dart#L118) | bajarilishi tasdiqlanmadi | [BR-SYNC-003](../rules/sync.md#br-sync-003) |

## TST-0320

[`test/production_combo_test.dart`](../../../../accord_mobile_v2/test/production_combo_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`combo revision and ordered output SKUs survive template/map JSON and copies`:130](../../../../accord_mobile_v2/test/production_combo_test.dart#L130) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-008](../rules/plan.md#br-plan-008) |
| [`local combo freshness ignores quantity and row ids, preserves physical layout`:154](../../../../accord_mobile_v2/test/production_combo_test.dart#L154) | o‘tdi [V07](../test-runs.md#v07) | [BR-PLAN-006](../rules/plan.md#br-plan-006) |

## TST-0321

[`test/production_map_pending_move_test.dart`](../../../../accord_mobile_v2/test/production_map_pending_move_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`pending move: HTTP sends only the selected order and canonical apparatus`:126](../../../../accord_mobile_v2/test/production_map_pending_move_test.dart#L126) | o‘tdi [V01](../test-runs.md#v01) | [BR-MAP-010](../rules/map.md#br-map-010) |

## TST-0322

[`test/production_order_calculation_test.dart`](../../../../accord_mobile_v2/test/production_order_calculation_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`an explicit link wins over suffix, code and product matching`:33](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L33) | o‘tdi [V01](../test-runs.md#v01) | [BR-CALC-004](../rules/calc.md#br-calc-004) |
| [`product matching respects the half millimeter width tolerance`:42](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L42) | o‘tdi [V01](../test-runs.md#v01) | [BR-CALC-004](../rules/calc.md#br-calc-004) |
| [`stored weight and length take precedence over template values`:48](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L48) | o‘tdi [V01](../test-runs.md#v01) | [BR-CALC-004](../rules/calc.md#br-calc-004) |
| [`a map with no usable dimensions creates no remote request`:64](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L64) | o‘tdi [V01](../test-runs.md#v01) | [BR-CALC-004](../rules/calc.md#br-calc-004) |

## TST-0323

[`test/production_queue_warm_runtime_test.dart`](../../../../accord_mobile_v2/test/production_queue_warm_runtime_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`logout cancels warm socket and clears account data`:295](../../../../accord_mobile_v2/test/production_queue_warm_runtime_test.dart#L295) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |
| [`accounts without queue access cause no preload`:311](../../../../accord_mobile_v2/test/production_queue_warm_runtime_test.dart#L311) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |

## TST-0324

[`test/production_snapshot_store_test.dart`](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart)

| Nom va manba satri | Natija | Qoida |
|---|---|---|
| [`fresh store instance restores exact baseline from native disk`:86](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L86) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |
| [`server, account, permission and query identities remain isolated`:116](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L116) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |
| [`expiry and backwards clocks safely discard old baseline`:146](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L146) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |
| [`corrupt, truncated and unknown-schema entries safely miss`:163](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L163) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |
| [`logout clear defeats an in-flight save and queued stale saves`:266](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L266) | o‘tdi [V10](../test-runs.md#v10) | [BR-SYNC-013](../rules/sync.md#br-sync-013) |
