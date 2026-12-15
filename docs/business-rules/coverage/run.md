# Ish sikli · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-run) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/run.md) · [Kirish va SQL](../trace/run.md) · [Sinovlar](../coverage/run.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-RUN-001

[BR-RUN-001](../rules/run.md#br-run-001) Start · **VERIFIED** · qisman

- [`src/core/production_map/queue_state/tests.rs:208`](../../../src/core/production_map/queue_state/tests.rs#L208) `start_and_complete_flow` — o‘tdi [E03](../test-runs.md#e03)
- [`tests/temporary_pause.rs:434`](../../../tests/temporary_pause.rs#L434) `current_first_order_can_start_after_its_color_preflight_passes` — o‘tdi [E02](../test-runs.md#e02)
- [`src/core/production_map/tests/service_flow.rs:3097`](../../../src/core/production_map/tests/service_flow.rs#L3097) `first_stage_pause_resume_complete_keeps_both_wips_available_for_laminatsiya` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/core/production_map/tests/service_flow.rs:4738`](../../../src/core/production_map/tests/service_flow.rs#L4738) `alternative_start_claims_only_the_scanned_wip_and_preserves_peer_visibility` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:4285`](../../../src/core/production_map/tests/service_flow.rs#L4285) `downstream_start_accepts_previous_stage_output_after_producer_resumes` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:3493`](../../../src/core/production_map/tests/service_flow.rs#L3493) `laminatsiya_with_unresolvable_previous_stage_cannot_start` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:1543`](../../../src/core/production_map/tests/service_flow.rs#L1543) `queue_action_controls_are_backend_owned_for_each_order_state` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:758`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L758) `alternative_apparatus_on_same_order_starts_without_waiting_for_peer_roll` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:99`](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L99) `queue_start_rejects_raw_material_stock_reserved_for_other_order` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:153`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L153) `queue_apparatus_identity_rejects_legacy_display_title` — o‘tdi [E29](../test-runs.md#e29)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:173`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L173) `legacy_queue_fields_normalize_once_at_the_http_boundary` — o‘tdi [E29](../test-runs.md#e29)
- [`src/core/production_map/service_mutation_guard_tests.rs:31`](../../../src/core/production_map/service_mutation_guard_tests.rs#L31) `same_apparatus_or_same_roll_cannot_overlap` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/service_mutation_guard_tests.rs:14`](../../../src/core/production_map/service_mutation_guard_tests.rs#L14) `independent_apparatuses_overlap_even_when_using_the_same_group` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:414`](../../../src/core/production_map/tests/service_flow.rs#L414) `queue_preflight_overlaps_independent_reads_without_relaxing_state_checks` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Muqobil apparat avvalgi WIP skanini talab qiladi. Ayni rulon bilan Startdan keyin order ikki mos apparatda ko‘rinadi. [`tekshiruv`:4807](../../../src/core/production_map/tests/service_flow.rs#L4807) · [`tekshiruv`:4849](../../../src/core/production_map/tests/service_flow.rs#L4849) · [`tekshiruv`:4850](../../../src/core/production_map/tests/service_flow.rs#L4850)

**Given** bitta order ikki telefonda pending

**When** bir vaqtda Start

**Then** bir input ikki marta band bo‘lmaganini DB dan tekshirish

## BR-RUN-002

[BR-RUN-002](../rules/run.md#br-run-002) Rang sinovini band qilish · **VERIFIED** · qisman · istisno qisman

- [`src/core/production_map/tests/print_preflight.rs:313`](../../../src/core/production_map/tests/print_preflight.rs#L313) `another_orders_preflight_blocks_start_with_a_distinct_reason` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/core/production_map/tests/print_preflight.rs:386`](../../../src/core/production_map/tests/print_preflight.rs#L386) `color_button_starts_preflight_and_locks_order_operations` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/temporary_pause.rs:434`](../../../tests/temporary_pause.rs#L434) `current_first_order_can_start_after_its_color_preflight_passes` — o‘tdi [E02](../test-runs.md#e02)

**Tayanch natijasi** Rang sinovi ishga tushganda navbat print_preflight ga o‘tadi va oddiy amallar ro‘yxati bo‘shaydi. [`tekshiruv`:419](../../../src/core/production_map/tests/print_preflight.rs#L419) · [`tekshiruv`:454](../../../src/core/production_map/tests/print_preflight.rs#L454)

**Given** expires_at_unix o‘tgan Running hold

**When** boshqa order Start

**Then** faol status saqlansa bandlik yo‘qolmaydi

## BR-RUN-003

[BR-RUN-003](../rules/run.md#br-run-003) Rang sinovini yakunlash · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`tests/temporary_pause.rs:434`](../../../tests/temporary_pause.rs#L434) `current_first_order_can_start_after_its_color_preflight_passes` — o‘tdi [E02](../test-runs.md#e02)
- [`src/core/production_map/tests/print_preflight.rs:138`](../../../src/core/production_map/tests/print_preflight.rs#L138) `passed_colour_freeze_keeps_detail_controls_without_starting_production` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/print_preflight.rs:107`](../../../src/core/production_map/tests/print_preflight.rs#L107) `reopen_colour_rejects_started_work_and_stale_persistence_requests` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/postgres_mini_order/order_edit/tests.rs:267`](../../../src/db/postgres_mini_order/order_edit/tests.rs#L267) `order_edit_postgres_atomic_save_history_and_races` — ishga tushirilmadi, ignore
- [`src/core/production_map/tests/print_preflight.rs:20`](../../../src/core/production_map/tests/print_preflight.rs#L20) `order_edit_preflight_allows_layout_changes_until_actual_start` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Running sinovida Start yopiq. Navbat boshidagi ish Passed dan so‘ng Start oladi. [`tekshiruv`:450](../../../tests/temporary_pause.rs#L450) · [`tekshiruv`:468](../../../tests/temporary_pause.rs#L468) · [`tekshiruv`:473](../../../tests/temporary_pause.rs#L473)

**Given** Passed hold va ikkita mijoz

**When** reopen va Start birga

**Then** Start holdni consumed qilgan bo‘lsa kech reopen Running ga qaytarmaydi, ikkinchi Start yozilmaydi

## BR-RUN-004

[BR-RUN-004](../rules/run.md#br-run-004) Muammo bilan muzlatish · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`src/core/production_map/tests/order_control.rs:431`](../../../src/core/production_map/tests/order_control.rs#L431) `assigned_replacement_worker_can_freeze_without_taking_work_ownership` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/order_control.rs:657`](../../../src/core/production_map/tests/order_control.rs#L657) `worker_issue_freezes_bosma_without_completion_metrics_and_unfreeze_restores_validation` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/queue_state/tests.rs:255`](../../../src/core/production_map/queue_state/tests.rs#L255) `frozen_order_cannot_resume_until_admin_unfreezes_it` — o‘tdi [E03](../test-runs.md#e03)
- [`src/http/admin_route_tests/queue_progress/bosma.rs:323`](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L323) `bosma_worker_issue_freezes_order_without_paint_report_or_completion_metrics` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/scoped_freeze.rs:262`](../../../tests/scoped_freeze.rs#L262) `worker_issue_freezes_only_its_stage_and_ten_healthy_rolls_remain_usable` — o‘tdi [E05](../test-runs.md#e05)
- [`src/core/production_map/service_mutation_guard_tests.rs:60`](../../../src/core/production_map/service_mutation_guard_tests.rs#L60) `broad_mutations_exclude_every_scoped_action` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** O‘rniga kelgan xodim freeze_performed_by da, asl ishchi worker_ref da qoladi. [`tekshiruv`:506](../../../src/core/production_map/tests/order_control.rs#L506) · [`tekshiruv`:507](../../../src/core/production_map/tests/order_control.rs#L507)

**Given** assigned master boshqa aparatchi ishlayotgan Rezka oldida

**When** izoh bilan muammo bildiradi

**Then** freeze hodisasi master nomida, oldingi ishlab chiqarish sessiyasi egasi o‘sha aparatchi bo‘lib qoladi

## BR-RUN-005

[BR-RUN-005](../rules/run.md#br-run-005) Merge · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/queue_progress/laminatsiya.rs:1375`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1375) `laminatsiya_merge_splices_same_order_wips_and_rejects_another_order` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/progress_session/laminatsiya_merge_tests.rs:4`](../../../src/core/production_map/progress_session/laminatsiya_merge_tests.rs#L4) `laminatsiya_merge_requires_matching_complete_kadr_metadata` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/progress_qr_lineage.rs:184`](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) `progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/postgres_production_map/queue/helpers_tests.rs:72`](../../../src/db/postgres_production_map/queue/helpers_tests.rs#L72) `merge_write_rejects_a_stale_current_input` — o‘tdi [E26](../test-runs.md#e26)
- [`src/db/tests/rezka_lineage_cutover.rs:38`](../../../src/db/tests/rezka_lineage_cutover.rs#L38) `rezka_lineage_payload_cutover_backfills_and_drops_mirrors` — DB testi bajarilmadi
- [`src/core/production_map/queue_state/tests.rs:243`](../../../src/core/production_map/queue_state/tests.rs#L243) `merge_keeps_only_an_in_progress_order_in_progress` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/tests/opening_wip.rs:1058`](../../../src/core/production_map/tests/opening_wip.rs#L1058) `opening_wip_merge_control_requires_another_waiting_roll` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:519`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) `repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/laminatsiya.rs:1380`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1380) `cold_glue_merge_splices_same_order_wips_and_rejects_another_order` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/service_mutation_guard_tests.rs:31`](../../../src/core/production_map/service_mutation_guard_tests.rs#L31) `same_apparatus_or_same_roll_cannot_overlap` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/service_mutation_guard_tests.rs:86`](../../../src/core/production_map/service_mutation_guard_tests.rs#L86) `opposite_resource_order_and_waiter_cancellation_do_not_split_locks` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Laminatsiyada boshqa order ruloni 400 oladi. Mos rulonga merge voqeasi va 0.15 chiqindi yoziladi. [`tekshiruv`:1707](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1707) · [`tekshiruv`:1735](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1735) · [`tekshiruv`:1736](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1736)

**Given** bir waiting kirim va ikki active Rezka

**When** ikkalasi Merge qiladi

**Then** bitta batch uchun ko‘pi bilan bitta faol used_by_session_id, ikkinchi active lineage ga nusxa kirmaydi

## BR-RUN-006

[BR-RUN-006](../rules/run.md#br-run-006) Roll Complete · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/queue_progress/rezka.rs:404`](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L404) `rezka_roll_complete_skips_issue_frame_qr_and_persists_issue` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:5498`](../../../src/core/production_map/tests/service_flow.rs#L5498) `roll_complete_final_output_can_be_received_as_finished_goods` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/queue_state/tests.rs:34`](../../../src/core/production_map/queue_state/tests.rs#L34) `progress_output_actions_have_one_canonical_classification` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/tests/service_flow.rs:2633`](../../../src/core/production_map/tests/service_flow.rs#L2633) `final_stage_pause_output_is_finished_goods_while_work_resumes` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/rezka.rs:806`](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L806) `rezka_consumes_laminatsiya_wip_and_creates_distinct_frame_wips` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Muammoli kadrdan tashqari 1, 2, 4 indekslar uchun uchta chop, faqat muammoli yakunda chop soni nol. [`tekshiruv`:502](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L502) · [`tekshiruv`:504](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L504) · [`tekshiruv`:581](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L581)

**Given** avvalgi javob kelmagan, Rezka kadr sikli revisioni yangilangan

**When** oldingi revisionni talab qilgan roll_complete qayta yuboriladi

**Then** eski sikl bo‘yicha ikkinchi saqlangan kadr yoki QR bo‘lmasligi va conflict javobi tekshiriladi

## BR-RUN-007

[BR-RUN-007](../rules/run.md#br-run-007) Finish / Complete · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/queue_progress/laminatsiya.rs:889`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L889) `laminatsiya_complete_keeps_state_successful_when_progress_print_fails` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/layer_remainder_wip.rs:211`](../../../tests/layer_remainder_wip.rs#L211) `waiting_remainder_keeps_roll_completion_partial_until_last_input` — o‘tdi [E01](../test-runs.md#e01)
- [`src/core/production_map/queue_state/tests.rs:208`](../../../src/core/production_map/queue_state/tests.rs#L208) `start_and_complete_flow` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/tests/service_flow.rs:3547`](../../../src/core/production_map/tests/service_flow.rs#L3547) `laminatsiya_complete_requires_previous_stage_qr` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/laminatsiya_notices.rs:4`](../../../src/http/admin_route_tests/queue_progress/laminatsiya_notices.rs#L4) `laminatsiya_complete_with_both_leftovers_stays_in_history` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Laminatsiya navbati va batch completed, printer uchun queued qaytadi. Jismoniy chop tugagani tekshirilmagan. [`tekshiruv`:974](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L974) · [`tekshiruv`:978](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L978) · [`tekshiruv`:980](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L980)

**Given** oxirgi input yopilayotganida shu bosqich uchun yangi upstream Waiting keladi

**When** Complete bilan yangi kirim parallel saqlanadi, bosqich qayta o‘qiladi

**Then** tugallanmagan yangi input ko‘rinib tursa butun order production_completed deb olinmaydi, birinchi hisobot yo‘qolmaydi

## BR-RUN-008

[BR-RUN-008](../rules/run.md#br-run-008) Hodisani takrorlash · **VERIFIED** · qisman · actor qisman

- **Tayanch** [`src/db/postgres_production_map/queue/helpers_tests.rs:14`](../../../src/db/postgres_production_map/queue/helpers_tests.rs#L14) `queue_event_replay_requires_original_stage_and_payload` — o‘tdi [E26](../test-runs.md#e26)

**Tayanch natijasi** Ayni tarkib mos, bosqichi yoki ma’lumoti o‘zgargan qayta so‘rov avvalgi voqeaga mos kelmaydi. [`tekshiruv`:51](../../../src/db/postgres_production_map/queue/helpers_tests.rs#L51) · [`tekshiruv`:59](../../../src/db/postgres_production_map/queue/helpers_tests.rs#L59) · [`tekshiruv`:68](../../../src/db/postgres_production_map/queue/helpers_tests.rs#L68)

**Given** bir event saqlangan

**When** shu ID bilan avval aynan, keyin boshqa actor yuboriladi

**Then** birinchi replay, ikkinchi rad, bitta event
