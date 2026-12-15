# Xarita va buyurtma · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-map) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/map.md) · [Kirish va SQL](../trace/map.md) · [Sinovlar](../coverage/map.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-MAP-001

[BR-MAP-001](../rules/map.md#br-map-001) Xarita saqlash · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/core/production_map/tests/map_edit.rs:75`](../../../src/core/production_map/tests/map_edit.rs#L75) `started_stage_is_immutable_but_future_stage_can_be_replaced` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/map_edit.rs:140`](../../../src/core/production_map/tests/map_edit.rs#L140) `map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/map_edit.rs:192`](../../../src/core/production_map/tests/map_edit.rs#L192) `completed_session_locks_stage_even_without_queue_state` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Boshlangan bosqichni buzuvchi ikki tahrir StartedProductionMapStageLocked bilan tugaydi. [`tekshiruv`:101](../../../src/core/production_map/tests/map_edit.rs#L101) · [`tekshiruv`:110](../../../src/core/production_map/tests/map_edit.rs#L110)

**Given** bir xil expected_revision bilan ikki muharrir ochilgan

**When** birinchi muharrir kelajakdagi bosqichni saqlab bo‘lgach ikkinchisi eski reviziya bilan boshqa variant yuboradi

**Then** ikkinchi yozuv rad, qayta GET birinchi variant va unga mos yangi reviziyani qaytaradi

## BR-MAP-002

[BR-MAP-002](../rules/map.md#br-map-002) Buyurtmani tahrirlash · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/order_edit.rs:142`](../../../src/http/admin_route_tests/order_edit.rs#L142) `order_edit_route_authorization_stale_form_and_existing_order_update` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_edit.rs:147`](../../../src/http/admin_route_tests/order_edit.rs#L147) `sales_order_edit_preserves_stale_form_and_material_guards` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/order_edit.rs:152`](../../../src/http/admin_route_tests/order_edit.rs#L152) `brigader_order_edit_preserves_stale_form_and_material_guards` — o‘tdi [E04](../test-runs.md#e04)
- [`test/opened_order_edit_api_test.dart:75`](../../../../accord_mobile_v2/test/opened_order_edit_api_test.dart#L75) `opened order material restrictions round trip with the exact snapshot` — o‘tdi [V03](../test-runs.md#v03)
- [`src/db/postgres_mini_order/order_edit/tests.rs:152`](../../../src/db/postgres_mini_order/order_edit/tests.rs#L152) `order_edit_activity_reasons_identify_every_guarded_history` — o‘tdi [E26](../test-runs.md#e26)
- [`src/db/postgres_mini_order/order_edit/tests.rs:267`](../../../src/db/postgres_mini_order/order_edit/tests.rs#L267) `order_edit_postgres_atomic_save_history_and_races` — ishga tushirilmadi, ignore
- [`src/core/production_map/tests/print_preflight.rs:20`](../../../src/core/production_map/tests/print_preflight.rs#L20) `order_edit_preflight_allows_layout_changes_until_actual_start` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Admin tahriri kg ni 600 ga o‘zgartiradi. Eski shakl ikkinchi marta saqlanmaydi va 409 qaytadi. [`tekshiruv`:298](../../../src/http/admin_route_tests/order_edit.rs#L298) · [`tekshiruv`:308](../../../src/http/admin_route_tests/order_edit.rs#L308) · [`tekshiruv`:313](../../../src/http/admin_route_tests/order_edit.rs#L313)

**Given** ochiq formadan keyin lak yo‘li o‘zgardi

**When** eski original bilan saqlash

**Then** eski original bilan yangilash rad, birinchi tahrirning lak yo‘li va shu yo‘lga bog‘langan WIP o‘zgarishsiz qoladi

## BR-MAP-003

[BR-MAP-003](../rules/map.md#br-map-003) Freeze so‘rovi · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`tests/scoped_freeze.rs:424`](../../../tests/scoped_freeze.rs#L424) `admin_stage_request_global_overlay_and_local_release_have_independent_lifetimes` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/scoped_freeze.rs:520`](../../../tests/scoped_freeze.rs#L520) `global_freeze_accepts_multiple_running_stages_and_requires_each_safe_stop` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/scoped_freeze.rs:657`](../../../tests/scoped_freeze.rs#L657) `explicit_stage_identity_never_freezes_a_different_route_occurrence` — o‘tdi [E05](../test-runs.md#e05)
- [`src/core/production_map/tests/order_control.rs:2321`](../../../src/core/production_map/tests/order_control.rs#L2321) `global_freeze_of_unstarted_order_never_creates_production_work` — o‘tdi [E04](../test-runs.md#e04)
- [`test/stage_freeze_contract_test.dart:83`](../../../../accord_mobile_v2/test/stage_freeze_contract_test.dart#L83) `stage API sends an exact node and never changes scope implicitly` — o‘tdi [V03](../test-runs.md#v03)
- [`src/db/postgres_production_map/order_control/helpers_tests.rs:20`](../../../src/db/postgres_production_map/order_control/helpers_tests.rs#L20) `repeated_freeze_control_writes_are_idempotent` — o‘tdi [E26](../test-runs.md#e26)
- [`src/core/production_map/tests/order_control.rs:512`](../../../src/core/production_map/tests/order_control.rs#L512) `freeze_request_issue_safe_stop_rejects_partial_output_without_mutation` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:613`](../../../src/core/production_map/tests/order_control.rs#L613) `freeze_request_rejects_an_order_frozen_on_another_apparatus` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:233`](../../../src/core/production_map/tests/order_control.rs#L233) `freeze_request_requires_worker_pause_then_blocks_worker_actions` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:2256`](../../../src/core/production_map/tests/order_control.rs#L2256) `global_freeze_stops_mixed_production_and_colour_trials` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/laminatsiya.rs:4`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L4) `admin_freeze_request_is_finalized_by_assigned_replacement_worker_safe_stop` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/rezka_wip_completion_waste.rs:239`](../../../tests/rezka_wip_completion_waste.rs#L239) `wip_times_preserve_partial_roll_through_freeze_and_new_roll_starts_on_resume` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/rezka_wip_completion_waste.rs:328`](../../../tests/rezka_wip_completion_waste.rs#L328) `wip_times_seed_legacy_resume_clock_before_freeze_discards_checkpoint` — o‘tdi [E05](../test-runs.md#e05)

**Tayanch natijasi** Bosqich so‘rovi alohida. Global to‘siq olingach Rezka skani o‘tadi, mahalliy muzlatilgan laminatsiya 409 oladi. [`tekshiruv`:436](../../../tests/scoped_freeze.rs#L436) · [`tekshiruv`:490](../../../tests/scoped_freeze.rs#L490) · [`tekshiruv`:491](../../../tests/scoped_freeze.rs#L491)

**Given** ikkita bosqich ishlayapti, birinchi bosqichning mahalliy to‘xtatish so‘rovi bor

**When** global so‘rovdan keyin faqat birinchi bosqich xavfsiz to‘xtaydi

**Then** ikkinchisi ishlayotganida butun buyurtma Frozen bo‘lmaydi, to‘xtagan va qolgan ishlarni alohida ko‘rish mumkin

## BR-MAP-004

[BR-MAP-004](../rules/map.md#br-map-004) Freeze ni bekor qilish va Unfreeze · **VERIFIED** · qisman

- **Tayanch** [`src/core/production_map/tests/order_control.rs:984`](../../../src/core/production_map/tests/order_control.rs#L984) `cancelled_freeze_request_rejects_a_late_card_pause` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1061`](../../../src/core/production_map/tests/order_control.rs#L1061) `already_paused_order_leaves_queue_and_unfreeze_appends_at_tail` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1245`](../../../src/core/production_map/tests/order_control.rs#L1245) `unfreeze_recovers_control_only_refreeze_after_order_was_requeued` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/scoped_freeze.rs:585`](../../../tests/scoped_freeze.rs#L585) `global_cancel_after_one_safe_stop_restores_only_stopped_work` — o‘tdi [E05](../test-runs.md#e05)
- [`src/core/production_map/queue/policy.rs:191`](../../../src/core/production_map/queue/policy.rs#L191) `requeued_pending_resume_is_explicit_exception` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1445`](../../../src/core/production_map/tests/order_control.rs#L1445) `freeze_and_unfreeze_only_update_target_apparatus_and_append_tail` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:2336`](../../../src/core/production_map/tests/order_control.rs#L2336) `legacy_queue_only_unfreeze_has_no_fictional_worker_recipient` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/resume_after_freeze.rs:8`](../../../src/http/admin_route_tests/queue_progress/resume_after_freeze.rs#L8) `unfrozen_order_resumes_saved_resources_without_scans_in_both_queue_modes` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Bekor qilingan freeze so‘rovidan keyin eski kartadagi pauza OrderFreezeRequestMismatch bilan rad. [`tekshiruv`:1033](../../../src/core/production_map/tests/order_control.rs#L1033)

**Given** global cancel va stage hold mavjud

**When** faqat global so‘rov bekor qilinadi

**Then** order yana Active, oldingi mustaqil mahalliy hold o‘z kuchida, kech kelgan global stop ID bilan yangi stop yozilmaydi

## BR-MAP-005

[BR-MAP-005](../rules/map.md#br-map-005) Muddatidan avval yopish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/production_map/tests/order_control.rs:136`](../../../src/core/production_map/tests/order_control.rs#L136) `early_close_upgrades_pending_freeze_and_requires_comment` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/postgres_production_map/order_control/postgres_tests.rs:7`](../../../src/db/postgres_production_map/order_control/postgres_tests.rs#L7) `postgres_early_close_is_atomic_durable_and_immutable` — ishga tushirilmadi, ignore
- [`src/core/production_map/tests/order_control.rs:114`](../../../src/core/production_map/tests/order_control.rs#L114) `early_close_frozen_and_paused_orders_preserves_original_events` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:13`](../../../src/core/production_map/tests/order_control.rs#L13) `early_close_unstarted_order_is_immediate_archived_and_not_deletable` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:64`](../../../src/core/production_map/tests/order_control.rs#L64) `early_close_waits_for_last_roll_and_preserves_history_and_output` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_history.rs:4`](../../../src/http/admin_route_tests/queue_history.rs#L4) `early_close_unstarted_order_route_retains_history_and_rejects_delete` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Yaroqsiz izoh o‘tmaydi. Erta yopishga o‘tganda avvalgi freeze so‘rovi saqlanadi. [`tekshiruv`:142](../../../src/core/production_map/tests/order_control.rs#L142) · [`tekshiruv`:147](../../../src/core/production_map/tests/order_control.rs#L147)

**Given** 2000 ta ko‘p baytli belgi

**When** aynan shu izoh va keyin qo‘shimcha bitta belgi

**Then** birinchi chegara qabul, 2001 rad

## BR-MAP-006

[BR-MAP-006](../rules/map.md#br-map-006) Buyurtma ochish · **CONFLICT** · qisman · istisno qisman

- [`src/http/admin_route_tests/production_map_save_order.rs:139`](../../../src/http/admin_route_tests/production_map_save_order.rs#L139) `production_map_save_with_order_saves_map_and_template` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/production_map_save_order.rs:298`](../../../src/http/admin_route_tests/production_map_save_order.rs#L298) `production_map_auto_open_reuses_automatic_routing_and_saves_order` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/production_map_save_order.rs:1368`](../../../src/http/admin_route_tests/production_map_save_order.rs#L1368) `production_map_save_with_order_rolls_back_map_when_template_store_fails` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/template_plan_contract.rs:125`](../../../tests/template_plan_contract.rs#L125) `explicit_cut_plan_mismatch_has_node_details_and_no_writes` — **yiqildi** [E10](../test-runs.md#e10)
- [`tests/template_plan_contract.rs:335`](../../../tests/template_plan_contract.rs#L335) `cutting_plans_preserve_custom_groups_and_reject_invalid_values_on_all_nodes` — o‘tdi [E09](../test-runs.md#e09)

**Given** alohida yozish yo‘lida yangi xarita saqlangan, andoza yozuvi va uning ortidan kompensatsiya ham xato beradi

**When** sun’iy xatodan so‘ng xarita, andoza va order raqami o‘qiladi, ayni creation kaliti bilan qayta yuboriladi

**Then** birinchi javob xato, kompensatsiya xatosi logda. UNKNOWN — eski xarita qoldimi va qayta yuborilganda o‘sha ID tiklandimi, ikkala urinishdagi ID va andoza soni qayd etiladi

## BR-MAP-007

[BR-MAP-007](../rules/map.md#br-map-007) Kutilayotgan buyurtmani ochish · **VERIFIED** · qisman · parallel holat yo‘q

- [`src/http/admin_route_tests/pending_orders.rs:13`](../../../src/http/admin_route_tests/pending_orders.rs#L13) `pending_orders_deny_workers_list_image_and_completion` — o‘tdi [E23](../test-runs.md#e23)
- [`src/http/admin_route_tests/pending_orders.rs:49`](../../../src/http/admin_route_tests/pending_orders.rs#L49) `pending_orders_postgres_atomic_completion_and_worker_isolation` — ishga tushirilmadi, ignore
- **Tayanch** [`src/core/pending_orders.rs:155`](../../../src/core/pending_orders.rs#L155) `pending_completion_preserves_identity_and_accepts_normal_editor_values` — o‘tdi [E23](../test-runs.md#e23)
- [`src/core/pending_orders.rs:216`](../../../src/core/pending_orders.rs#L216) `pending_completion_allows_replacing_or_clearing_the_prefilled_image` — o‘tdi [E23](../test-runs.md#e23)
- [`test/pending_orders_api_test.dart:38`](../../../../accord_mobile_v2/test/pending_orders_api_test.dart#L38) `pending list and image are authenticated; completion sends same identity` — o‘tdi [V10](../test-runs.md#v10)
- [`test/pending_orders_api_test.dart:113`](../../../../accord_mobile_v2/test/pending_orders_api_test.dart#L113) `pending list rejects forbidden responses without a fallback` — o‘tdi [V10](../test-runs.md#v10)

**Tayanch natijasi** Pending dan xaritaga aylantirilganda manbaning ID si va kodi qoladi. [`tekshiruv`:180](../../../src/core/pending_orders.rs#L180) · [`tekshiruv`:181](../../../src/core/pending_orders.rs#L181)

**Given** bitta pending ID va ikki variant

**When** birga completion yuboriladi

**Then** birinchi commitdagi xarita va completion_json bir-biriga mos, keyingi yozuvchi existing va false oladi, ikkinchi andoza yoki rasm yaratilmaydi

## BR-MAP-008

[BR-MAP-008](../rules/map.md#br-map-008) Hujjat raqami · **IMPLEMENTED** · qisman · parallel holat qisman

- [`src/db/postgres_mini_order/order_edit/tests.rs:267`](../../../src/db/postgres_mini_order/order_edit/tests.rs#L267) `order_edit_postgres_atomic_save_history_and_races` — ishga tushirilmadi, ignore
- [`test/admin_production_map_test_screen_test_cases_resplit_part_06.dart:166`](../../../../accord_mobile_v2/test/admin_production_map_test_screen_test_cases_resplit_part_06.dart#L166) `opened order can skip, add and edit its document number` — o‘tdi [V02](../test-runs.md#v02)

**Given** hujjat hali yo‘q va ikki ochiq shaklda revision 0

**When** ikki turli raqam bir vaqtda yuboriladi

**Then** bitta raqam, unga mos muallif va yangi reviziya saqlanadi, ikkinchi PUT Conflict oladi va GET g‘olibning raqamini beradi

## BR-MAP-009

[BR-MAP-009](../rules/map.md#br-map-009) Xaritani hisoblab ko‘rish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/production_map/tests/compile_run.rs:98`](../../../src/core/production_map/tests/compile_run.rs#L98) `compile_map_rejects_cycles` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/compile_run.rs:126`](../../../src/core/production_map/tests/compile_run.rs#L126) `compile_map_validates_dynamic_rezka_frame_groups` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/compile_run.rs:159`](../../../src/core/production_map/tests/compile_run.rs#L159) `run_map_evaluates_formulas_and_generates_task_drafts` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/compile_run.rs:217`](../../../src/core/production_map/tests/compile_run.rs#L217) `run_map_stops_at_condition_when_runtime_variable_is_missing` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/compile_run.rs:234`](../../../src/core/production_map/tests/compile_run.rs#L234) `run_map_rejects_non_positive_node_qty` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/production_map_validation.rs:68`](../../../src/http/admin_route_tests/production_map_validation.rs#L68) `production_map_allows_laminatsiya_at_1050_rubber` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Siklga ega xaritani tuzish Cycle bilan rad etiladi. [`tekshiruv`:106](../../../src/core/production_map/tests/compile_run.rs#L106)

**Given** kadr guruhlarining yig‘indisi i64 dan oshadi

**When** compile

**Then** InvalidRezkaFrameGroups, execution yo‘q

## BR-MAP-010

[BR-MAP-010](../rules/map.md#br-map-010) Pending Move · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/core/production_map/tests/pending_move.rs:159`](../../../src/core/production_map/tests/pending_move.rs#L159) `pending_move_persists_tail_after_all_existing_target_orders` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/pending_move.rs:173`](../../../src/core/production_map/tests/pending_move.rs#L173) `pending_move_preserves_own_preflight_and_batch_atomicity` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/pending_move.rs:227`](../../../src/core/production_map/tests/pending_move.rs#L227) `pending_move_rejects_live_session_even_if_queue_row_is_missing` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/batch_move_advanced.rs:123`](../../../src/http/admin_route_tests/batch_move_advanced.rs#L123) `production_map_batch_move_is_all_or_nothing` — o‘tdi [E04](../test-runs.md#e04)
- [`test/production_map_pending_move_test.dart:126`](../../../../accord_mobile_v2/test/production_map_pending_move_test.dart#L126) `pending move: HTTP sends only the selected order and canonical apparatus` — o‘tdi [V01](../test-runs.md#v01)
- [`src/core/production_map/tests/pending_move.rs:256`](../../../src/core/production_map/tests/pending_move.rs#L256) `pending_move_rejects_stale_queue_without_changing_maps_or_sequences` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:1266`](../../../src/core/production_map/tests/service_flow.rs#L1266) `normal_move_rejects_started_order_and_requires_pause_transfer` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/batch_move_advanced.rs:4`](../../../src/http/admin_route_tests/batch_move_advanced.rs#L4) `production_map_batch_move_keeps_laminatsiya_alternatives_in_group` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Saqlagichdan qayta o‘qilganda B nishon navbatidagi C va D dan keyin turadi. [`tekshiruv`:165](../../../src/core/production_map/tests/pending_move.rs#L165)

**Given** ikkita pending buyurtmani birga ko‘chirish rejalangan

**When** birinchisida Start avval saqlanadi, so‘ng oldingi ro‘yxat bilan batch ko‘chirish bajariladi

**Then** butun ko‘chirish rad etiladi, ikkala xarita va ikkala navbatda ham ikkinchi buyurtma yolg‘iz ko‘chmaydi, birinchi ish faol qoladi

## BR-MAP-011

[BR-MAP-011](../rules/map.md#br-map-011) Apparatus Transfer · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`src/http/admin_route_tests/batch_move_advanced.rs:253`](../../../src/http/admin_route_tests/batch_move_advanced.rs#L253) `paused_order_transfer_route_moves_state_and_is_idempotent` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/postgres_production_map/transfer/tests.rs:119`](../../../src/db/postgres_production_map/transfer/tests.rs#L119) `postgres_requeued_transfer_rechecks_session_and_preserves_pending` — DB testi bajarilmadi
- [`src/db/postgres_production_map/materials/rules_tests.rs:20`](../../../src/db/postgres_production_map/materials/rules_tests.rs#L20) `consumed_stock_cannot_follow_an_apparatus_transfer` — o‘tdi [E26](../test-runs.md#e26)
- [`src/db/postgres_production_map/materials/rules_tests.rs:40`](../../../src/db/postgres_production_map/materials/rules_tests.rs#L40) `apparatus_transfer_events_keep_old_and_new_canonical_ids` — o‘tdi [E26](../test-runs.md#e26)
- [`src/core/production_map/transfer/service_tests.rs:29`](../../../src/core/production_map/transfer/service_tests.rs#L29) `exact_id_transfer_reassigns_identity_and_keeps_target_display_snapshot` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/transfer/service_tests.rs:48`](../../../src/core/production_map/transfer/service_tests.rs#L48) `transfer_identity_is_independent_of_display_rename` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/transfer/service_tests.rs:63`](../../../src/core/production_map/transfer/service_tests.rs#L63) `transfer_rejects_title_only_and_mismatched_identity` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:1061`](../../../src/core/production_map/tests/service_flow.rs#L1061) `apparatus_transfer_cannot_bypass_frozen_or_completed_stage_state` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:1164`](../../../src/core/production_map/tests/service_flow.rs#L1164) `apparatus_transfer_preserves_parent_wip_lineage` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:1228`](../../../src/core/production_map/tests/service_flow.rs#L1228) `flexo_transfer_uses_the_same_path_as_other_pechat` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:869`](../../../src/core/production_map/tests/service_flow.rs#L869) `paused_order_can_transfer_between_compatible_pechat_apparatuses_atomically` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/printing_transfer.rs:203`](../../../src/core/production_map/tests/printing_transfer.rs#L203) `printing_transfer_can_fail_over_again_and_replay_without_changing_newer_work` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/printing_transfer.rs:57`](../../../src/core/production_map/tests/printing_transfer.rs#L57) `printing_transfer_accepts_detached_rolls_and_preserves_all_output_history` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/printing_transfer.rs:368`](../../../src/core/production_map/tests/printing_transfer.rs#L368) `printing_transfer_moves_only_its_mounted_input_ownership` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/printing_transfer.rs:640`](../../../src/core/production_map/tests/printing_transfer.rs#L640) `printing_transfer_preserves_opening_wip_intake_and_moves_its_mounted_owner` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/printing_transfer.rs:241`](../../../src/core/production_map/tests/printing_transfer.rs#L241) `printing_transfer_leaves_downstream_waiting_in_use_and_processed_rolls_untouched` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/printing_transfer.rs:141`](../../../src/core/production_map/tests/printing_transfer.rs#L141) `printing_transfer_resumes_temporary_pause_without_synthetic_output` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/printing_transfer.rs:437`](../../../src/core/production_map/tests/printing_transfer.rs#L437) `printing_transfer_revalidates_target_tooling_and_required_materials_before_resume` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/printing_transfer.rs:311`](../../../src/core/production_map/tests/printing_transfer.rs#L311) `printing_transfer_selects_existing_alternative_and_preserves_other_occurrences` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/printing_transfer.rs:590`](../../../src/core/production_map/tests/printing_transfer.rs#L590) `printing_transfer_stays_paused_when_target_is_busy_and_preserves_its_queue` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/requeued_transfer.rs:238`](../../../src/core/production_map/tests/requeued_transfer.rs#L238) `requeued_transfer_does_not_accept_an_unmarked_pending_session` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/requeued_transfer.rs:271`](../../../src/core/production_map/tests/requeued_transfer.rs#L271) `requeued_transfer_keeps_legacy_paused_receipts_readable` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/requeued_transfer.rs:31`](../../../src/core/production_map/tests/requeued_transfer.rs#L31) `requeued_transfer_preserves_pending_session_output_materials_and_resume` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Ko‘chirilgan ish paused, nishonda Resume dan so‘ng in_progress. Takror avvalgi transfer ID sini beradi. [`tekshiruv`:391](../../../src/http/admin_route_tests/batch_move_advanced.rs#L391) · [`tekshiruv`:418](../../../src/http/admin_route_tests/batch_move_advanced.rs#L418) · [`tekshiruv`:430](../../../src/http/admin_route_tests/batch_move_advanced.rs#L430)

**Given** A da pauza, ishchi faqat A ga biriktirilgan

**When** B ga transferdan keyin o‘sha ishchi Resume

**Then** B tayinlovi yo‘qligi sabab Resume rad, ko‘chirilgan sessiya B da paused qoladi, A da ikkinchi sessiya ochilmaydi

## BR-MAP-012

[BR-MAP-012](../rules/map.md#br-map-012) Stage yakuni · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/production_map/stage_execution_tests.rs:80`](../../../src/core/production_map/stage_execution_tests.rs#L80) `first_finisher_report_does_not_close_an_active_peer` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:114`](../../../src/core/production_map/stage_execution_tests.rs#L114) `late_upstream_closing_requests_only_missing_reports` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:151`](../../../src/core/production_map/stage_execution_tests.rs#L151) `waiting_or_in_use_input_prevents_whole_stage_completion` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:188`](../../../src/core/production_map/stage_execution_tests.rs#L188) `new_work_invalidates_older_report_but_does_not_erase_it` — o‘tdi [E04](../test-runs.md#e04)
- [`test/stage_work_control_test.dart:5`](../../../../accord_mobile_v2/test/stage_work_control_test.dart#L5) `late upstream closing prompts only an unreported completed execution` — o‘tdi [V01](../test-runs.md#v01)
- [`src/core/production_map/progress_session/stage_lifecycle_tests.rs:164`](../../../src/core/production_map/progress_session/stage_lifecycle_tests.rs#L164) `alternative_operation_cannot_be_inferred_from_apparatus_queue_states` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/progress_session/stage_lifecycle_tests.rs:124`](../../../src/core/production_map/progress_session/stage_lifecycle_tests.rs#L124) `alternatives_do_not_merge_repeated_rezka_occurrences` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:259`](../../../src/core/production_map/stage_execution_tests.rs#L259) `audit_during_active_work_does_not_finish_it` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:135`](../../../src/core/production_map/stage_execution_tests.rs#L135) `late_upstream_without_new_output_closes_already_reported_downstream` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:208`](../../../src/core/production_map/stage_execution_tests.rs#L208) `local_completion_ignores_active_peer_and_open_upstream_but_not_available_input` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:228`](../../../src/core/production_map/stage_execution_tests.rs#L228) `local_completion_requires_own_finished_execution_and_its_accepted_report` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:243`](../../../src/core/production_map/stage_execution_tests.rs#L243) `retry_does_not_steal_last_report_position` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:165`](../../../src/core/production_map/stage_execution_tests.rs#L165) `unclaimed_input_defers_notification_but_not_manual_accounting` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/stage_execution_tests.rs:69`](../../../src/core/production_map/stage_execution_tests.rs#L69) `unused_candidates_are_not_required` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/cooperative_visibility.rs:89`](../../../src/core/production_map/tests/cooperative_visibility.rs#L89) `local_report_on_repeated_machine_uses_latest_occurrence_without_closing_upstream` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:366`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L366) `repeated_laminator_source_controls_start_and_linked_completion_use_the_exact_later_occurrence` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Birinchi yakun hisobotidan keyin yonma-yon ish davom etsa umumiy bosqich hali tugamagan. [`tekshiruv`:87](../../../src/core/production_map/stage_execution_tests.rs#L87) · [`tekshiruv`:88](../../../src/core/production_map/stage_execution_tests.rs#L88)

**Given** bitta uskuna ikki stage_node_id da, birinchida eski hisobot, ikkinchida protokol sessiyasi va Waiting kirim bor

**When** birinchi bosqichning oxirgi hisoboti saqlanadi

**Then** ikkinchi bosqich Waiting bilan ochiq, legacy hisobot uni tugallamaydi va order ProductionCompleted bo‘lmaydi

## BR-MAP-013

[BR-MAP-013](../rules/map.md#br-map-013) Barcha buyurtmalarni favqulodda tozalash · **IMPLEMENTED** · qisman · tranzaksiya qisman

- [`tests/order_reset_e2e.rs:41`](../../../tests/order_reset_e2e.rs#L41) `order_reset_restores_a_real_database_to_the_pre_order_snapshot` — DB testi bajarilmadi

**Given** backup holati ready, verified false bo‘lib qolgan

**When** kutish muddati tugaydi

**Then** reset chaqirilmaydi, buyurtma va progress saqlanadi

## BR-MAP-014

[BR-MAP-014](../rules/map.md#br-map-014) Telegramdan pending qabul qilish · **VERIFIED** · qisman · takror qisman

- [`src/telegram/order_tests.rs:130`](../../../src/telegram/order_tests.rs#L130) `image_upload_requires_one_of_four_sides_before_review` — o‘tdi [E24](../test-runs.md#e24)
- **Tayanch** [`src/core/pending_orders.rs:135`](../../../src/core/pending_orders.rs#L135) `pending_order_requires_valid_frame_dimensions_and_identity` — o‘tdi [E23](../test-runs.md#e23)
- [`src/core/pending_orders.rs:202`](../../../src/core/pending_orders.rs#L202) `pending_flexo_accepts_custom_allowance_and_rejects_invalid_values` — o‘tdi [E23](../test-runs.md#e23)
- [`src/telegram/automatic_orders/tests.rs:16`](../../../src/telegram/automatic_orders/tests.rs#L16) `automatic_telegram_intake_is_atomic_retry_safe_and_preserves_pending_failures` — ishga tushirilmadi, ignore

**Tayanch natijasi** Yaroqsiz kadr o‘lchami, kasrli kadr soni va mos kelmagan pending ID rad etiladi. [`tekshiruv`:141](../../../src/core/pending_orders.rs#L141) · [`tekshiruv`:148](../../../src/core/pending_orders.rs#L148) · [`tekshiruv`:151](../../../src/core/pending_orders.rs#L151)

**Given** ayni Telegram egasi va order_number bilan ikkita turli rasm bor

**When** parallel Review tasdiqlanadi

**Then** faqat bitta pending ID, birinchi saqlangan payload, image_id va rasm baytlari bir so‘rovdan, takror boshqa rasm bilan yozuvni almashtirmaydi

## BR-MAP-015

[BR-MAP-015](../rules/map.md#br-map-015) Pendingdan avtomatik xarita ochish · **IMPLEMENTED** · qisman · PG bajarilmagan

- [`src/telegram/automatic_orders/tests.rs:16`](../../../src/telegram/automatic_orders/tests.rs#L16) `automatic_telegram_intake_is_atomic_retry_safe_and_preserves_pending_failures` — ishga tushirilmadi, ignore
- [`src/core/pending_orders.rs:155`](../../../src/core/pending_orders.rs#L155) `pending_completion_preserves_identity_and_accepts_normal_editor_values` — o‘tdi [E23](../test-runs.md#e23)

**Given** avtomatik completion bilan brigader manual completion bir ID ga keldi

**When** ikkala yo‘l parallel ishlaydi

**Then** ikkala yo‘l bir xil saqlangan completion ni ko‘radi, bitta ish xaritasi va unga mos andoza bor. Yangi natija belgisi faqat bittasida, live va jadvalga faqat shu yo‘l chiqadi

## BR-MAP-016

[BR-MAP-016](../rules/map.md#br-map-016) Buyurtmani tashqi jadvalga chiqarish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/google_sheets/tests.rs:12`](../../../src/google_sheets/tests.rs#L12) `order_sheet_row_matches_legacy_excel_columns` — o‘tdi [E23](../test-runs.md#e23)
- [`src/google_sheets/tests.rs:91`](../../../src/google_sheets/tests.rs#L91) `order_sheet_row_marks_flexo_orders_with_f` — o‘tdi [E23](../test-runs.md#e23)
- [`src/google_sheets/tests.rs:136`](../../../src/google_sheets/tests.rs#L136) `missing_order_rows_skips_existing_sheet_codes` — o‘tdi [E23](../test-runs.md#e23)
- [`src/google_sheets/tests.rs:236`](../../../src/google_sheets/tests.rs#L236) `multi_product_order_sheet_uses_combined_width` — o‘tdi [E23](../test-runs.md#e23)

**Tayanch natijasi** Eski jadval uchun qator 16 katakdan iborat, sinovdagi oxirgi qiymat 750. Tashqi append bajarilmagan. [`tekshiruv`:74](../../../src/google_sheets/tests.rs#L74) · [`tekshiruv`:87](../../../src/google_sheets/tests.rs#L87)

**Given** ikki yozuvchi bir kodni tashqi jadvalda topmadi, sinov adapterida noyoblik cheklovi yo‘q

**When** ikkala o‘qish tugagach ikkala append ham muvaffaqiyatli bajariladi

**Then** ikki append chaqiruvi va ikki satr kuzatiladi, ERP dagi buyurtma ID si bitta qoladi. Haqiqiy tashqi jadvalning himoyasi UNKNOWN

## BR-MAP-017

[BR-MAP-017](../rules/map.md#br-map-017) Buyurtmani o‘chirish · **CONFLICT** · qisman · qatlamlararo test yo‘q

- [`src/core/production_map/tests/order_control.rs:1547`](../../../src/core/production_map/tests/order_control.rs#L1547) `delete_uses_current_three_conditions_and_returns_all_blockers` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1752`](../../../src/core/production_map/tests/order_control.rs#L1752) `delete_ignores_downstream_alternative_queue_heads` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1775`](../../../src/core/production_map/tests/order_control.rs#L1775) `delete_blocks_initial_queue_head_even_without_started_work` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1796`](../../../src/core/production_map/tests/order_control.rs#L1796) `delete_checks_every_candidate_of_the_initial_alternative_stage` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1865`](../../../src/core/production_map/tests/order_control.rs#L1865) `delete_retains_raw_material_block_and_never_unlinks_automatically` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1898`](../../../src/core/production_map/tests/order_control.rs#L1898) `delete_retains_work_history_block_on_downstream_apparatus` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1924`](../../../src/core/production_map/tests/order_control.rs#L1924) `delete_keeps_unknown_historical_apparatus_block_without_exposing_id` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:1948`](../../../src/core/production_map/tests/order_control.rs#L1948) `delete_blocks_opening_wip_without_work_or_material` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_history.rs:4`](../../../src/http/admin_route_tests/queue_history.rs#L4) `early_close_unstarted_order_route_retains_history_and_rejects_delete` — o‘tdi [E04](../test-runs.md#e04)
- [`test/admin_production_map_order_delete_test_part.dart:11`](../../../../accord_mobile_v2/test/admin_production_map_order_delete_test_part.dart#L11) `order delete from $tab: $outcome with immutable sequences` — o‘tdi [V02](../test-runs.md#v02)

**Given** A → B, order A da ikkinchi, B da birinchi, hech qanday tarix, sinov, material va opening yo‘q

**When** bir xil xaritani ikki mustaqil nusxada V2 TestMode va ERP orqali o‘chirish

**Then** ERP nusxasida ID xarita va navbatlardan ketadi, V2 TestMode nusxasida B birinchi bo‘lgani uchun rad, ikkala navbatda ham ID qoladi
