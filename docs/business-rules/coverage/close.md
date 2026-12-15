# Yopish va qayta ochish · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-close) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/close.md) · [Kirish va SQL](../trace/close.md) · [Sinovlar](../coverage/close.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-CLOSE-001

[BR-CLOSE-001](../rules/close.md#br-close-001) Reopen preview · **IMPLEMENTED** · qisman · PG bajarilmagan

- [`tests/work_reactivation.rs:531`](../../../tests/work_reactivation.rs#L531) `reactivation_rejects_stale_unassigned_busy_and_final_closure` — ishga tushirilmadi, ignore
- [`tests/work_reactivation/continuation.rs:321`](../../../tests/work_reactivation/continuation.rs#L321) `assigned_worker_can_reactivate_another_workers_completion_with_requester_bound_token` — ishga tushirilmadi, ignore
- [`test/work_reactivation_api_test.dart:52`](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L52) `reactivation retains exact preview identity and token: $batchId` — o‘tdi [V01](../test-runs.md#v01)
- [`test/work_reactivation_api_test.dart:94`](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L94) `reactivation denial cannot yield executable target: $reason` — o‘tdi [V01](../test-runs.md#v01)
- [`test/admin_production_map_reactivation_test_part.dart:196`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_test_part.dart#L196) `assigned next shift can reopen completed work on $station` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_reactivation_test_part.dart:240`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_test_part.dart#L240) `completed reactivation requires exact confirmation on $station` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_reactivation_test_part.dart:330`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_test_part.dart#L330) `completed reactivation explains and blocks $denial on $station` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_reactivation_test_part.dart:417`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_test_part.dart#L417) `completed WIP duplicate long press requests one pending preview on $station` — o‘tdi [V02](../test-runs.md#v02)

**Given** M preview oldi va A ham assigned

**When** A M tokeni bilan yuboradi

**Then** eski target ishlamaydi, A yangi preview olishi kerak

## BR-CLOSE-002

[BR-CLOSE-002](../rules/close.md#br-close-002) Reopen · **IMPLEMENTED** · qisman · parallel holat yo‘q

- [`tests/work_reactivation.rs:390`](../../../tests/work_reactivation.rs#L390) `reactivation_preserves_history_reserves_wip_and_retries_once` — ishga tushirilmadi, ignore
- [`tests/work_reactivation.rs:603`](../../../tests/work_reactivation.rs#L603) `reactivation_compensates_material_consumption_without_duplicate_stock` — ishga tushirilmadi, ignore
- [`tests/work_reactivation.rs:930`](../../../tests/work_reactivation.rs#L930) `http_reactivation_retry_after_another_completion_acknowledges_original_receipt` — ishga tushirilmadi, ignore
- [`test/work_reactivation_api_test.dart:157`](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L157) `reactivation write failure is not replayed: $status` — o‘tdi [V01](../test-runs.md#v01)
- [`test/work_reactivation_api_test.dart:127`](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L127) `reactivation target is bound to preview account` — o‘tdi [V01](../test-runs.md#v01)
- [`test/work_reactivation_api_test.dart:141`](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L141) `reactivation discards preview received after an account switch` — o‘tdi [V01](../test-runs.md#v01)
- [`test/work_reactivation_api_test.dart:176`](../../../../accord_mobile_v2/test/work_reactivation_api_test.dart#L176) `reactivation rejects training and test mode without requests` — o‘tdi [V01](../test-runs.md#v01)

**Given** bir completiondan ikki shaxs alohida preview oldi

**When** ikkisi reopen qiladi

**Then** birgina continuation yangi Paused holatiga o‘tadi, ikkinchi shaxsning eski preview si bilan yana sessiya ochilmaydi va o‘sha material ikkinchi marta qaytarilmaydi

## BR-CLOSE-003

[BR-CLOSE-003](../rules/close.md#br-close-003) Reopen manbalarini ajratish · **IMPLEMENTED** · qisman · istisno qisman

- [`tests/work_reactivation.rs:768`](../../../tests/work_reactivation.rs#L768) `opening_wip_reactivation_validates_intake_status_and_exact_route` — ishga tushirilmadi, ignore
- [`tests/work_reactivation.rs:853`](../../../tests/work_reactivation.rs#L853) `cutting_continuation_records_frames_and_releases_previous_output_once` — ishga tushirilmadi, ignore
- [`tests/work_reactivation/continuation.rs:273`](../../../tests/work_reactivation/continuation.rs#L273) `lamination_downstream_claim_after_preview_does_not_invalidate_input_continuation` — ishga tushirilmadi, ignore
- [`tests/work_reactivation/continuation.rs:621`](../../../tests/work_reactivation/continuation.rs#L621) `lamination_zero_leftover_completion_requires_a_new_input_without_restoring_consumed_roll` — ishga tushirilmadi, ignore
- [`tests/work_reactivation/continuation.rs:800`](../../../tests/work_reactivation/continuation.rs#L800) `lamination_missing_remainder_evidence_reopens_inputless_without_reclaiming_old_stock` — ishga tushirilmadi, ignore

**Given** Rezka guruhi ichida faqat bitta output paddon receipt olgan

**When** boshqa batch orqali preview

**Then** bitta band kadr sababli butun guruh qayta ochishga yaroqsiz, hech bir erkin kadr uchun ham yangi rezerv yoki sessiya yo‘q

## BR-CLOSE-004

[BR-CLOSE-004](../rules/close.md#br-close-004) Reclose · **IMPLEMENTED** · qisman · rollar qisman

- [`tests/work_reactivation.rs:323`](../../../tests/work_reactivation.rs#L323) `rezka_master_can_reopen_and_reclose_eligible_cutting_work` — ishga tushirilmadi, ignore
- [`tests/work_reactivation/reclose.rs:5`](../../../tests/work_reactivation/reclose.rs#L5) `reclose_keeps_unfinished_stage_work_startable` — ishga tushirilmadi, ignore
- [`tests/work_reactivation/reclose.rs:76`](../../../tests/work_reactivation/reclose.rs#L76) `reclose_preserves_report_only_astatka_but_rejects_legacy_new_output` — ishga tushirilmadi, ignore
- [`test/work_reactivation_reclose_api_test.dart:63`](../../../../accord_mobile_v2/test/work_reactivation_reclose_api_test.dart#L63) `reclose accepts the Rezka master who owns the continuation` — o‘tdi [V01](../test-runs.md#v01)
- [`test/work_reactivation_reclose_api_test.dart:147`](../../../../accord_mobile_v2/test/work_reactivation_reclose_api_test.dart#L147) `lost reclose response is not replayed` — o‘tdi [V01](../test-runs.md#v01)
- [`test/admin_production_map_reactivation_reclose_test_part.dart:179`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L179) `ordinary finish recloses unstarted work without reports on $station, detail=$detail, lost=$lost` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_reactivation_reclose_test_part.dart:231`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L231) `ordinary finish cannot reclose after resume and another pause` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_reactivation_reclose_test_part.dart:284`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L284) `ordinary finish double tap sends one reclose without reports` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_reactivation_reclose_test_part.dart:307`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L307) `ordinary finish does not reclose after account switch` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_production_map_reactivation_reclose_test_part.dart:377`](../../../../accord_mobile_v2/test/admin_production_map_reactivation_reclose_test_part.dart#L377) `stale reclose is refreshed without write replay` — o‘tdi [V02](../test-runs.md#v02)

**Given** master ochdi, apparatga boshqa master biriktirilgan

**When** ikkinchi master birinchining reclose tokenini ishlatadi

**Then** rad, birinchi continuation paused qoladi

## BR-CLOSE-005

[BR-CLOSE-005](../rules/close.md#br-close-005) Natijasiz yopish so‘rovi · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`src/http/admin_route_tests/completion_requests.rs:4`](../../../src/http/admin_route_tests/completion_requests.rs#L4) `queue_complete_without_output_creates_admin_completion_request` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:291`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L291) `queue_decision_routes_explained_missing_output_to_admin_completion` — o‘tdi [E29](../test-runs.md#e29)

**Tayanch natijasi** So‘rov ochilganda navbat in_progress, batch yo‘q va boshqaruv ro‘yxatida ishchi izohi bor. [`tekshiruv`:78](../../../src/http/admin_route_tests/completion_requests.rs#L78) · [`tekshiruv`:82](../../../src/http/admin_route_tests/completion_requests.rs#L82) · [`tekshiruv`:111](../../../src/http/admin_route_tests/completion_requests.rs#L111)

**Given** biriktirilgan Rezka masteri in_progress holatida, faol freeze yo‘q

**When** ramkasiz va miqdorsiz oddiy Complete ni completion_request_note bilan yuboradi

**Then** HTTP 400 va rezka_progress_metrics_required, yangi completion request yoki batch yo‘q, holat in_progress

## BR-CLOSE-006

[BR-CLOSE-006](../rules/close.md#br-close-006) Yopish qarori · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/completion_requests.rs:246`](../../../src/http/admin_route_tests/completion_requests.rs#L246) `admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/completion_rejections.rs:4`](../../../src/http/admin_route_tests/completion_rejections.rs#L4) `admin_rejects_zero_output_completion_request_and_notifies_worker` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:92`](../../../src/core/production_map/stage_execution_tests.rs#L92) `approved_zero_output_closes_only_its_execution_without_a_production_report` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Admin tasdig‘ida navbat completed, qaror egasi admin, material consumed. [`tekshiruv`:392](../../../src/http/admin_route_tests/completion_requests.rs#L392) · [`tekshiruv`:399](../../../src/http/admin_route_tests/completion_requests.rs#L399) · [`tekshiruv`:437](../../../src/http/admin_route_tests/completion_requests.rs#L437)

**Given** bitta request_event_id bo‘yicha ikkita boshqaruvchi qaror sahifasini ochgan

**When** Approved tranzaksiyasi tugagach ikkinchi boshqaruvchi eski kartadan Rejected yuboradi

**Then** in_progress sharti endi bajarilmaydi, completed va birinchi qaror saqlanadi, ikkinchi material o‘tkazmasi yo‘q

## BR-CLOSE-007

[BR-CLOSE-007](../rules/close.md#br-close-007) Bosmada yechilgan rulon hisobini yopish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/http/admin_route_tests/queue_progress/bosma.rs:4`](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L4) `bosma_closing_http_keeps_output_and_persists_accounting` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:3030`](../../../src/core/production_map/tests/service_flow.rs#L3030) `bosma_closing_does_not_duplicate_or_reclaim_output_or_stop_another_order` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:3065`](../../../src/core/production_map/tests/service_flow.rs#L3065) `bosma_closing_rejects_resumed_stale_and_output_bearing_requests` — o‘tdi [E04](../test-runs.md#e04)
- [`test/admin_production_map_queue_snapshot_test_cases_resplit_part_03.dart:104`](../../../../accord_mobile_v2/test/admin_production_map_queue_snapshot_test_cases_resplit_part_03.dart#L104) `bosma closing control requires a paused output anchor` — o‘tdi [V10](../test-runs.md#v10)
- [`test/admin_raw_material_api_test.dart:62`](../../../../accord_mobile_v2/test/admin_raw_material_api_test.dart#L62) `bosma closing-only request sends anchor and accounting without output` — o‘tdi [V03](../test-runs.md#v03)

**Tayanch natijasi** Hisob yopilganda yangi miqdor nol, batch yo‘q, ayni HTTP so‘rovini takrorlash 400 beradi. [`tekshiruv`:44](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L44) · [`tekshiruv`:47](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L47) · [`tekshiruv`:51](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L51)

**Given** PostgreSQL sinov nusxasida paused Bosma uchun ikkita mijoz bir xil closing_output_batch_id ni o‘qigan

**When** birinchi mijoz Resume ni saqlaydi, ikkinchisining oldin tayyorlangan complete_without_output yozuvi shundan keyin qulf oladi

**Then** eski sessiya tekshiruvi yopishni rad etadi, Resume natijasi in_progress bo‘lib qoladi, takroriy chiqindi voqeasi va yangi batch yo‘q
