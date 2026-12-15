# Start va skanni qaytarish · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-cancel) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/cancel.md) · [Kirish va SQL](../trace/cancel.md) · [Sinovlar](../coverage/cancel.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-CANCEL-001

[BR-CANCEL-001](../rules/cancel.md#br-cancel-001) Cancel Start · **CONFLICT** · qisman · PG bajarilmagan

- [`tests/cancel_start.rs:232`](../../../tests/cancel_start.rs#L232) `all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely` — ishga tushirilmadi, ignore
- [`tests/cancel_start.rs:310`](../../../tests/cancel_start.rs#L310) `later_work_stale_resources_and_missing_checkpoints_cannot_be_undone` — ishga tushirilmadi, ignore
- [`tests/cancel_start/http.rs:16`](../../../tests/cancel_start/http.rs#L16) `endpoint_requires_worker_authority_and_rejects_client_metrics` — ishga tushirilmadi, ignore
- [`test/cancel_start_api_test.dart:103`](../../../../accord_mobile_v2/test/cancel_start_api_test.dart#L103) `another worker cannot submit the checkpoint` — o‘tdi [V01](../test-runs.md#v01)
- [`test/cancel_start_api_test.dart:109`](../../../../accord_mobile_v2/test/cancel_start_api_test.dart#L109) `late success cannot cross an account change` — o‘tdi [V01](../test-runs.md#v01)
- [`test/admin_production_map_cancel_start_test_part.dart:55`](../../../../accord_mobile_v2/test/admin_production_map_cancel_start_test_part.dart#L55) `cancel start returns WIP through long press on $station` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_cancel_start_test_part.dart:97`](../../../../accord_mobile_v2/test/admin_production_map_cancel_start_test_part.dart#L97) `cancel start is hidden for $scenario` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_cancel_start_test_part.dart:115`](../../../../accord_mobile_v2/test/admin_production_map_cancel_start_test_part.dart#L115) `cancel start reconciles rejection or a lost response: lost=$lost` — o‘tdi [V02](../test-runs.md#v02)
- [`test/cancel_start_api_test.dart:85`](../../../../accord_mobile_v2/test/cancel_start_api_test.dart#L85) `cancel sends only scoped session authority, without output data` — o‘tdi [V01](../test-runs.md#v01)

**Given** bir ref ikki rolga tegishli, token bir xil

**When** rol almashib cancel yuboriladi

**Then** ref va role tekshiruvlari farqi qayd qilinadi

## BR-CANCEL-002

[BR-CANCEL-002](../rules/cancel.md#br-cancel-002) Checkpoint solishtirish · **IMPLEMENTED** · qisman · istisno qisman

- [`tests/cancel_start/scanned_wip.rs:96`](../../../tests/cancel_start/scanned_wip.rs#L96) `rezka_settings_changes_allow_both_unused_start_rollbacks` — ishga tushirilmadi, ignore
- [`src/db/postgres_production_map/wip_route_tests.rs:239`](../../../src/db/postgres_production_map/wip_route_tests.rs#L239) `postgres_flexo_lak_confirms_only_current_rolls_once` — DB testi bajarilmadi

Ushbu PG testida [tanlab laklashni yoqish](../../../src/db/postgres_production_map/wip_route_tests.rs#L384) checkpointga mos. [Eski node sarlavhasini almashtirish](../../../src/db/postgres_production_map/wip_route_tests.rs#L389) mos kelmaydi. Bajarilgan test sifatida hisoblanmadi.

**Given** include_bobina_in_net yolg‘iz o‘zgargan

**When** har ikki qaytarish yo‘li alohida sinaladi

**Then** flag qoladi, boshqa shartlar mos bo‘lsa ruxsat

## BR-CANCEL-003

[BR-CANCEL-003](../rules/cancel.md#br-cancel-003) Resursni tiklash · **IMPLEMENTED** · qisman · parallel holat yo‘q

- [`tests/cancel_start/resources.rs:99`](../../../tests/cancel_start/resources.rs#L99) `raw_material_claims_restore_atomically_and_repeat_usage_is_audited` — ishga tushirilmadi, ignore
- [`tests/cancel_start/resources.rs:186`](../../../tests/cancel_start/resources.rs#L186) `opening_wip_keeps_its_original_label_quantity_and_history` — ishga tushirilmadi, ignore
- [`tests/cancel_start/scanned_wip.rs:5`](../../../tests/cancel_start/scanned_wip.rs#L5) `scanned_wip_opening_input_returns_original_qr_quantity_and_intake` — ishga tushirilmadi, ignore

**Given** ikki stockdan bittasiga yangi event tushdi

**When** cancel yuborildi

**Then** ikkalasi ham qaytarilmaydi, usage_cancelled yozilmaydi

## BR-CANCEL-004

[BR-CANCEL-004](../rules/cancel.md#br-cancel-004) Skan tarixini o‘qish · **IMPLEMENTED** · qisman · rollar qisman

- [`tests/cancel_start/scanned_wip.rs:362`](../../../tests/cancel_start/scanned_wip.rs#L362) `scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs` — ishga tushirilmadi, ignore
- [`test/admin_production_map_scanned_wip_test_part.dart:111`](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L111) `scanned WIP history loads only from header button on $station` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_scanned_wip_test_part.dart:192`](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L192) `scanned WIP read failure retries independently of the order sheet` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_scanned_wip_test_part.dart:214`](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L214) `scanned WIP button is absent for printing` — o‘tdi [V02](../test-runs.md#v02)

**Given** xuddi shu apparat ikki bosqichda

**When** ikkinchi stage bilan birinchi skan so‘raladi

**Then** birinchi bosqich tokeni ikkinchisiga o‘tmaydi

## BR-CANCEL-005

[BR-CANCEL-005](../rules/cancel.md#br-cancel-005) Bitta rulonni qaytarish · **IMPLEMENTED** · qisman · parallel holat yo‘q

- [`tests/cancel_start/scanned_wip.rs:54`](../../../tests/cancel_start/scanned_wip.rs#L54) `scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` — ishga tushirilmadi, ignore
- [`tests/cancel_start/scanned_wip.rs:184`](../../../tests/cancel_start/scanned_wip.rs#L184) `scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` — ishga tushirilmadi, ignore
- [`tests/cancel_start/scanned_wip.rs:268`](../../../tests/cancel_start/scanned_wip.rs#L268) `scanned_wip_output_blocks_both_history_action_and_stale_return_without_partial_changes` — ishga tushirilmadi, ignore
- [`tests/cancel_start/scanned_wip.rs:316`](../../../tests/cancel_start/scanned_wip.rs#L316) `scanned_wip_can_return_new_unused_input_after_an_earlier_input_produced_output` — ishga tushirilmadi, ignore
- [`test/admin_production_map_scanned_wip_test_part.dart:144`](../../../../accord_mobile_v2/test/admin_production_map_scanned_wip_test_part.dart#L144) `scanned WIP long press returns only untouched input on $station lost=$lost` — o‘tdi [V02](../test-runs.md#v02)

**Given** token olingan va shu manbadan kadr commit bo‘ldi

**When** eski token bilan return

**Then** yangi kadr, input va boshqa linklar o‘zgarmaydi

## BR-CANCEL-006

[BR-CANCEL-006](../rules/cancel.md#br-cancel-006) Oxirgi skanni qaytarish · **IMPLEMENTED** · qisman · istisno qisman

- [`tests/cancel_start/scanned_wip.rs:184`](../../../tests/cancel_start/scanned_wip.rs#L184) `scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` — ishga tushirilmadi, ignore
- [`tests/cancel_start/scanned_wip.rs:268`](../../../tests/cancel_start/scanned_wip.rs#L268) `scanned_wip_output_blocks_both_history_action_and_stale_return_without_partial_changes` — ishga tushirilmadi, ignore

**Given** output yo‘q lekin o‘qish revision 2

**When** oxirgi input so‘raladi

**Then** qaytarish tokeni berilmaydi
