# Navbat va reja · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-queue) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/queue.md) · [Kirish va SQL](../trace/queue.md) · [Sinovlar](../coverage/queue.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-QUEUE-001

[BR-QUEUE-001](../rules/queue.md#br-queue-001) Navbatni yig‘ish · **CONFLICT** · qisman

- [`src/core/production_map/queue_state/tests.rs:158`](../../../src/core/production_map/queue_state/tests.rs#L158) `effective_sequence_appends_unsequenced_orders_oldest_first` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:196`](../../../src/core/production_map/queue_state/tests.rs#L196) `effective_sequence_excludes_frozen_orders_without_readding_them` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:357`](../../../src/core/production_map/queue_state/tests.rs#L357) `effective_sequence_only_contains_visible_unique_ids` — o‘tdi [E03](../test-runs.md#e03)
- [`tests/queue_opening_projection.rs:305`](../../../tests/queue_opening_projection.rs#L305) `complete_queue_controls_and_store_reads_match_original_library` — **yiqildi** [E02](../test-runs.md#e02)
- [`src/core/production_map/queue_state/tests.rs:167`](../../../src/core/production_map/queue_state/tests.rs#L167) `effective_sequence_appends_new_orders_after_saved_sequence` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:185`](../../../src/core/production_map/queue_state/tests.rs#L185) `effective_sequence_skips_missing_orders` — o‘tdi [E03](../test-runs.md#e03)

**Given** stored A A, ko‘rinadigan C B A va B frozen

**When** B qayta ochilib navbat o‘qiladi

**Then** A bir marta, B va C manbaning teskari tartibida

## BR-QUEUE-002

[BR-QUEUE-002](../rules/queue.md#br-queue-002) Navbat ustuvorligi · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/core/production_map/queue_state/tests.rs:104`](../../../src/core/production_map/queue_state/tests.rs#L104) `strict_queue_start_and_resume_follow_the_current_sequence` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:144`](../../../src/core/production_map/queue_state/tests.rs#L144) `free_pick_resume_cannot_create_two_active_orders` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:289`](../../../src/core/production_map/queue_state/tests.rs#L289) `unordered_action_blocks_second_start_while_order_in_progress` — o‘tdi [E03](../test-runs.md#e03)
- [`tests/temporary_pause.rs:309`](../../../tests/temporary_pause.rs#L309) `strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` — o‘tdi [E02](../test-runs.md#e02)
- [`src/core/production_map/queue_state/tests.rs:68`](../../../src/core/production_map/queue_state/tests.rs#L68) `first_actionable_prioritizes_in_progress_order` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:59`](../../../src/core/production_map/queue_state/tests.rs#L59) `first_actionable_skips_completed_orders` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:94`](../../../src/core/production_map/queue_state/tests.rs#L94) `paused_work_keeps_sequence_priority_without_occupying_the_apparatus` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:276`](../../../src/core/production_map/queue_state/tests.rs#L276) `unordered_action_allows_any_pending_order` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:299`](../../../src/core/production_map/queue_state/tests.rs#L299) `unordered_action_allows_start_when_other_order_is_paused` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/tests/opening_wip.rs:1110`](../../../src/core/production_map/tests/opening_wip.rs#L1110) `hidden_completed_order_with_opening_wip_keeps_strict_queue_priority` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/queue_controls.rs:13`](../../../src/core/production_map/tests/queue_controls.rs#L13) `free_pick_rezka_exposes_start_for_waiting_lamination_wip_outside_queue_head` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/queue_controls.rs:18`](../../../src/core/production_map/tests/queue_controls.rs#L18) `strict_rezka_rejects_waiting_lamination_wip_outside_queue_head` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:2989`](../../../src/core/production_map/tests/service_flow.rs#L2989) `bosma_strict_sequence_rejects_stale_start_and_resume` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:2887`](../../../src/core/production_map/tests/service_flow.rs#L2887) `bosma_strict_sequence_uses_current_priority_for_start_and_resume` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/laminatsiya.rs:1083`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1083) `laminatsiya_queue_exposes_start_for_waiting_print_wip_behind_unready_queue_head` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Qat’iy navbatda keyingi buyurtmani oldin boshlash rad etilganda oldingi pauzalar saqlanadi. [`tekshiruv`:113](../../../src/core/production_map/queue_state/tests.rs#L113) · [`tekshiruv`:117](../../../src/core/production_map/queue_state/tests.rs#L117)

**Given** free pick va ikki paused order

**When** ikkita qurilma bir vaqtda Resume beradi

**Then** foydalanish mumkin bo‘lgan bitta apparatda active sessiya soni 1 dan oshmaydi, yutmagan orderning inputi ikkinchi marta sarflanmaydi

## BR-QUEUE-003

[BR-QUEUE-003](../rules/queue.md#br-queue-003) Siyosatni almashtirish · **VERIFIED** · qisman · kalit qisman

- [`tests/temporary_pause.rs:489`](../../../tests/temporary_pause.rs#L489) `configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` — o‘tdi [E02](../test-runs.md#e02)
- **Tayanch** [`test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart:177`](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart#L177) `canonical queue policy write sends an idempotency key` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** V2 siyosatni saqlash so‘roviga idempotency-key qo‘shadi. Serverdagi takror natijasi bu misolda sinalmagan. [`tekshiruv`:193](../../../../accord_mobile_v2/test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart#L193)

**Given** ikkita mijoz bir xil revisionni ko‘rdi

**When** birinchisi materialni, ikkinchisi discipline ni o‘zgartiradi

**Then** ikkinchi javobdagi revision yoki conflict qayd qilinadi. Keyingi GET birinchi yozuvdagi material policy yo‘qolmaganini ko‘rsatadi

## BR-QUEUE-004

[BR-QUEUE-004](../rules/queue.md#br-queue-004) Bitta o‘rinni siljitish · **VERIFIED** · qisman

- **Tayanch** [`src/core/production_map/sequence_move.rs:382`](../../../src/core/production_map/sequence_move.rs#L382) `canonical_delta_when_clamped_by_active_order_never_violates_barrier` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/temporary_pause.rs:406`](../../../tests/temporary_pause.rs#L406) `paused_order_moves_around_a_running_neighbor_without_crossing_its_barrier` — o‘tdi [E02](../test-runs.md#e02)
- [`src/db/postgres_production_map/sequence_move.rs:252`](../../../src/db/postgres_production_map/sequence_move.rs#L252) `oversized_events_fall_back_and_receipt_only_moves_remain_silent` — o‘tdi [E26](../test-runs.md#e26)
- [`src/http/admin_route_tests/production_map_save_order.rs:1025`](../../../src/http/admin_route_tests/production_map_save_order.rs#L1025) `production_map_sequence_move_versions_retries_and_strict_input` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/queue_reorder.rs:286`](../../../src/core/production_map/tests/queue_reorder.rs#L286) `reorder_command_retry_is_durable_and_does_not_undo_a_later_move` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/queue_reorder.rs:338`](../../../src/core/production_map/tests/queue_reorder.rs#L338) `reorder_version_is_apparatus_scoped_and_freeze_or_start_invalidates_it` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Ko‘chirish faol buyurtma chegarasiga qisqarganda delta qo‘llansa ham faol buyurtma oldinda qoladi. [`tekshiruv`:395](../../../src/core/production_map/sequence_move.rs#L395) · [`tekshiruv`:399](../../../src/core/production_map/sequence_move.rs#L399)

**Given** javob yo‘qolgan POST va keyingi boshqa siljitish

**When** dastlabki kalit qayta yuboriladi

**Then** oldingi natija qaytadi, yangi tartib qayta yozilmaydi

## BR-QUEUE-005

[BR-QUEUE-005](../rules/queue.md#br-queue-005) Butun navbatni yozish · **VERIFIED** · qisman

- [`src/core/production_map/queue_state/tests.rs:75`](../../../src/core/production_map/queue_state/tests.rs#L75) `print_preflight_is_a_persisted_active_state_without_starting_work` — o‘tdi [E03](../test-runs.md#e03)
- **Tayanch** [`src/http/admin_route_tests/production_map_save_order.rs:1080`](../../../src/http/admin_route_tests/production_map_save_order.rs#L1080) `production_map_sequence_rejects_unknown_and_wrong_apparatus_orders` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/queue_reorder.rs:31`](../../../src/core/production_map/tests/queue_reorder.rs#L31) `reorder_respects_running_and_preflight_barriers_but_not_paused_work` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Noma’lum buyurtma ham, boshqa apparat uchun tuzilgan buyurtma ham 400 qaytaradi. [`tekshiruv`:1117](../../../src/http/admin_route_tests/production_map_save_order.rs#L1117) · [`tekshiruv`:1135](../../../src/http/admin_route_tests/production_map_save_order.rs#L1135)

**Given** ro‘yxat o‘qilgach hold ochildi

**When** moved_order_id siz PUT

**Then** PrintPreflightActive, avvalgi tartib saqlanadi

## BR-QUEUE-006

[BR-QUEUE-006](../rules/queue.md#br-queue-006) Quvvat va tanaffus · **VERIFIED** · qisman · chegara qisman

- **Tayanch** [`src/core/production_map/capacity/tests.rs:587`](../../../src/core/production_map/capacity/tests.rs#L587) `queue_start_rejects_an_apparatus_during_active_downtime` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/capacity/tests.rs:502`](../../../src/core/production_map/capacity/tests.rs#L502) `active_unscheduled_execution_blocks_capacity_until_pause` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Rejali to‘xtash vaqtida Start CapacityUnavailable bilan rad etiladi. [`tekshiruv`:616](../../../src/core/production_map/capacity/tests.rs#L616)

**Given** tanaffus tugash soniyasi va ikki nomzod

**When** Start aynan chegarada

**Then** intervalning yopiq yoki ochiq chegarasi qayd qilinadi

## BR-QUEUE-007

[BR-QUEUE-007](../rules/queue.md#br-queue-007) Vaqt band qilish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/production_map/capacity/tests.rs:348`](../../../src/core/production_map/capacity/tests.rs#L348) `scheduler_respects_setup_cleanup_finite_capacity_and_idempotency` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/capacity/tests.rs:620`](../../../src/core/production_map/capacity/tests.rs#L620) `scheduler_allows_parallel_reservations_when_capacity_is_unlimited` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/capacity/tests.rs:659`](../../../src/core/production_map/capacity/tests.rs#L659) `scheduler_selects_the_earliest_compatible_alternative_apparatus` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/capacity/tests.rs:714`](../../../src/core/production_map/capacity/tests.rs#L714) `scheduler_rejects_an_apparatus_outside_the_order_route` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/temporary_pause/capacity.rs:84`](../../../tests/temporary_pause/capacity.rs#L84) `resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` — o‘tdi [E02](../test-runs.md#e02)

**Tayanch natijasi** Ayni band qilish qayta yuborilganda dastlabki reservation qaytadi. [`tekshiruv`:383](../../../src/core/production_map/capacity/tests.rs#L383)

**Given** bitta kalit va oldingi order, duration boshqa

**When** yana band qilinadi

**Then** eski reservation ID va eski muddat qaytadi, ikkinchi slot yaratilmaydi

## BR-QUEUE-008

[BR-QUEUE-008](../rules/queue.md#br-queue-008) Rezervatsiyani bekor qilish · **VERIFIED** · faqat ijobiy misol · ijobiy

- **Tayanch** [`src/core/production_map/capacity/tests.rs:774`](../../../src/core/production_map/capacity/tests.rs#L774) `cancelled_reservation_releases_capacity` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Bekor qilingan bandlov o‘rniga aynan o‘sha vaqtdan yangi bandlov boshlanishi mumkin. [`tekshiruv`:803](../../../src/core/production_map/capacity/tests.rs#L803)

**Given** bir xil slot va order uchun cancel va Start parallel

**When** ikkala javobdan keyin reservation va run holati olinadi

**Then** yagona reservation ID saqlanadi. Cancelled bilan active birga qolishi va qaysi amal ustunligi UNKNOWN
