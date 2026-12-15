# Rezka natijalari · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-rezka) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/rezka.md) · [Kirish va SQL](../trace/rezka.md) · [Sinovlar](../coverage/rezka.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-REZKA-001

[BR-REZKA-001](../rules/rezka.md#br-rezka-001) Rezka kartasini tiklash · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/rezka_output_report.rs:216`](../../../src/http/admin_route_tests/rezka_output_report.rs#L216) `rezka_output_report_reads_only_the_active_card_and_preserves_saved_slots` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/rezka_output_report.rs:281`](../../../src/http/admin_route_tests/rezka_output_report.rs#L281) `rezka_output_report_rejects_unassigned_workers_before_card_reads` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/rezka_output_report.rs:304`](../../../src/http/admin_route_tests/rezka_output_report.rs#L304) `rezka_output_report_rejects_paused_frozen_missing_and_changed_cycles_as_conflicts` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/rezka_output_report.rs:362`](../../../src/http/admin_route_tests/rezka_output_report.rs#L362) `rezka_output_report_reads_one_legacy_input_for_missing_contained_kadr_count` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Hisobot active sessiya va tegishli siklni qaytaradi, javob no-store. [`tekshiruv`:225](../../../src/http/admin_route_tests/rezka_output_report.rs#L225) · [`tekshiruv`:231](../../../src/http/admin_route_tests/rezka_output_report.rs#L231) · [`tekshiruv`:234](../../../src/http/admin_route_tests/rezka_output_report.rs#L234)

**Given** read davomida biriktirish olib tashlandi

**When** oxirgi scope qayta tekshiriladi

**Then** tayinlovdan chiqqan xodimga saqlangan slotlar, faol sessiya va cycle ID qaytarilmaydi, o‘qish yangi huquq bilan yakunlanadi

## BR-REZKA-002

[BR-REZKA-002](../rules/rezka.md#br-rezka-002) Kadr yozish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs:219`](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L219) `single_rezka_frame_prints_without_paddon_and_replay_creates_nothing` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs:300`](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L300) `single_rezka_frame_local_issue_produces_neither_label_nor_wip` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs:318`](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L318) `single_rezka_frame_failed_commit_returns_no_prepared_label_or_saved_roll` — o‘tdi [E04](../test-runs.md#e04)
- [`test/rezka_output_report_api_test.dart:74`](../../../../accord_mobile_v2/test/rezka_output_report_api_test.dart#L74) `individual issue sends only note and restores a locked slot without QR` — o‘tdi [V02](../test-runs.md#v02)
- [`src/core/production_map/progress_session/merge_lineage_payload_tests.rs:92`](../../../src/core/production_map/progress_session/merge_lineage_payload_tests.rs#L92) `active_roll_sources_must_exist_in_lineage_and_include_current_input` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/progress_session/merge_lineage_payload_tests.rs:41`](../../../src/core/production_map/progress_session/merge_lineage_payload_tests.rs#L41) `lineage_rejects_two_active_inputs_and_duplicate_roll_sources` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/rezka_wip_completion_waste.rs:365`](../../../tests/rezka_wip_completion_waste.rs#L365) `wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` — o‘tdi [E05](../test-runs.md#e05)
- [`src/core/production_map/tests/service_flow.rs:263`](../../../src/core/production_map/tests/service_flow.rs#L263) `rezka_bobina_validation_checks_the_batch_before_persisting` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Saqlangan kadrni qayta yuborishda yangi batch va chop ro‘yxatlari bo‘sh, saqlangan natijalar soni bir. [`tekshiruv`:246](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L246) · [`tekshiruv`:247](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L247) · [`tekshiruv`:249](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L249)

**Given** ikki qurilmada bitta slot va boshqa o‘lchov

**When** birga record

**Then** birinchi saqlangan o‘lchovga bitta slot va bitta natija mos, ikkinchi turli qiymat cycle conflict oladi, ikkinchi QR yo‘q

## BR-REZKA-003

[BR-REZKA-003](../rules/rezka.md#br-rezka-003) Og‘ish ogohlantirishi · **VERIFIED** · funksiya chegaralari to‘liq

- **Tayanch** [`test/rezka_output_deviation_test.dart:6`](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L6) `reports omitted decimal and both deviation directions` — o‘tdi [V01](../test-runs.md#v01)
- [`test/rezka_output_deviation_test.dart:17`](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17) `accepts equal measurements and inclusive ten percent boundaries` — o‘tdi [V01](../test-runs.md#v01)
- [`test/rezka_output_deviation_test.dart:37`](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L37) `warns immediately outside either boundary at stored precision` — o‘tdi [V01](../test-runs.md#v01)
- [`test/rezka_output_deviation_test.dart:48`](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L48) `leaves invalid and missing measurements to form validation` — o‘tdi [V01](../test-runs.md#v01)
- [`test/rezka_output_deviation_test.dart:68`](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L68) `keeps extreme positive deviations finite for the warning display` — o‘tdi [V01](../test-runs.md#v01)
- [`src/core/production_map/progress_session/service_progress_correction.rs:324`](../../../src/core/production_map/progress_session/service_progress_correction.rs#L324) `reference_ignores_peremotka_even_when_previously_saved` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** 12.6 ga nisbatan 126 uchun +900%, 1.26 uchun −90% qaytadi. [`tekshiruv`:7](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L7) · [`tekshiruv`:11](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L11)

**Given** V2 kartada actual 100 va yagona yaroqli reference 100, reference boshqa xodim tomonidan 80 ga tuzatilgan

**When** yangi snapshot bilan o‘sha kartani qayta ochish

**Then** yangi reference 80 tanlansa +25% ko‘rinadi, eski 100 bo‘yicha yashirilgan ogohlantirish qaytmaydi

## BR-REZKA-004

[BR-REZKA-004](../rules/rezka.md#br-rezka-004) Rezka chiqindisini yakunlash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`tests/rezka_wip_completion_waste.rs:531`](../../../tests/rezka_wip_completion_waste.rs#L531) `intermediate_rezka_defers_waste_until_its_last_wip` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/rezka_wip_completion_waste.rs:536`](../../../tests/rezka_wip_completion_waste.rs#L536) `final_rezka_preserves_its_last_wip_waste_report` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/rezka_wip_completion_waste.rs:541`](../../../tests/rezka_wip_completion_waste.rs#L541) `intermediate_rezka_defers_waste_while_upstream_is_open` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/rezka_wip_completion_waste.rs:593`](../../../tests/rezka_wip_completion_waste.rs#L593) `next_roll_does_not_erase_or_repeat_issue_cycle_waste` — o‘tdi [E05](../test-runs.md#e05)
- [`src/http/admin_route_tests/queue_progress/rezka.rs:585`](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L585) `rezka_pause_records_quantities_without_waste_and_fans_out_frames` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:235`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L235) `queue_decision_requires_rezka_progress_metrics` — o‘tdi [E29](../test-runs.md#e29)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:254`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L254) `rezka_freeze_safe_stop_uses_the_core_complete_output_rule` — o‘tdi [E29](../test-runs.md#e29)

**Tayanch natijasi** Boshqa kirim borida navbat pending, hosilda chiqindi yo‘q. Oxirgi oraliq WIP da umumiy chiqindi so‘raladi. [`tekshiruv`:462](../../../tests/rezka_wip_completion_waste.rs#L462) · [`tekshiruv`:481](../../../tests/rezka_wip_completion_waste.rs#L481) · [`tekshiruv`:492](../../../tests/rezka_wip_completion_waste.rs#L492)

**Given** bir apparat ikki stage_node_id da, sog‘lom o‘lchovlar va to‘liq hisobot, biri oraliq, biri final

**When** ikkala holatda domen validatoriga total_waste = 0 uzatiladi

**Then** oraliq total_waste_only nolni saqlaydi, finaldagi oddiy musbat maydon validatsiyasi nolni rad etadi. Bu solishtirish HTTP izoh tarmog‘idan keyingi qatlamga tegishli

## BR-REZKA-005

[BR-REZKA-005](../rules/rezka.md#br-rezka-005) Rezka astatka · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/production_map/tests/service_flow_rezka_astatka.rs:4`](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L4) `rezka_astatka_uses_the_execution_stage_in_every_work_state` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_rezka_astatka.rs:282`](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) `rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_rezka_astatka.rs:337`](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337) `rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/rezka.rs:1942`](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L1942) `rezka_astatka_http_captures_session_and_replays_request` — o‘tdi [E04](../test-runs.md#e04)
- [`test/rezka_astatka_api_test.dart:186`](../../../../accord_mobile_v2/test/rezka_astatka_api_test.dart#L186) `full rezka report still requires all waste categories` — o‘tdi [V01](../test-runs.md#v01)

**Tayanch natijasi** Rezka bosqichi va chiqindi rejimi ayni ishga tegishli, o‘sha apparatning boshqa bosqichiga eski hisobot qo‘yilmaydi. [`tekshiruv`:70](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L70) · [`tekshiruv`:71](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L71) · [`tekshiruv`:83](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L83)

**Given** request_id ko‘p baytli va uzunligi V2 bilan Rustda farqli

**When** 128 bayt chegarasida yuboriladi

**Then** client va server uzunlik farqi qayd qilinadi

## BR-REZKA-006

[BR-REZKA-006](../rules/rezka.md#br-rezka-006) Astatka takrorini solishtirish · **CONFLICT** · qisman · juft test yo‘q

- [`src/core/production_map/tests/service_flow_rezka_astatka.rs:282`](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) `rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` — o‘tdi [E04](../test-runs.md#e04)
- [`test/rezka_astatka_api_test.dart:115`](../../../../accord_mobile_v2/test/rezka_astatka_api_test.dart#L115) `rezka astatka snapshot binds session and reconciles saved receipt` — o‘tdi [V01](../test-runs.md#v01)

**Given** bir ID da total 1 bilan hisobot bor

**When** shu ID da total 2 yuboriladi

**Then** ERP rad, TestMode avvalgi report, har ikkala omborda bittadan yozuv
