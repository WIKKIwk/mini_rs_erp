# Aloqa va sinxronlash · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-sync) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/sync.md) · [Kirish va SQL](../trace/sync.md) · [Sinovlar](../coverage/sync.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-SYNC-001

[BR-SYNC-001](../rules/sync.md#br-sync-001) Ishchi navbatidan sahifa olish · **VERIFIED** · qisman · istisno qisman

- [`src/http/handlers/admin/production_maps/worker_snapshot.rs:332`](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L332) `conditional_read_requires_exact_epoch_revision_and_assignment_scope` — o‘tdi [E16](../test-runs.md#e16)
- **Tayanch** [`tests/worker_queue_window/worker_list.rs:131`](../../../tests/worker_queue_window/worker_list.rs#L131) `worker_list_http_matches_existing_windows_ranks_and_cursors_without_domain_records` — o‘tdi [E14](../test-runs.md#e14)
- [`tests/worker_queue_window/worker_list.rs:374`](../../../tests/worker_queue_window/worker_list.rs#L374) `worker_list_pins_active_order_and_preserves_free_pick_search_semantics` — o‘tdi [E14](../test-runs.md#e14)
- [`tests/worker_queue_window.rs:500`](../../../tests/worker_queue_window.rs#L500) `all_window_keeps_the_workers_complete_history` — o‘tdi [E14](../test-runs.md#e14)
- [`test/worker_queue_window_api_test.dart:42`](../../../../accord_mobile_v2/test/worker_queue_window_api_test.dart#L42) `REST and websocket carry the same search window with limit $limit` — o‘tdi [V01](../test-runs.md#v01)
- [`test/worker_queue_window_api_test.dart:137`](../../../../accord_mobile_v2/test/worker_queue_window_api_test.dart#L137) `a delta from a previous limit cannot mutate the new window` — o‘tdi [V01](../test-runs.md#v01)
- [`src/core/production_map/service_worker_snapshot_tests.rs:242`](../../../src/core/production_map/service_worker_snapshot_tests.rs#L242) `apparatus_controls_match_full_controls_with_scoped_material_and_opening_wip_reads` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/admin/production_maps/order_page_list_tests.rs:104`](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L104) `worker_list_keeps_report_prompts_and_freeze_guard_without_full_control_records` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/handlers/admin/production_maps/order_page_list_tests.rs:52`](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L52) `worker_pending_report_handoff_keeps_upstream_open_reports_in_newest_history_order` — o‘tdi [E27](../test-runs.md#e27)

**Tayanch natijasi** Ixcham ro‘yxat ortiqcha yozuvlarni chiqarmaydi, tekshirilgan maydonlar to‘liq javobga teng, noto‘g‘ri parametrlar 400 beradi. [`tekshiruv`:140](../../../tests/worker_queue_window/worker_list.rs#L140) · [`tekshiruv`:155](../../../tests/worker_queue_window/worker_list.rs#L155) · [`tekshiruv`:200](../../../tests/worker_queue_window/worker_list.rs#L200)

**Given** strict navbatda faol ish 12-o‘rinda, limit 5

**When** faol ishga mos so‘ng mos bo‘lmagan qidiruv

**Then** mos bo‘lsa 12 raqami saqlanadi, mos bo‘lmasa qidiruvni chetlab o‘tmaydi

## BR-SYNC-002

[BR-SYNC-002](../rules/sync.md#br-sync-002) Ishchi uchun bitta orderni ochish · **CONFLICT** · qisman · parallel holat yo‘q

- [`tests/worker_queue_window/worker_list.rs:259`](../../../tests/worker_queue_window/worker_list.rs#L259) `worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` — **yiqildi** [E15](../test-runs.md#e15)
- [`tests/worker_queue_window/worker_list.rs:315`](../../../tests/worker_queue_window/worker_list.rs#L315) `worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` — o‘tdi [E14](../test-runs.md#e14)
- [`src/http/handlers/admin/production_maps/worker_snapshot.rs:353`](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L353) `worker_projection_preserves_route_and_history_but_removes_other_orders` — o‘tdi [E16](../test-runs.md#e16)

**Given** detail yuklanayotganda apparat biriktiruvi olib tashlandi

**When** eski revision javobi keladi

**Then** qayta o‘qilgan yangi huquq bilan oldingi apparat xaritasi berilmaydi, V2 da almashtirilgan akkaunt yoki apparatga eski javob qo‘shilmaydi

## BR-SYNC-003

[BR-SYNC-003](../rules/sync.md#br-sync-003) Jonli kanalga kirish · **CONFLICT** · qisman · rollar qisman

- [`src/http/admin_route_tests/sales_permissions.rs:301`](../../../src/http/admin_route_tests/sales_permissions.rs#L301) `private_live_streams_enforce_the_same_scope_for_headers_and_path_tickets` — bajarilishi tasdiqlanmadi
- [`test/private_live_ticket_test.dart:42`](../../../../accord_mobile_v2/test/private_live_ticket_test.dart#L42) `each connect to $route uses a fresh ticket and preserves all filters` — bajarilishi tasdiqlanmadi
- [`test/private_live_ticket_test.dart:72`](../../../../accord_mobile_v2/test/private_live_ticket_test.dart#L72) `upgrade 401 gets one fresh ticket (denied again = $deniedAgain)` — bajarilishi tasdiqlanmadi
- [`test/private_live_ticket_test.dart:118`](../../../../accord_mobile_v2/test/private_live_ticket_test.dart#L118) `a changed account is not logged out by an older ticket request` — bajarilishi tasdiqlanmadi

**Given** master ticket olgach RezkaMasterAccess bekor qilindi

**When** upgrade va avval ulangan oqimdagi keyingi tekshiruv

**Then** yangi ulanish rad, eski oqim navbatdagi huquq tekshiruvidan so‘ng yangi buyurtmani uzatmaydi. Boshqa hisob sessiyasi bekor qilinmaydi

## BR-SYNC-004

[BR-SYNC-004](../rules/sync.md#br-sync-004) Jonli o‘zgarishlarni tiklash · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/http/handlers/admin/production_maps/live_delta_tests.rs:19`](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) `same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/production_maps/live_delta_tests.rs:116`](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L116) `live_noop_is_silent_but_next_material_delta_rebases_over_proven_steps` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/production_maps/live_delta_tests.rs:175`](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L175) `scope_change_and_oversized_delta_require_canonical_resync` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/production_maps/page_live_tests.rs:71`](../../../src/http/handlers/admin/production_maps/page_live_tests.rs#L71) `oversized_patches_require_resync_and_cached_variants_are_bounded` — o‘tdi [E13](../test-runs.md#e13)
- [`test/worker_queue_warm_store_test.dart:267`](../../../../accord_mobile_v2/test/worker_queue_warm_store_test.dart#L267) `a real delta gap causes one canonical reconciliation` — o‘tdi [V03](../test-runs.md#v03)
- [`test/worker_queue_warm_store_test.dart:412`](../../../../accord_mobile_v2/test/worker_queue_warm_store_test.dart#L412) `permission loss clears rows and prevents socket reconnect` — o‘tdi [V03](../test-runs.md#v03)
- [`test/worker_queue_warm_page_test.dart:153`](../../../../accord_mobile_v2/test/worker_queue_warm_page_test.dart#L153) `persisted rows beat an unfinished warm read and cannot be overwritten by it` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Avvalgi biriktirishga qaytilganda boshqa doiraning yopiq buyurtmasi ko‘rinmaydi, eski tarix tiklanmaydi va mos kelmagan doira uchun qayta sinxronlash talab qilinadi. [`tekshiruv`:104](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L104) · [`tekshiruv`:105](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L105) · [`tekshiruv`:107](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L107)

**Given** ikki qurilma va bir xil rev, boshqasida assignment o‘zgardi

**When** eski feed qayta ulanishga urindi

**Then** eski scope patchlari yangi scope ga qo‘shilmaydi

## BR-SYNC-005

[BR-SYNC-005](../rules/sync.md#br-sync-005) Navbat hodisalarini qayta olish · **IMPLEMENTED** · qisman · rollar qisman

- [`test/admin_production_map_live_delta_test.dart:40`](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) `parses delta with canonical_apparatus_id fallback from replay API` — o‘tdi [V03](../test-runs.md#v03)
- [`test/admin_production_map_live_delta_test.dart:126`](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126) `clamped move preserves active order at head and matches server sequence` — o‘tdi [V03](../test-runs.md#v03)

**Given** sinov fixture sida ApparatusQueueRead li aparatchi faqat X ga tayinlangan, Y da 5 va 6 reviziyali ikkita hodisa bor

**When** replay handleriga Y va 5…6 oralig‘i yuboriladi

**Then** handler assignment filtrisiz Y bo‘yicha store ni chaqiradi, soxta store ikkala hodisani bersa response da ikkalasi tartib bilan va epoch bor. Bu doiraning biznes talabi UNKNOWN

## BR-SYNC-006

[BR-SYNC-006](../rules/sync.md#br-sync-006) Commitdan so‘ng navbatni yangilash · **VERIFIED** · qisman · PG va V2 birga sinalmagan

- **Tayanch** [`tests/queue_commit_invalidation.rs:254`](../../../tests/queue_commit_invalidation.rs#L254) `successful_start_invalidates_once` — o‘tdi [E09](../test-runs.md#e09)
- [`tests/queue_commit_invalidation.rs:271`](../../../tests/queue_commit_invalidation.rs#L271) `committed_start_invalidates_even_when_response_status_read_fails` — o‘tdi [E09](../test-runs.md#e09)
- [`tests/queue_commit_invalidation.rs:299`](../../../tests/queue_commit_invalidation.rs#L299) `committed_start_invalidates_before_response_read_can_be_cancelled` — o‘tdi [E09](../test-runs.md#e09)
- [`tests/queue_commit_invalidation.rs:333`](../../../tests/queue_commit_invalidation.rs#L333) `rejected_actions_do_not_invalidate_or_persist` — o‘tdi [E09](../test-runs.md#e09)
- [`src/db/postgres_production_map/realtime_tests.rs:12`](../../../src/db/postgres_production_map/realtime_tests.rs#L12) `typed_notifications_retain_identity_until_publication` — o‘tdi [E26](../test-runs.md#e26)
- [`tests/order_scan_bootstrap.rs:1382`](../../../tests/order_scan_bootstrap.rs#L1382) `queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/order_scan_bootstrap.rs:1462`](../../../tests/order_scan_bootstrap.rs#L1462) `queue_action_control_reauth_drops_presentation_after_assignment_change` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/order_scan_bootstrap.rs:1448`](../../../tests/order_scan_bootstrap.rs#L1448) `queue_action_legacy_ack_skips_optional_control_reads` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/order_scan_bootstrap.rs:1424`](../../../tests/order_scan_bootstrap.rs#L1424) `queue_action_optional_control_timeout_preserves_the_committed_ack` — o‘tdi [E01](../test-runs.md#e01)

**Tayanch natijasi** Muvaffaqiyatli Start kanalga bitta Invalidate hodisasini chiqaradi, keyingi o‘qishda kanal bo‘sh. [`tekshiruv`:261](../../../tests/queue_commit_invalidation.rs#L261) · [`tekshiruv`:265](../../../tests/queue_commit_invalidation.rs#L265)

**Given** Start yozildi, order_status_detail uzildi

**When** V2 qayta ulanish va ayni buyruqni tekshiradi

**Then** keyingi o‘qishda bitta faol sessiya va in_progress qaytadi, Start ni ikkinchi bor yozishga urinish ikkinchi sessiya yoki ikkinchi material sarfi yaratmaydi

## BR-SYNC-007

[BR-SYNC-007](../rules/sync.md#br-sync-007) Ta’minot vazifalarini ajratish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/supply_tasks.rs:167`](../../../src/http/admin_route_tests/supply_tasks.rs#L167) `supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/admin_route_tests/supply_tasks.rs:225`](../../../src/http/admin_route_tests/supply_tasks.rs#L225) `supply_tasks_auth_rejects_wrong_role_kind_bad_limits_and_empty_scope_leaks` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/admin_route_tests/supply_tasks.rs:290`](../../../src/http/admin_route_tests/supply_tasks.rs#L290) `supply_tasks_qolip_readiness_is_warehouse_scoped_and_failures_are_not_ready` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/admin_route_tests/supply_tasks.rs:323`](../../../src/http/admin_route_tests/supply_tasks.rs#L323) `supply_tasks_stale_selection_falls_back_and_qolip_picker_excludes_other_machines` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/admin_route_tests/supply_tasks.rs:463`](../../../src/http/admin_route_tests/supply_tasks.rs#L463) `supply_tasks_live_sends_readiness_delta_without_queue_or_global_payload_changes` — bajarilishi tasdiqlanmadi
- [`test/supply_tasks_widget_test.dart:347`](../../../../accord_mobile_v2/test/supply_tasks_widget_test.dart#L347) `compact tasks preserve first N before missing and search filters` — o‘tdi [V05](../test-runs.md#v05)
- [`test/supply_tasks_widget_test.dart:629`](../../../../accord_mobile_v2/test/supply_tasks_widget_test.dart#L629) `compact tasks clear rows after live permission rejection` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Besh yozuv tekshirilib, to‘rttasida kamchilik topiladi. Bo‘sh sahifada ham kamchiliklar soni to‘rt. [`tekshiruv`:172](../../../src/http/admin_route_tests/supply_tasks.rs#L172) · [`tekshiruv`:173](../../../src/http/admin_route_tests/supply_tasks.rs#L173) · [`tekshiruv`:220](../../../src/http/admin_route_tests/supply_tasks.rs#L220)

**Given** limit 5, oltinchi order mos, birinchisi to‘liq tayyor

**When** oltinchi raqam qidiriladi

**Then** bo‘sh natija, limit yetishmaganlar sonigacha kengaymaydi

## BR-SYNC-008

[BR-SYNC-008](../rules/sync.md#br-sync-008) Material yoki qolip uchun signal berish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/order_alerts.rs:78`](../../../src/http/admin_route_tests/order_alerts.rs#L78) `order_alert_material_routes_by_role_and_reuses_retry_id` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_alerts.rs:113`](../../../src/http/admin_route_tests/order_alerts.rs#L113) `order_alert_qolip_skips_blocked_and_removed_recipients` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_alerts.rs:170`](../../../src/http/admin_route_tests/order_alerts.rs#L170) `order_alert_partial_failure_can_retry_without_duplicate_messages` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_alerts.rs:206`](../../../src/http/admin_route_tests/order_alerts.rs#L206) `order_alert_reports_missing_recipients_and_rejects_invalid_targets` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_alerts.rs:321`](../../../src/http/admin_route_tests/order_alerts.rs#L321) `order_alert_queues_telegram_by_role_with_dedup_and_internal_delivery` — o‘tdi [E04](../test-runs.md#e04)
- [`test/order_alert_button_test.dart:130`](../../../../accord_mobile_v2/test/order_alert_button_test.dart#L130) `failed delivery retries with the same ID and never claims success early` — o‘tdi [V05](../test-runs.md#v05)
- [`test/admin_production_map_order_alert_test_part.dart:118`](../../../../accord_mobile_v2/test/admin_production_map_order_alert_test_part.dart#L118) `order alerts require print apparatus and empty assignments: ${scenario.apparatus}, material=${scenario.materialAssigned}, qolips=${scenario.qolipCount}` — o‘tdi [V02](../test-runs.md#v02)
- [`src/telegram/alerts/tests.rs:231`](../../../src/telegram/alerts/tests.rs#L231) `alerts_route_by_kind_and_survive_restart_and_retry_without_duplicates` — o‘tdi [E23](../test-runs.md#e23)
- [`src/telegram/alerts/tests.rs:288`](../../../src/telegram/alerts/tests.rs#L288) `unconfigured_role_does_not_send_and_deleted_notifier_clears_pending_alerts` — o‘tdi [E23](../test-runs.md#e23)

**Tayanch natijasi** Material so‘rovi MaterialTaminotchi rolidagi bitta qabul qiluvchiga yo‘naltiriladi va sinov chatida bitta xabar qoladi. [`tekshiruv`:91](../../../src/http/admin_route_tests/order_alerts.rs#L91) · [`tekshiruv`:93](../../../src/http/admin_route_tests/order_alerts.rs#L93) · [`tekshiruv`:98](../../../src/http/admin_route_tests/order_alerts.rs#L98)

**Given** bir order ikkita apparatda, bitta jo‘natuvchi bir xil tur va kalitni ishlatdi

**When** ikki marta boshqa apparat bilan chaqirdi

**Then** DM va Telegram uchun deduplikatsiya farqi o‘lchanadi

## BR-SYNC-009

[BR-SYNC-009](../rules/sync.md#br-sync-009) Tayyorlov jurnalini yangilash · **VERIFIED** · qisman · salbiy holat qisman

- **Tayanch** [`src/http/handlers/preparation/production_journal_sync.rs:236`](../../../src/http/handlers/preparation/production_journal_sync.rs#L236) `journal_delta_keeps_the_ordered_window_and_only_sends_new_content` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/admin_route_tests/preparation.rs:224`](../../../src/http/admin_route_tests/preparation.rs#L224) `preparation_production_journal_requires_master_capability_and_valid_paging` — o‘tdi [E16](../test-runs.md#e16)
- [`test/preparation_production_journal_test.dart:3539`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3539) `swiping between tabs keeps their pages and applies journal deltas` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_production_journal_test.dart:3662`](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3662) `late old-account results are discarded` — o‘tdi [V01](../test-runs.md#v01)

**Tayanch natijasi** Delta bazaviy versiyani saqlaydi va faqat bitta yangi yozuv yuboradi. To‘liq suratda ikkita yozuv bor. [`tekshiruv`:251](../../../src/http/handlers/preparation/production_journal_sync.rs#L251) · [`tekshiruv`:254](../../../src/http/handlers/preparation/production_journal_sync.rs#L254) · [`tekshiruv`:262](../../../src/http/handlers/preparation/production_journal_sync.rs#L262)

**Given** paddonlar uchun active va uzunligi 10001

**When** sync so‘rovi

**Then** invalid_query, jurnal va ombor o‘zgarmaydi

## BR-SYNC-010

[BR-SYNC-010](../rules/sync.md#br-sync-010) Buyurtma sahifasini o‘qish · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`src/http/admin_route_tests/order_pages.rs:430`](../../../src/http/admin_route_tests/order_pages.rs#L430) `admin_order_pages_preserve_order_and_reject_changed_cursors` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/admin_route_tests/order_pages.rs:244`](../../../src/http/admin_route_tests/order_pages.rs#L244) `admin_order_pages_reject_intake_read_invalidated_during_list` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/admin_route_tests/order_pages.rs:385`](../../../src/http/admin_route_tests/order_pages.rs#L385) `admin_order_pages_move_includes_unassigned_print_alternatives` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/admin_route_tests/order_pages.rs:624`](../../../src/http/admin_route_tests/order_pages.rs#L624) `admin_order_pages_search_keeps_eligible_queue_positions_in_both_policies` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/admin_route_tests/order_pages.rs:871`](../../../src/http/admin_route_tests/order_pages.rs#L871) `admin_order_pages_audit_keeps_global_counts_and_pages_findings` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/admin_route_tests/order_pages.rs:962`](../../../src/http/admin_route_tests/order_pages.rs#L962) `admin_order_pages_validate_window_and_keep_details_scoped` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/admin_route_tests/order_pages.rs:1001`](../../../src/http/admin_route_tests/order_pages.rs#L1001) `admin_order_pages_archive_uses_summaries_and_loads_one_history` — o‘tdi [E27](../test-runs.md#e27)
- [`test/admin_order_page_api_test.dart:25`](../../../../accord_mobile_v2/test/admin_order_page_api_test.dart#L25) `admin page validates size, duplicates and continuation` — o‘tdi [V10](../test-runs.md#v10)
- [`test/admin_order_page_api_test.dart:44`](../../../../accord_mobile_v2/test/admin_order_page_api_test.dart#L44) `admin page forwards only its scope and accepts conditional 304` — o‘tdi [V10](../test-runs.md#v10)
- [`test/admin_order_page_api_test.dart:88`](../../../../accord_mobile_v2/test/admin_order_page_api_test.dart#L88) `audit page keeps complete counts while decoding twenty findings` — o‘tdi [V10](../test-runs.md#v10)

**Tayanch natijasi** Birinchi va ikkinchi sahifada kutilgan tartib saqlanadi, boshqa qidiruvdagi kursor 409 beradi. [`tekshiruv`:491](../../../src/http/admin_route_tests/order_pages.rs#L491) · [`tekshiruv`:501](../../../src/http/admin_route_tests/order_pages.rs#L501) · [`tekshiruv`:525](../../../src/http/admin_route_tests/order_pages.rs#L525)

**Given** Rezka masteriga X apparati berilgan, Y uchun pending va ochiq xarita bor

**When** maxsus orders ro‘yxati va begona hisob kursori bilan qayta so‘rov

**Then** begona cursor order_page_changed bilan rad etiladi. Y uchun ikkita alohida natija, pending ID va ochiq xarita ID si birinchi sahifada bor-yo‘qligi qayd etiladi. Ularni apparat bilan cheklash talabi UNKNOWN

## BR-SYNC-011

[BR-SYNC-011](../rules/sync.md#br-sync-011) Navbat kartasi holatini tanlash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/handlers/admin/production_maps/order_page_list_tests.rs:508`](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L508) `free_pick_completed_occurrences_normalize_only_with_explicit_remaining_work` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/handlers/admin/production_maps/order_page_list_tests.rs:316`](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L316) `frozen_membership_survives_issue_colour_and_freeze_requested_stays_distinct` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/handlers/admin/production_maps/order_page_list_tests.rs:385`](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L385) `selected_machine_colours_preserve_global_safety_precedence` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/handlers/admin/production_maps/order_page_list_tests.rs:446`](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L446) `passed_preflight_requires_current_matching_hold_and_execution_state` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/handlers/admin/production_maps/order_page_list_tests.rs:361`](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L361) `sequence_rows_allow_paused_reordering_but_keep_running_trial_and_frozen_guards` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/handlers/admin/production_maps/order_page_list_tests.rs:226`](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L226) `all_order_watermarks_preserve_occurrences_and_status_fallbacks_without_graph_on_wire` — o‘tdi [E27](../test-runs.md#e27)
- [`test/worker_list_api_test.dart:265`](../../../../accord_mobile_v2/test/worker_list_api_test.dart#L265) `compact list rejects malformed rows, authority and incomplete states` — o‘tdi [V12](../test-runs.md#v12)
- [`test/worker_list_api_test.dart:237`](../../../../accord_mobile_v2/test/worker_list_api_test.dart#L237) `temporary pause display survives cache and live resume without authority` — o‘tdi [V12](../test-runs.md#v12)

**Tayanch natijasi** Qolgan bosqich pending bo‘lsa erkin tanlashda Pending, oddiy rejimda Completed chiqadi. Ikkinchi bosqich yozuvi olib tashlansa erkin tanlashda ham Completed. [`tekshiruv`:522](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L522) · [`tekshiruv`:526](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L526) · [`tekshiruv`:531](../../../src/http/handlers/admin/production_maps/order_page_list_tests.rs#L531)

**Given** strict, qidiruv va apparat ikki marta kelgan, ikkinchi node hali tugamagan

**When** filtrni tozalab kartani qayta olish

**Then** qidiruvda pending, tozalanganda serverning saqlangan navbat qiymati va alohida reorder belgisi qaytadi

## BR-SYNC-012

[BR-SYNC-012](../rules/sync.md#br-sync-012) Bitta buyurtma tafsilotini olish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/http/admin_route_tests/order_pages.rs:83`](../../../src/http/admin_route_tests/order_pages.rs#L83) `admin_order_detail_loads_creation_time_only_for_the_requested_order` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/admin_route_tests/order_pages.rs:962`](../../../src/http/admin_route_tests/order_pages.rs#L962) `admin_order_pages_validate_window_and_keep_details_scoped` — o‘tdi [E27](../test-runs.md#e27)
- [`src/http/admin_route_tests/order_pages.rs:1001`](../../../src/http/admin_route_tests/order_pages.rs#L1001) `admin_order_pages_archive_uses_summaries_and_loads_one_history` — o‘tdi [E27](../test-runs.md#e27)
- [`test/admin_order_page_api_test.dart:73`](../../../../accord_mobile_v2/test/admin_order_page_api_test.dart#L73) `closed detail fetches one order only` — o‘tdi [V10](../test-runs.md#v10)

**Tayanch natijasi** Ro‘yxatda buyurtma kodi ko‘rinadi, batafsil javob muallifni qaytaradi va manbadan faqat tanlangan buyurtma o‘qiladi. [`tekshiruv`:114](../../../src/http/admin_route_tests/order_pages.rs#L114) · [`tekshiruv`:155](../../../src/http/admin_route_tests/order_pages.rs#L155) · [`tekshiruv`:161](../../../src/http/admin_route_tests/order_pages.rs#L161)

**Given** ro‘yxatdagi ID detail paytida yopildi

**When** o‘qish davomida revision bir necha marta almashdi

**Then** aralash xulosa o‘rniga izchil bitta map yoki conflict qaytadi

## BR-SYNC-013

[BR-SYNC-013](../rules/sync.md#br-sync-013) Sahifani saqlash va tiklash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`test/admin_order_page_cache_test.dart:31`](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L31) `admin page cache preserves server pages within one session` — o‘tdi [V10](../test-runs.md#v10)
- [`test/admin_order_page_cache_test.dart:44`](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L44) `admin page cache expires without extending age on repeated reads` — o‘tdi [V10](../test-runs.md#v10)
- [`test/admin_order_page_cache_test.dart:54`](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L54) `admin page cache rejects clock rollback` — o‘tdi [V10](../test-runs.md#v10)
- [`test/admin_order_page_cache_test.dart:79`](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L79) `admin page cache clears on scope change and cannot resurrect an old visit` — o‘tdi [V10](../test-runs.md#v10)
- [`test/production_snapshot_store_test.dart:86`](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L86) `fresh store instance restores exact baseline from native disk` — o‘tdi [V10](../test-runs.md#v10)
- [`test/production_snapshot_store_test.dart:116`](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L116) `server, account, permission and query identities remain isolated` — o‘tdi [V10](../test-runs.md#v10)
- [`test/production_snapshot_store_test.dart:146`](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L146) `expiry and backwards clocks safely discard old baseline` — o‘tdi [V10](../test-runs.md#v10)
- [`test/production_snapshot_store_test.dart:163`](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L163) `corrupt, truncated and unknown-schema entries safely miss` — o‘tdi [V10](../test-runs.md#v10)
- [`test/production_snapshot_store_test.dart:266`](../../../../accord_mobile_v2/test/production_snapshot_store_test.dart#L266) `logout clear defeats an in-flight save and queued stale saves` — o‘tdi [V10](../test-runs.md#v10)
- [`test/production_queue_warm_runtime_test.dart:295`](../../../../accord_mobile_v2/test/production_queue_warm_runtime_test.dart#L295) `logout cancels warm socket and clears account data` — o‘tdi [V10](../test-runs.md#v10)
- [`test/production_queue_warm_runtime_test.dart:311`](../../../../accord_mobile_v2/test/production_queue_warm_runtime_test.dart#L311) `accounts without queue access cause no preload` — o‘tdi [V10](../test-runs.md#v10)
- [`test/admin_order_page_window_test.dart:61`](../../../../accord_mobile_v2/test/admin_order_page_window_test.dart#L61) `page gaps, epoch, scope, malformed paths and mixed versions reject atomically` — o‘tdi [V10](../test-runs.md#v10)

**Tayanch natijasi** Bir sessiyada tiklangan oynaning ikkala sahifasi saqlanadi, birinchisi ayni obyekt va sahifalar ro‘yxatini tozalab bo‘lmaydi. [`tekshiruv`:36](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L36) · [`tekshiruv`:37](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L37) · [`tekshiruv`:41](../../../../accord_mobile_v2/test/admin_order_page_cache_test.dart#L41)

**Given** saqlangan sahifadan yuklanayotganda admin huquqi bekor bo‘ldi

**When** eski sahifa va 403 javobi teskari tartibda yetib keldi

**Then** eski huquq kalitidagi sahifa keyingi hisobga tiklanmaydi, kech javob yangi avlod oynasiga order qo‘shmaydi
