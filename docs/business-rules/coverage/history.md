# Tarix va jurnallar · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-history) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/history.md) · [Kirish va SQL](../trace/history.md) · [Sinovlar](../coverage/history.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-HISTORY-001

[BR-HISTORY-001](../rules/history.md#br-history-001) Kunlik ish tarixi · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/rezka_master.rs:14`](../../../src/http/admin_route_tests/rezka_master.rs#L14) `rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` — o‘tdi [E03](../test-runs.md#e03)
- [`test/aparatchi_daily_work_test.dart:54`](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart#L54) `Rezka master loads and pages team output for the selected day` — o‘tdi [V08](../test-runs.md#v08)
- [`test/aparatchi_daily_work_test.dart:153`](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart#L153) `personal daily history reads every page within the Tashkent day` — o‘tdi [V08](../test-runs.md#v08)
- [`test/aparatchi_daily_work_test.dart:204`](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart#L204) `overnight WIPs include midnight in Tashkent, excluding next day` — o‘tdi [V08](../test-runs.md#v08)
- [`tests/resume_re_pause.rs:212`](../../../tests/resume_re_pause.rs#L212) `wip_production_times_survive_session_updates_and_all_history_reads` — ishga tushirilmadi, ignore

**Tayanch natijasi** Birinchi sahifaning b-anis kursori keyingi a-other natijasiga olib boradi, oxirida yangi kursor yo‘q. [`tekshiruv`:56](../../../src/http/admin_route_tests/rezka_master.rs#L56) · [`tekshiruv`:62](../../../src/http/admin_route_tests/rezka_master.rs#L62) · [`tekshiruv`:63](../../../src/http/admin_route_tests/rezka_master.rs#L63)

**Given** 26 soat va 26 soat + 1 soniya

**When** team history o‘qiladi

**Then** birinchisi chegarada o‘tadi, ikkinchisi rad

## BR-HISTORY-002

[BR-HISTORY-002](../rules/history.md#br-history-002) Output statistikasi · **VERIFIED** · qisman · PG bajarilmagan

- **Tayanch** [`src/http/admin_route_tests/output_stats.rs:116`](../../../src/http/admin_route_tests/output_stats.rs#L116) `output_stats_authentication_and_scope_are_isolated_per_request` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/output_stats.rs:162`](../../../src/http/admin_route_tests/output_stats.rs#L162) `output_stats_rejects_bad_queries_and_mutating_methods_before_store_access` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/output_stats/tests.rs:21`](../../../src/core/production_map/output_stats/tests.rs#L21) `local_midnight_and_monday_boundaries_are_exclusive` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/output_stats/tests.rs:46`](../../../src/core/production_map/output_stats/tests.rs#L46) `spring_gap_and_fall_repetition_preserve_real_hour_offsets` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/postgres_production_map/output_stats/tests.rs:170`](../../../src/db/postgres_production_map/output_stats/tests.rs#L170) `output_stats_postgres_contracts` — ishga tushirilmadi, ignore
- [`src/core/production_map/output_stats/tests.rs:69`](../../../src/core/production_map/output_stats/tests.rs#L69) `day_and_week_use_calendar_duration_through_dst` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/output_stats/tests.rs:91`](../../../src/core/production_map/output_stats/tests.rs#L91) `half_hour_shifts_and_skipped_dates_have_no_gaps_or_overlap` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/output_stats/tests.rs:123`](../../../src/core/production_map/output_stats/tests.rs#L123) `partial_and_future_buckets_are_explicit` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/output_stats.rs:210`](../../../src/http/admin_route_tests/output_stats.rs#L210) `output_stats_map_manage_uses_existing_global_read_permission` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/output_stats.rs:195`](../../../src/http/admin_route_tests/output_stats.rs#L195) `output_stats_unsupported_store_returns_error_instead_of_empty_success` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Rad etilgan o‘qish store ga bormaydi, ruxsatli statistika no-store, doirasiz so‘rov 403 qaytaradi. [`tekshiruv`:133](../../../src/http/admin_route_tests/output_stats.rs#L133) · [`tekshiruv`:141](../../../src/http/admin_route_tests/output_stats.rs#L141) · [`tekshiruv`:157](../../../src/http/admin_route_tests/output_stats.rs#L157)

**Given** bir batch ikki paddon tarixida va correction bor

**When** kunlik hisobot

**Then** bitta batch, tuzatilgan gross, noma’lum tara null

## BR-HISTORY-003

[BR-HISTORY-003](../rules/history.md#br-history-003) Bosqich ishtirokchilari · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`src/core/production_map/participants.rs:217`](../../../src/core/production_map/participants.rs#L217) `stage_participants_distinguishes_starter_handoff_and_current_work` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/participants.rs:252`](../../../src/core/production_map/participants.rs#L252) `stage_participants_only_include_legacy_records_when_machine_is_unambiguous` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_pages.rs:10`](../../../src/http/admin_route_tests/order_pages.rs#L10) `stage_participants_is_admin_only_and_scoped_to_the_order_stage` — o‘tdi [E27](../test-runs.md#e27)

**Tayanch natijasi** Boshlagan, topshirgan va hozir ishlayotgan shaxslar bitta yozuvga qo‘shilmaydi, uch ishtirokchi ajratiladi. [`tekshiruv`:239](../../../src/core/production_map/participants.rs#L239) · [`tekshiruv`:240](../../../src/core/production_map/participants.rs#L240) · [`tekshiruv`:244](../../../src/core/production_map/participants.rs#L244)

**Given** brigaderda BrigaderAccess mavjud, nomlangan admin grant yo‘q, order va stage yaroqli

**When** stage-participants GET, keyin BrigaderAccess olib tashlanib takrorlanadi

**Then** birinchi urinish admin workspace orqali o‘tadi, ikkinchisi grant bo‘lmasa 403

## BR-HISTORY-004

[BR-HISTORY-004](../rules/history.md#br-history-004) Jarayon auditi · **VERIFIED** · qisman

- **Tayanch** [`src/core/production_map/tests/audit.rs:13`](../../../src/core/production_map/tests/audit.rs#L13) `production_workflow_audit_reports_duplicate_qr_and_unknown_order_batch` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:892`](../../../src/core/production_map/tests/order_control.rs#L892) `closed_order_logs_include_freeze_lifecycle_events` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_pages.rs:871`](../../../src/http/admin_route_tests/order_pages.rs#L871) `admin_order_pages_audit_keeps_global_counts_and_pages_findings` — o‘tdi [E27](../test-runs.md#e27)

**Tayanch natijasi** Audit umumiy ok ni false qiladi, dublikat QR va buyurtmasi topilmagan batch alohida buzilish sifatida qaytadi. [`tekshiruv`:42](../../../src/core/production_map/tests/audit.rs#L42) · [`tekshiruv`:43](../../../src/core/production_map/tests/audit.rs#L43) · [`tekshiruv`:51](../../../src/core/production_map/tests/audit.rs#L51)

**Given** 201 ta yopilgan ish, eng eski ishda ikki batch bir xil QR bilan saqlangan

**When** admin closed-orders va audit ni alohida o‘qiydi

**Then** closed-orders ko‘pi bilan 200 ta ish. Audit QR guruhini qaytaradi, kod va batchlar o‘qishdan keyin o‘zgarmaydi

## BR-HISTORY-005

[BR-HISTORY-005](../rules/history.md#br-history-005) Tayyorlov jurnalini guruhlash · **IMPLEMENTED** · qisman · PG bajarilmagan

- [`tests/preparation_production_journal.rs:21`](../../../tests/preparation_production_journal.rs#L21) `journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` — ishga tushirilmadi, ignore
- [`test/preparation_production_journal_test.dart:229`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L229) `detail reads retain page limits and validate the returned identity` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_production_journal_test.dart:265`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L265) `order detail separates the planned lanes, shared parent and measured child` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_production_journal_test.dart:3662`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3662) `late old-account results are discarded` — o‘tdi [V01](../test-runs.md#v01)

**Given** bir batch joriy va arxivda, boshqa master ham xuddi shu orderda

**When** paging bilan uch ko‘rinish olinadi

**Then** joriy batch arxiv nusxasidan ustun, ayni rulon bir marta sanaladi. Boshqa master rulonlari ro‘yxat, order va batch miqdorlariga kirmaydi

## BR-HISTORY-006

[BR-HISTORY-006](../rules/history.md#br-history-006) Tarixiy netto · **IMPLEMENTED** · qisman · nol tekshiruvi yetishmaydi

- [`tests/preparation_production_journal.rs:21`](../../../tests/preparation_production_journal.rs#L21) `journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` — ishga tushirilmadi, ignore
- [`test/preparation_production_journal_test.dart:3128`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3128) `order opens material, frozen recipe and produced roll QR` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_production_journal_test.dart:3240`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3240) `legacy output has an explicit unknown formula` — o‘tdi [V01](../test-runs.md#v01)

**Given** event 0, print 7 va keyingi receipt 9

**When** jurnal uch marta, keyin event va print navbat bilan null

**Then** uchala o‘qishda bir xil barcode uchun netto ketma-ket 0, 7 va 9. Birinchi o‘qishdagi 0 mavjud qiymat sifatida olinadi, printdan 7 qo‘yilmaydi

## BR-HISTORY-007

[BR-HISTORY-007](../rules/history.md#br-history-007) Jurnal izohlarini yozish · **IMPLEMENTED** · qisman · rollar qisman

- [`tests/preparation_production_journal.rs:21`](../../../tests/preparation_production_journal.rs#L21) `journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` — ishga tushirilmadi, ignore
- [`test/preparation_production_journal_test.dart:2084`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L2084) `notes and audience apply only to the selected rolls` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_production_journal_test.dart:3027`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3027) `an unassigned batch note keeps its text when audience changes` — o‘tdi [V01](../test-runs.md#v01)

**Given** ikkala master o‘z ulushi bo‘lgan bitta ishni ko‘radi, ikkala auditoriya mos

**When** birinchi master order va o‘z batch izohini saqlaydi, ikkinchisi order va o‘z batch izohini o‘qiydi

**Then** order_id ga yozilgan umumiy matn ko‘rinadi, birinchi masterning owner_ref li batch izohi ikkinchisining batchiga o‘tmaydi

## BR-HISTORY-008

[BR-HISTORY-008](../rules/history.md#br-history-008) Skan izohini ko‘rsatish · **VERIFIED** · qisman · rollar qisman

- [`tests/preparation_production_journal.rs:21`](../../../tests/preparation_production_journal.rs#L21) `journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` — ishga tushirilmadi, ignore
- **Tayanch** [`src/http/admin_route_tests/preparation.rs:4`](../../../src/http/admin_route_tests/preparation.rs#L4) `scanned_preparation_notes_allow_rezka_roles_without_granting_note_edits` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/preparation.rs:34`](../../../src/http/admin_route_tests/preparation.rs#L34) `preparation_receipt_reprint_and_scanned_note_visibility_are_scoped` — DB testi bajarilmadi
- [`test/admin_production_map_worker_qr_window_test_part.dart:259`](../../../../accord_mobile_v2/test/admin_production_map_worker_qr_window_test_part.dart#L259) `${role.name} sees preparation notes from a scanned roll` — o‘tdi [V02](../test-runs.md#v02)

**Tayanch natijasi** Skan izohini olish autentifikatsiya va rolga bog‘liq, ushbu o‘qish yozish huquqini ochmaydi. [`tekshiruv`:15](../../../src/http/admin_route_tests/preparation.rs#L15) · [`tekshiruv`:19](../../../src/http/admin_route_tests/preparation.rs#L19) · [`tekshiruv`:28](../../../src/http/admin_route_tests/preparation.rs#L28)

**Given** shu worker Rezka assignmentini yo‘qotdi

**When** avvalgi barcode yana skan qilindi

**Then** umumiy skan huquqi saqlansa ham sobiq RezkaWorker uchun Rezka auditoriyasi matni va shu matn reviziyasi ochilmaydi

## BR-HISTORY-009

[BR-HISTORY-009](../rules/history.md#br-history-009) Bosma astatka · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/queue_progress/bosma_astatka.rs:16`](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L16) `bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/tests/bosma_astatka.rs:6`](../../../src/db/tests/bosma_astatka.rs#L6) `bosma_astatka_postgres_roundtrip_without_production_output` — DB testi bajarilmadi
- [`test/waste_bins_test.dart:480`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L480) `Bosma astatka keeps one request key across an uncertain retry` — o‘tdi [V02](../test-runs.md#v02)
- [`src/core/production_map/tests/service_flow.rs:3030`](../../../src/core/production_map/tests/service_flow.rs#L3030) `bosma_closing_does_not_duplicate_or_reclaim_output_or_stop_another_order` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:3065`](../../../src/core/production_map/tests/service_flow.rs#L3065) `bosma_closing_rejects_resumed_stale_and_output_bearing_requests` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/bosma.rs:4`](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L4) `bosma_closing_http_keeps_output_and_persists_accounting` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Takroriy Bosma astatka bir xil hisobotni beradi, ish holati va chop soni saqlanadi. [`tekshiruv`:207](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L207) · [`tekshiruv`:212](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L212) · [`tekshiruv`:213](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L213)

**Given** reopen qilingan paused, faqat bo‘yoq va chiqindi bor

**When** hisobot, keyin musbat bobina bilan yangi hisobot

**Then** birinchi yozuv saqlangan holda ikkinchisi no-work reclose ni yopadi

## BR-HISTORY-010

[BR-HISTORY-010](../rules/history.md#br-history-010) Laminatsiya bo‘yicha oddiy astatka · **VERIFIED** · qisman · takror qisman

- **Tayanch** [`src/core/production_map/tests/service_flow.rs:4114`](../../../src/core/production_map/tests/service_flow.rs#L4114) `laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/lamination_settings.rs:96`](../../../tests/lamination_settings.rs#L96) `only_managers_change_independent_labels_while_reporting_stays_available` — o‘tdi [E05](../test-runs.md#e05)
- [`test/laminatsiya_astatka_api_test.dart:28`](../../../../accord_mobile_v2/test/laminatsiya_astatka_api_test.dart#L28) `laminatsiya astatka preserves apparatus $apparatus and sends remainders and waste $quantity` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Laminatsiyaning ikkinchi hisoboti birinchi hisobot tugagan vaqtdan boshlanadi. [`tekshiruv`:4169](../../../src/core/production_map/tests/service_flow.rs#L4169) · [`tekshiruv`:4187](../../../src/core/production_map/tests/service_flow.rs#L4187)

**Given** qatlamsiz eski so‘rov saqlandi, javob yo‘qoldi

**When** o‘sha POST takrorlanadi

**Then** yangi interval va chiqindi dublikati bor-yo‘qligi o‘lchanadi

## BR-HISTORY-011

[BR-HISTORY-011](../rules/history.md#br-history-011) Laminatsiya smenasini topshirish · **IMPLEMENTED** · qisman · rollar qisman

- [`tests/lamination_layer_remainder.rs:56`](../../../tests/lamination_layer_remainder.rs#L56) `exact_balance_identity_retry_and_reusable_wip_and_raw_stock` — ishga tushirilmadi, ignore
- [`tests/lamination_opening_wip_remainder.rs:25`](../../../tests/lamination_opening_wip_remainder.rs#L25) `opening_remainders_keep_their_passport_and_scan_as_opening_wip` — ishga tushirilmadi, ignore
- [`tests/work_reactivation/lamination_labels.rs:5`](../../../tests/work_reactivation/lamination_labels.rs#L5) `two_kg_fields_commit_pause_and_complete_with_original_wip_and_stable_retry` — ishga tushirilmadi, ignore
- [`test/lamination_layer_remainder_api_test.dart:219`](../../../../accord_mobile_v2/test/lamination_layer_remainder_api_test.dart#L219) `two kg fields submit source revisions and the same persisted request` — o‘tdi [V03](../test-runs.md#v03)

**Given** Paused sessiya, shu apparatga biriktirilgan boshqa worker va joriy manbalar. Bir xil boshlang‘ich holatning ikki nusxasi bor

**When** birida qoldiqlarni Pause bilan, ikkinchisida to‘liq hisobni Complete bilan boshqa worker yuboradi

**Then** Paused dagi Pause egaga bog‘liq queue yozuvini yaratmaydi. Complete egasi mos kelmagani uchun rad, ikkinchi nusxada shift_closed va qoldiqlar o‘zgarmaydi

## BR-HISTORY-012

[BR-HISTORY-012](../rules/history.md#br-history-012) Bajarilgan ishlar va yopilgan orderlarni o‘qish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/queue_history.rs:54`](../../../src/http/admin_route_tests/queue_history.rs#L54) `worker_completed_orders_are_apparatus_scoped_and_latest_first` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_history.rs:250`](../../../src/http/admin_route_tests/queue_history.rs#L250) `closed_orders_return_only_fully_completed_maps_with_action_logs` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_edit.rs:68`](../../../src/http/admin_route_tests/order_edit.rs#L68) `order_summary_reads_saved_calculation_when_editing_is_blocked` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_pages.rs:1001`](../../../src/http/admin_route_tests/order_pages.rs#L1001) `admin_order_pages_archive_uses_summaries_and_loads_one_history` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/admin_route_tests/order_pages.rs:83`](../../../src/http/admin_route_tests/order_pages.rs#L83) `admin_order_detail_loads_creation_time_only_for_the_requested_order` — o‘tdi [E27](../test-runs.md#e27)
- [`src/core/production_map/store_port_tests.rs:6`](../../../src/core/production_map/store_port_tests.rs#L6) `snapshot_logs_preserve_latest_stage_states_and_freezes_in_tie_order` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Bir apparatdagi ikki ishchi shu apparat tarixini ko‘radi. Qisman pauza qatori in_progress bo‘lib turadi. [`tekshiruv`:210](../../../src/http/admin_route_tests/queue_history.rs#L210) · [`tekshiruv`:217](../../../src/http/admin_route_tests/queue_history.rs#L217) · [`tekshiruv`:237](../../../src/http/admin_route_tests/queue_history.rs#L237)

**Given** bitta stage tugadi, qolganida active run

**When** worker completed va admin closed detail so‘raldi

**Then** birinchi ish ko‘rinishi mumkin, terminal bo‘lmagan order detali rad

## BR-HISTORY-013

[BR-HISTORY-013](../rules/history.md#br-history-013) Buyurtma fotosini olish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/production_map_save_order.rs:1413`](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413) `production_map_order_image_view_serves_photo_linked_at_order_open` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Xarita bilan bog‘langan surat WebP ko‘rinishida olinadi, topilmagan suratga 404 qaytadi. [`tekshiruv`:1474](../../../src/http/admin_route_tests/production_map_save_order.rs#L1474) · [`tekshiruv`:1484](../../../src/http/admin_route_tests/production_map_save_order.rs#L1484) · [`tekshiruv`:1498](../../../src/http/admin_route_tests/production_map_save_order.rs#L1498)

**Given** bog‘langan rasm o‘chgan, andozada boshqa rasm mavjud

**When** order-image/view

**Then** 404, andoza surati boshqa orderniki sifatida berilmaydi
