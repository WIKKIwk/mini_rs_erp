# WIP va kelib chiqish · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-wip) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/wip.md) · [Kirish va SQL](../trace/wip.md) · [Sinovlar](../coverage/wip.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-WIP-001

[BR-WIP-001](../rules/wip.md#br-wip-001) WIP yo‘lini aniqlash · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/core/production_map/wip_route_tests.rs:110`](../../../src/core/production_map/wip_route_tests.rs#L110) `repeated_canonical_destination_cannot_choose_an_occurrence` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:187`](../../../src/core/production_map/wip_route_tests.rs#L187) `claimed_route_pin_is_not_replaced_by_a_later_equivalent_machine` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:154`](../../../src/core/production_map/wip_route_tests.rs#L154) `route_save_guard_allows_safe_conversion_and_rejects_orphaning` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:849`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L849) `already_edited_legacy_map_with_deleted_producer_reports_precise_route_error` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:590`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L590) `edited_destination_old_physical_qr_previews_repeatedly_and_completes_at_pinned_cut2` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:800`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L800) `map_save_protects_waiting_route_from_ambiguous_or_deleted_producer_edit` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:711`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L711) `old_destination_two_alternative_workers_cannot_claim_the_same_roll` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:783`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L783) `qr_only_and_explicit_batch_claims_share_the_same_roll_guard` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:982`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L982) `remapped_wip_keeps_worker_assignment_and_strict_sequence_restrictions` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:458`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L458) `repeated_cut_apparatus_old_qr_starts_only_at_the_later_alternative_occurrence` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:933`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L933) `stale_destination_cannot_recover_an_already_owned_or_processed_physical_roll` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow_wip_route_continuity.rs:878`](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L878) `valid_explicit_destination_is_not_broadened_to_an_unrelated_cutting_branch` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:225`](../../../src/core/production_map/wip_route_tests.rs#L225) `claimed_consumer_survives_removal_of_an_unused_original_alternative` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:120`](../../../src/core/production_map/wip_route_tests.rs#L120) `claimed_processed_or_dirty_waiting_roll_is_not_rerouted` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:257`](../../../src/core/production_map/wip_route_tests.rs#L257) `consumed_legacy_canonical_pair_identifies_an_existing_route_without_remapping` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:95`](../../../src/core/production_map/wip_route_tests.rs#L95) `destination_requires_original_canonical_membership_not_a_title_or_operation` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:46`](../../../src/core/production_map/wip_route_tests.rs#L46) `explicit_valid_target_is_preserved_even_with_other_future_branch` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:141`](../../../src/core/production_map/wip_route_tests.rs#L141) `missing_destination_from_map_extension_remains_supported_with_exact_source` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:65`](../../../src/core/production_map/wip_route_tests.rs#L65) `missing_or_replaced_producer_identity_is_never_guessed` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:85`](../../../src/core/production_map/wip_route_tests.rs#L85) `multiple_immediate_logical_stages_are_ambiguous` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:215`](../../../src/core/production_map/wip_route_tests.rs#L215) `representative_edge_exposes_all_canonical_peers_in_the_successor_group` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:32`](../../../src/core/production_map/wip_route_tests.rs#L32) `stale_destination_resolves_exact_reported_group_without_changing_printed_identity` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/wip_route_tests.rs:290`](../../../src/core/production_map/wip_route_tests.rs#L290) `unpinned_active_input_protects_its_actual_consumer_in_the_exact_group` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/service_mutation_guard_tests.rs:31`](../../../src/core/production_map/service_mutation_guard_tests.rs#L31) `same_apparatus_or_same_roll_cannot_overlap` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/service_mutation_guard_tests.rs:14`](../../../src/core/production_map/service_mutation_guard_tests.rs#L14) `independent_apparatuses_overlap_even_when_using_the_same_group` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Takrorlangan canonical nishonda aniq bosqichni ajratib bo‘lmasa WipRouteAmbiguous olinadi. [`tekshiruv`:113](../../../src/core/production_map/wip_route_tests.rs#L113)

**Given** bir xil uskuna ikki occurrence da va bir rulon pinned

**When** ikkinchisi yo‘li o‘zgarib birinchisi Start oladi

**Then** birinchi bog‘langan occurrence o‘rniga ikkinchisi tanlanmaydi, aniq manba topilmasa yangi claim va sessiya yaratilmaydi

## BR-WIP-002

[BR-WIP-002](../rules/wip.md#br-wip-002) Opening WIP kiritish · **VERIFIED** · qisman · chegara qisman

- **Tayanch** [`src/core/production_map/tests/opening_wip.rs:210`](../../../src/core/production_map/tests/opening_wip.rs#L210) `opening_wip_creates_unique_batches_and_replays_idempotently` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/opening_wip.rs:262`](../../../src/core/production_map/tests/opening_wip.rs#L262) `opening_wip_requires_roll_passport_metrics_for_entry_operation` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/opening_wip.rs:404`](../../../src/core/production_map/tests/opening_wip.rs#L404) `opening_wip_rejects_non_entry_apparatus_and_started_order` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/opening_wip.rs:439`](../../../src/core/production_map/tests/opening_wip.rs#L439) `opening_wip_idempotency_conflict_fails_closed` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/opening_wip.rs:620`](../../../src/core/production_map/tests/opening_wip.rs#L620) `opening_wip_source_allows_each_legal_next_stage_alternative` — o‘tdi [E04](../test-runs.md#e04)
- [`test/admin_opening_wip_api_test.dart:29`](../../../../accord_mobile_v2/test/admin_opening_wip_api_test.dart#L29) `serializes the complete Opening WIP roll passport` — o‘tdi [V02](../test-runs.md#v02)
- [`test/admin_opening_wip_wizard_test.dart:613`](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L613) `rezka Opening WIP requires diameter per roll` — o‘tdi [V10](../test-runs.md#v10)
- [`test/admin_opening_wip_wizard_test.dart:579`](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L579) `source selector keeps map alternatives and excludes the final stage` — o‘tdi [V10](../test-runs.md#v10)
- [`test/admin_opening_wip_wizard_test.dart:49`](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L49) `admin creates distinct measured batches from selectable fields` — o‘tdi [V10](../test-runs.md#v10)
- [`src/core/production_map/tests/opening_wip.rs:297`](../../../src/core/production_map/tests/opening_wip.rs#L297) `opening_wip_location_must_be_a_real_apparatus_in_the_order_map` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/opening_wip.rs:698`](../../../src/core/production_map/tests/opening_wip.rs#L698) `opening_wip_source_can_be_reused_after_its_target_stage_is_completed` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Bir kirimdagi ikki rulonning ID va QR lari farqli. Takror so‘rov asl natijaga teng. [`tekshiruv`:236](../../../src/core/production_map/tests/opening_wip.rs#L236) · [`tekshiruv`:237](../../../src/core/production_map/tests/opening_wip.rs#L237) · [`tekshiruv`:251](../../../src/core/production_map/tests/opening_wip.rs#L251)

**Given** 500 va 501 ta yaroqli passport

**When** ikkita yangi kalit bilan create

**Then** 500 limit ichida, 501 uchun intake yo‘q

## BR-WIP-003

[BR-WIP-003](../rules/wip.md#br-wip-003) Opening kirimini topish · **VERIFIED** · qisman · rollar qisman

- [`src/core/production_map/tests/opening_wip.rs:126`](../../../src/core/production_map/tests/opening_wip.rs#L126) `strict_queue_rejects_opening_wip_outside_sequence_head` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/opening_wip.rs:464`](../../../src/core/production_map/tests/opening_wip.rs#L464) `opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/opening_wip.rs:941`](../../../src/core/production_map/tests/opening_wip.rs#L941) `mixed_opening_and_production_wip_accept_either_without_consuming_the_other` — o‘tdi [E04](../test-runs.md#e04)
- [`test/admin_opening_wip_wizard_test.dart:831`](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L831) `tapping Opening WIP opens details and reprints its QR` — o‘tdi [V10](../test-runs.md#v10)
- [`src/core/production_map/tests/service_flow.rs:6066`](../../../src/core/production_map/tests/service_flow.rs#L6066) `opening_wip_snapshot_uses_the_same_final_roll_rule_as_completion` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/opening_wip.rs:77`](../../../src/http/admin_route_tests/opening_wip.rs#L77) `opening_wip_qr_report_finds_batch_without_apparatus_or_order` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/http/admin_route_tests/opening_wip.rs:149`](../../../src/http/admin_route_tests/opening_wip.rs#L149) `opening_wip_worker_lookup_is_qr_exact_and_apparatus_scoped` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/opening_wip.rs:374`](../../../src/http/admin_route_tests/opening_wip.rs#L374) `opening_wip_from_print_source_reopens_completed_lamination` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Mos so‘rov aynan skan qilingan QR ni qaytaradi, boshqa buyurtma yoki xodim 400 oladi. [`tekshiruv`:328](../../../src/http/admin_route_tests/opening_wip.rs#L328) · [`tekshiruv`:340](../../../src/http/admin_route_tests/opening_wip.rs#L340) · [`tekshiruv`:356](../../../src/http/admin_route_tests/opening_wip.rs#L356)

**Given** master GET da opening ni ko‘rdi

**When** lookup POST va queue-action alohida tekshiriladi

**Then** filtrda lookup rad, Start javobi alohida qayd qilinadi

## BR-WIP-004

[BR-WIP-004](../rules/wip.md#br-wip-004) Opening WIP bekor qilish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/core/production_map/tests/opening_wip.rs:829`](../../../src/core/production_map/tests/opening_wip.rs#L829) `opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/opening_wip.rs:868`](../../../src/core/production_map/tests/opening_wip.rs#L868) `opening_wip_delete_rejects_non_admin_and_used_batch` — o‘tdi [E04](../test-runs.md#e04)
- [`test/admin_opening_wip_wizard_test.dart:907`](../../../../accord_mobile_v2/test/admin_opening_wip_wizard_test.dart#L907) `long press cancel keeps WIP and confirm deletes unused WIP` — o‘tdi [V10](../test-runs.md#v10)
- [`src/http/admin_route_tests/opening_wip.rs:6`](../../../src/http/admin_route_tests/opening_wip.rs#L6) `opening_wip_admin_delete_requires_confirmation_and_audits_exactly_once` — tasdiq, takroriy so‘rov va audit chegarasi

**Tayanch natijasi** Birinchi rulon olib tashlanganda kirim Confirmed. Oxirgisi Void bo‘lgach kirim Cancelled. [`tekshiruv`:857](../../../src/core/production_map/tests/opening_wip.rs#L857) · [`tekshiruv`:863](../../../src/core/production_map/tests/opening_wip.rs#L863) · [`tekshiruv`:864](../../../src/core/production_map/tests/opening_wip.rs#L864)

**Given** ishlatilmagan oxirgi opening batch ni ishchi skan qilgan

**When** administrator DELETE ni avval saqlaydi, ishchi eski skan bilan Start yuboradi

**Then** intake bekor, batch void qoladi, shu kirimdan faol sessiya yoki claim yaratilmaydi

## BR-WIP-005

[BR-WIP-005](../rules/wip.md#br-wip-005) WIP ro‘yxati · **VERIFIED** · qisman · rol qisman

- **Tayanch** [`tests/wip_producer_history.rs:116`](../../../tests/wip_producer_history.rs#L116) `memory_producer_history_filters_before_limit_and_pages_to_old_free_output` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/wip_producer_history.rs:122`](../../../tests/wip_producer_history.rs#L122) `postgres_producer_history_filters_before_limit_and_pages_to_old_free_output` — o‘tkazib yuborildi [E05](../test-runs.md#e05)

**Tayanch natijasi** Xotira saqlagichidagi keyingi sahifada eng eski Waiting rulon topiladi, undan keyingi o‘qish bo‘sh. [`tekshiruv`:80](../../../tests/wip_producer_history.rs#L80) · [`tekshiruv`:81](../../../tests/wip_producer_history.rs#L81) · [`tekshiruv`:83](../../../tests/wip_producer_history.rs#L83)

**Given** bir orderda ikkita producer va bitta consumer

**When** own_worker bilan ikkinchi sahifa

**Then** consumer ishlab chiqaruvchi sifatida aralashmaydi

## BR-WIP-006

[BR-WIP-006](../rules/wip.md#br-wip-006) Qatlam qoldig‘ini qaytarish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`tests/layer_remainder_wip.rs:148`](../../../tests/layer_remainder_wip.rs#L148) `remainder_keeps_lamination_open_without_counting_another_printed_roll` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/layer_remainder_wip.rs:320`](../../../tests/layer_remainder_wip.rs#L320) `remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/layer_remainder_http.rs:145`](../../../tests/layer_remainder_http.rs#L145) `offline_raw_reprint_preserves_original_producer_tare_and_dimensions` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/lamination_layer_remainder.rs:56`](../../../tests/lamination_layer_remainder.rs#L56) `exact_balance_identity_retry_and_reusable_wip_and_raw_stock` — ishga tushirilmadi, ignore
- [`src/core/production_map/layer_remainder_tests.rs:174`](../../../src/core/production_map/layer_remainder_tests.rs#L174) `opening_wip_uses_the_existing_wip_kg_field_and_label_switch` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/layer_remainder_tests.rs:101`](../../../src/core/production_map/layer_remainder_tests.rs#L101) `physical_roll_binding_survives_history_and_rejects_a_stale_roll_id` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Bosma tarixida bitta natija. Laminatsiyada qolgan WIP bosqichni ochiq tutadi va Startdan so‘ng InUse bo‘ladi. [`tekshiruv`:154](../../../tests/layer_remainder_wip.rs#L154) · [`tekshiruv`:164](../../../tests/layer_remainder_wip.rs#L164) · [`tekshiruv`:204](../../../tests/layer_remainder_wip.rs#L204)

**Given** bir manba ikki terminalda

**When** har xil kalit bilan qoldiq yoziladi

**Then** birinchi qaytarishdan keyin manba qayta ishlatilmaydi, bitta Waiting qoldiq va manbaga bitta bog‘lanish qoladi
