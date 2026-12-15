# Qolip aylanishi · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-qolip) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/qolip.md) · [Kirish va SQL](../trace/qolip.md) · [Sinovlar](../coverage/qolip.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-QOLIP-001

[BR-QOLIP-001](../rules/qolip.md#br-qolip-001) Bosma uchun qolipni tekshirish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/http/admin_route_tests/qolip_checkout.rs:114`](../../../src/http/admin_route_tests/qolip_checkout.rs#L114) `bosma_queue_start_requires_qolip_scan_even_without_product_spec` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/qolip_checkout.rs:185`](../../../src/http/admin_route_tests/qolip_checkout.rs#L185) `pechat_queue_start_requires_matching_qolip_code_scan` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/qolip_checkout.rs:508`](../../../src/http/admin_route_tests/qolip_checkout.rs#L508) `catalog_qolip_starts_without_checkout_and_is_locked_by_active_order` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/qolip_checkout.rs:715`](../../../src/http/admin_route_tests/qolip_checkout.rs#L715) `failed_queue_commit_does_not_checkout_qolip` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/qolip_alternative_sets.rs:4`](../../../src/http/admin_route_tests/qolip_alternative_sets.rs#L4) `qolip_alternative_sets_accept_one_complete_batch_and_reject_mixing` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/service_tests.rs:60`](../../../src/core/qolip/service_tests.rs#L60) `multi_product_requires_a_complete_shared_mold_set` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/service_tests.rs:356`](../../../src/core/qolip/service_tests.rs#L356) `order_start_accepts_existing_checkout_for_same_worker` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:113`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L113) `qolip_scan_uses_canonical_tooling_policy_not_pechat_classification` — o‘tdi [E29](../test-runs.md#e29)

**Tayanch natijasi** Mahsulot spetsifikatsiyasi yo‘qligida ham Bosma Start qolipsiz qolip_scan_required beradi. [`tekshiruv`:181](../../../src/http/admin_route_tests/qolip_checkout.rs#L181)

**Given** skandan keyin boshqa order shu to‘plamni egalladi

**When** birinchi worker Start yuboradi

**Then** qayta tekshiruv rad, boshqa orderning checkouti saqlanadi

## BR-QOLIP-002

[BR-QOLIP-002](../rules/qolip.md#br-qolip-002) Avtomatik qolipni tasdiqlash · **VERIFIED** · qisman

- [`src/http/admin_route_tests/qolip_automatic_start.rs:208`](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L208) `qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/http/admin_route_tests/qolip_automatic_start.rs:271`](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L271) `qolip_automatic_start_ready_read_is_non_mutating_and_start_records_physical_set` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/qolip_automatic_start.rs:492`](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L492) `qolip_automatic_start_rejects_disabled_stale_policy_changed_set_and_mixed_input` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/qolip_automatic_start.rs:594`](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L594) `qolip_automatic_start_multi_product_requires_one_common_complete_set_and_extensions` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/qolip_automatic_start.rs:827`](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L827) `qolip_automatic_start_readiness_remains_independent_from_material_assignment_gate` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/postgres_production_map/qolip/automatic_start_tests.rs:10`](../../../src/db/postgres_production_map/qolip/automatic_start_tests.rs#L10) `automatic_fingerprint_and_common_product_binding_are_rechecked_at_commit` — ishga tushirilmadi, ignore

**Tayanch natijasi** Tayyorlikni o‘qish ishni boshlamaydi. Start bilan fizik to‘plam ID si saqlanadi. [`tekshiruv`:278](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L278) · [`tekshiruv`:282](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L282) · [`tekshiruv`:295](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L295)

**Given** tayyor deb ko‘rsatilgan oynada policy o‘chib yana yoqildi

**When** oldingi fingerprint va revision bilan Start

**Then** revision mos kelmaydi, checkout yozilmaydi

## BR-QOLIP-003

[BR-QOLIP-003](../rules/qolip.md#br-qolip-003) Resume da qolipni qayta olish · **VERIFIED** · qisman · rollar qisman

- [`src/core/production_map/qolip/resume.rs:106`](../../../src/core/production_map/qolip/resume.rs#L106) `unchanged_history_reuses_only_its_own_alternative` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/qolip/resume.rs:119`](../../../src/core/production_map/qolip/resume.rs#L119) `changed_members_metadata_or_set_require_fresh_confirmation` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/core/production_map/tests/qolip_returns.rs:8`](../../../src/core/production_map/tests/qolip_returns.rs#L8) `physical_qolip_return_requires_full_reacquisition_before_resuming` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/qolip_lock_scope.rs:218`](../../../tests/qolip_lock_scope.rs#L218) `postgres_lamination_starts_from_wip_while_print_molds_remain_locked` — ishga tushirilmadi, ignore
- [`tests/qolip_lock_scope.rs:331`](../../../tests/qolip_lock_scope.rs#L331) `postgres_lamination_preserves_historical_set_without_revalidating_the_tooling_catalog` — ishga tushirilmadi, ignore
- [`tests/qolip_lock_scope.rs:450`](../../../tests/qolip_lock_scope.rs#L450) `postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` — ishga tushirilmadi, ignore
- [`src/core/production_map/tests/order_control.rs:1994`](../../../src/core/production_map/tests/order_control.rs#L1994) `fully_frozen_molds_release_on_every_stop_path_and_resume_requires_reacquisition` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Qolip qaytganidan keyin Resume uchun yangi tekshiruv kerak, qayta olishli davomga oddiy Re-pause nuqtasi yozilmaydi. [`tekshiruv`:68](../../../src/core/production_map/tests/qolip_returns.rs#L68) · [`tekshiruv`:141](../../../src/core/production_map/tests/qolip_returns.rs#L141)

**Given** qaytarilgan to‘plamdan bir kodni boshqa ishchi oldi

**When** birinchi ishchi Resume qiladi

**Then** to‘liq egalik tiklanmaydi, qisman qayta olish bo‘lmaydi

## BR-QOLIP-004

[BR-QOLIP-004](../rules/qolip.md#br-qolip-004) Qolipni ishchiga berish · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/qolip_checkout.rs:8`](../../../src/http/admin_route_tests/qolip_checkout.rs#L8) `qolip_checkout_decrements_location_and_rejects_overdraw` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/qolip_checkout.rs:834`](../../../src/http/admin_route_tests/qolip_checkout.rs#L834) `qolip_checkout_uses_authorized_location_snapshot` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/qolip/service_tests.rs:454`](../../../src/core/qolip/service_tests.rs#L454) `checkouts_without_block_are_limited_to_assigned_blocks` — o‘tdi [E11](../test-runs.md#e11)
- [`test/qolip_bulk_issue_flow_test.dart:55`](../../../../accord_mobile_v2/test/qolip_bulk_issue_flow_test.dart#L55) `qolipchi issues multiple selected qolips to one worker` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Katakdagi qoldiqdan ortiq qolip chiqarish insufficient_stock bilan rad etiladi. [`tekshiruv`:110](../../../src/http/admin_route_tests/qolip_checkout.rs#L110)

**Given** V2 da ikki kod tanlangan, ikkinchi joy o‘zgargan

**When** ketma-ket POST

**Then** ikkinchisi rad, birinchi checkout uchun avtomatik rollback tasdiqlanmagan

## BR-QOLIP-005

[BR-QOLIP-005](../rules/qolip.md#br-qolip-005) Qolipni joyga qaytarish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/qolip_return_move.rs:4`](../../../src/http/admin_route_tests/qolip_return_move.rs#L4) `qolip_return_restores_stock_and_move_changes_cell` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_return_move.rs:216`](../../../src/http/admin_route_tests/qolip_return_move.rs#L216) `qolip_return_can_restore_to_selected_cell` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/production_map/tests/qolip_returns.rs:8`](../../../src/core/production_map/tests/qolip_returns.rs#L8) `physical_qolip_return_requires_full_reacquisition_before_resuming` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Qaytarilganda checkout returned, qoldiq 6 ga chiqadi. Ko‘chirishdan so‘ng nishon katak D1 bo‘ladi. [`tekshiruv`:91](../../../src/http/admin_route_tests/qolip_return_move.rs#L91) · [`tekshiruv`:105](../../../src/http/admin_route_tests/qolip_return_move.rs#L105) · [`tekshiruv`:120](../../../src/http/admin_route_tests/qolip_return_move.rs#L120)

**Given** previewdan keyin tegishli bosma ishi qaytarishni to‘sadigan navbat boshiga o‘tdi

**When** avvalgi katakka POST return keladi

**Then** joriy bandlik sababli rad, checkout ochiq qoladi, katak qoldig‘i oshmaydi va fizik biriktirish saqlanadi

## BR-QOLIP-006

[BR-QOLIP-006](../rules/qolip.md#br-qolip-006) Blok va katakni boshqarish · **VERIFIED** · qisman

- [`src/core/qolip/normalize_inline_tests.rs:20`](../../../src/core/qolip/normalize_inline_tests.rs#L20) `normalize_location_requires_numeric_size_and_column_range` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_blocks.rs:7`](../../../src/http/admin_route_tests/qolip_blocks.rs#L7) `qolip_block_rename_preserves_existing_locations` — o‘tdi [E24](../test-runs.md#e24)
- [`src/http/admin_route_tests/qolip_return_move.rs:125`](../../../src/http/admin_route_tests/qolip_return_move.rs#L125) `qolip_move_changes_only_the_location_across_existing_blocks` — o‘tdi [E11](../test-runs.md#e11)
- **Tayanch** [`src/http/admin_route_tests/qolip_return_move.rs:308`](../../../src/http/admin_route_tests/qolip_return_move.rs#L308) `qolip_batch_move_moves_all_selected_locations_to_one_cell_atomically` — o‘tdi [E11](../test-runs.md#e11)

**Tayanch natijasi** Tanlangan ikki manbani ko‘chirgandan keyin nishon katakda ikkita joylashuv yozuvi bor. [`tekshiruv`:410](../../../src/http/admin_route_tests/qolip_return_move.rs#L410)

**Given** ikki koddan bir manba boshqa blokka o‘tdi

**When** eski manzillar bilan batch move

**Then** begona yoki o‘zgargan manba sababli qolgan joy ham o‘zgarmaydi

## BR-QOLIP-007

[BR-QOLIP-007](../rules/qolip.md#br-qolip-007) Katak va qolip QR · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/qolip_cell_qr.rs:8`](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L8) `qolip_cell_qr_print_reuses_same_payload_for_same_cell` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_cell_qr.rs:99`](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L99) `qolip_cell_qr_lookup_forbidden_block_does_not_create_qr_row` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_cell_qr.rs:120`](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L120) `qolip_code_qr_print_scan_and_validate_preserve_slash_code` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_cell_qr.rs:240`](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L240) `qolip_scan_distinguishes_cell_and_qolip_with_location` — o‘tdi [E11](../test-runs.md#e11)
- [`test/qolip_cell_qr_flow_test.dart:133`](../../../../accord_mobile_v2/test/qolip_cell_qr_flow_test.dart#L133) `universal qolip scan resolves both qolip location and cell` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Bir katak ikki marta chop etilganda ikkala nusxada ham dastlabki QR kodi qoladi. [`tekshiruv`:55](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L55) · [`tekshiruv`:58](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L58) · [`tekshiruv`:60](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L60)

**Given** blok nomi o‘zgardi, oldingi QR qolgan

**When** yangi va eski QR skanerlanadi

**Then** joriy doiradan tashqaridagi katak ochilmaydi, ikkala skan ham checkout va stock yaratmaydi. UNKNOWN — eski QR mosligi, ikki javobdagi katak ID si yoki xato kodi qayd etiladi

## BR-QOLIP-008

[BR-QOLIP-008](../rules/qolip.md#br-qolip-008) Mahsulot va qolip katalogi · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/qolip_products_cache.rs:5`](../../../src/http/admin_route_tests/qolip_products_cache.rs#L5) `qolip_catalog_revalidates_data_and_authorization_before_304` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_cell_qr.rs:363`](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L363) `qolip_product_delete_is_blocked_by_open_checkout_and_removes_free_location` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_cell_qr.rs:648`](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L648) `material_order_mold_information_is_read_only` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/service_tests.rs:85`](../../../src/core/qolip/service_tests.rs#L85) `exact_product_lookup_is_independent_of_catalog_pages` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/service_tests.rs:145`](../../../src/core/qolip/service_tests.rs#L145) `batch_product_spec_save_is_atomic` — o‘tdi [E11](../test-runs.md#e11)
- [`test/qolip_warehouse_ownership_test.dart:29`](../../../../accord_mobile_v2/test/qolip_warehouse_ownership_test.dart#L29) `single and batch receipts send and restore persisted warehouse` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** O‘zgarmagan va ruxsatli so‘rov 304, noto‘g‘ri token yoki huquqsiz hisobga 401 yoki 403 beriladi. [`tekshiruv`:56](../../../src/http/admin_route_tests/qolip_products_cache.rs#L56) · [`tekshiruv`:74](../../../src/http/admin_route_tests/qolip_products_cache.rs#L74)

**Given** foydalanuvchi sahifa olganidan keyin ombor ruxsati o‘zgardi

**When** eski cursor bilan yangi qidiruv

**Then** qidiruvga mos bo‘lmagan cursor rad, yangi doira qo‘llanadi

## BR-QOLIP-009

[BR-QOLIP-009](../rules/qolip.md#br-qolip-009) To‘plamni tuzish, nomlash va ulashish · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/qolip_set_names.rs:7`](../../../src/http/admin_route_tests/qolip_set_names.rs#L7) `qolip_set_names_persist_and_enforce_unique_names_and_access` — o‘tdi [E11](../test-runs.md#e11)
- [`src/db/postgres_production_map/qolip/alternative_sets_tests.rs:221`](../../../src/db/postgres_production_map/qolip/alternative_sets_tests.rs#L221) `qolip_alternative_sets_database_rejects_reusing_a_set_across_warehouse_owners` — ishga tushirilmadi, ignore
- [`test/qolip_set_lookup_test.dart:201`](../../../../accord_mobile_v2/test/qolip_set_lookup_test.dart#L201) `ambiguous partial name opens choice cards and attaches only the chosen set` — o‘tdi [V04](../test-runs.md#v04)
- [`test/qolip_set_names_test.dart:124`](../../../../accord_mobile_v2/test/qolip_set_names_test.dart#L124) `invalid and duplicate names keep the dialog open for correction` — o‘tdi [V08](../test-runs.md#v08)
- [`test/qolip_product_molds_api_test.dart:30`](../../../../accord_mobile_v2/test/qolip_product_molds_api_test.dart#L30) `product molds sends the exact code and keeps every returned mold` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** To‘plam nomi saqlanganda a’zolar va fingerprint o‘zgarmaydi. [`tekshiruv`:70](../../../src/http/admin_route_tests/qolip_set_names.rs#L70) · [`tekshiruv`:71](../../../src/http/admin_route_tests/qolip_set_names.rs#L71) · [`tekshiruv`:72](../../../src/http/admin_route_tests/qolip_set_names.rs#L72)

**Given** ikki muharrir bir snapshotdagi turli a’zoni olib tashlaydi

**When** ikkinchi tahrir eski fingerprint bilan

**Then** SetChanged, birinchi tarkib saqlanadi

## BR-QOLIP-010

[BR-QOLIP-010](../rules/qolip.md#br-qolip-010) Qolipni boshqa mahsulotga o‘tkazish · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/qolip_product_transfer.rs:9`](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L9) `qolip_product_transfer_requires_qolipchi_even_for_admin` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_product_transfer.rs:27`](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L27) `qolip_product_transfer_preserves_qr_stock_history_and_is_atomic_in_postgres` — o‘tkazib yuborildi [E11](../test-runs.md#e11)
- [`test/qolip_product_transfer_test.dart:99`](../../../../accord_mobile_v2/test/qolip_product_transfer_test.dart#L99) `qolipchi selects EPCs and moves to another product without changing stock` — o‘tdi [V04](../test-runs.md#v04)
- [`test/qolip_product_transfer_test.dart:401`](../../../../accord_mobile_v2/test/qolip_product_transfer_test.dart#L401) `API sends stable QR identities and rejects an incomplete transfer response` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Mahsulotga o‘tkazishda qolipchi bo‘lmagan sinov rollariga, shu jumladan adminga 403 beriladi. [`tekshiruv`:21](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L21)

**Given** o‘tkazish saqlandi, javob yo‘qoldi

**When** bir xil request_id bilan manba va nishonni almashtirib takror

**Then** conflict, teskari transfer bo‘lmaydi

## BR-QOLIP-011

[BR-QOLIP-011](../rules/qolip.md#br-qolip-011) Qayta ishlashga yuborish va qaytarish · **VERIFIED** · qisman

- **Tayanch** [`src/core/qolip/rework_tests.rs:90`](../../../src/core/qolip/rework_tests.rs#L90) `rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/rework_tests.rs:164`](../../../src/core/qolip/rework_tests.rs#L164) `rework_shared_mold_blocks_both_products_despite_an_intact_alternate_set` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/rework_tests.rs:232`](../../../src/core/qolip/rework_tests.rs#L232) `rework_preserves_home_stock_and_legacy_identity_without_phantom_return_copies` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/rework_tests.rs:303`](../../../src/core/qolip/rework_tests.rs#L303) `rework_batch_validation_is_atomic_and_retries_recheck_warehouse_scope` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/rework_tests.rs:330`](../../../src/core/qolip/rework_tests.rs#L330) `rework_concurrent_send_only_opens_one_visit` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_reworks.rs:50`](../../../src/http/admin_route_tests/qolip_reworks.rs#L50) `qolip_rework_blocks_requirements_for_every_order_until_all_codes_return` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Qisman qaytarilgan Q-A da hisob noldan boshlanadi, Q-B hali hisoblanmaydi, eski urinish bilan sikl ko‘paymaydi. [`tekshiruv`:124](../../../src/core/qolip/rework_tests.rs#L124) · [`tekshiruv`:126](../../../src/core/qolip/rework_tests.rs#L126) · [`tekshiruv`:147](../../../src/core/qolip/rework_tests.rs#L147)

**Given** ikkala mahsulotga Q1, faqat ikkinchisiga Q2 kerak. Q1 va Q2 reworkda, muqobil to‘plam yo‘q

**When** Q1 qaytariladi, bir xil sharoitdagi mustaqil nusxalarda ikkala Start tekshiriladi

**Then** birinchi mahsulotda rework to‘sig‘i ketadi, ikkinchisida Q2 to‘sig‘i qoladi. Q1 qaytishi Q2 tashrifini yopmaydi

## BR-QOLIP-012

[BR-QOLIP-012](../rules/qolip.md#br-qolip-012) Qolip paddoni va arxiv · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/qolip_paddon_access.rs:29`](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) `qolip_paddon_and_archive_routes_deny_unrelated_roles` — o‘tdi [E11](../test-runs.md#e11)
- [`src/db/postgres_qolip/paddons/tests.rs:135`](../../../src/db/postgres_qolip/paddons/tests.rs#L135) `postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` — ishga tushirilmadi, ignore
- [`src/db/postgres_qolip/paddons/tests.rs:305`](../../../src/db/postgres_qolip/paddons/tests.rs#L305) `postgres_standalone_archive_is_atomic_and_reversible` — ishga tushirilmadi, ignore
- [`src/db/postgres_qolip/paddons/tests.rs:386`](../../../src/db/postgres_qolip/paddons/tests.rs#L386) `postgres_concurrent_paddon_membership_and_idempotent_creation` — ishga tushirilmadi, ignore
- [`src/db/postgres_qolip/paddons/tests.rs:455`](../../../src/db/postgres_qolip/paddons/tests.rs#L455) `postgres_delete_only_empty_paddons_and_preserve_history` — ishga tushirilmadi, ignore
- [`test/qolip_storage_test.dart:548`](../../../../accord_mobile_v2/test/qolip_storage_test.dart#L548) `archived locked pallet restores without unlocking or editing` — o‘tdi [V04](../test-runs.md#v04)
- [`test/qolip_storage_test.dart:597`](../../../../accord_mobile_v2/test/qolip_storage_test.dart#L597) `old pallet archive visit cannot restore a newer visit` — o‘tdi [V04](../test-runs.md#v04)
- [`test/qolip_paddon_print_api_test.dart:194`](../../../../accord_mobile_v2/test/qolip_paddon_print_api_test.dart#L194) `printing uses scoped mold pallet endpoint without lifecycle writes` — o‘tdi [V04](../test-runs.md#v04)
- [`src/core/qolip/paddons.rs:258`](../../../src/core/qolip/paddons.rs#L258) `archive_restore_requires_visit_identity` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/paddons.rs:251`](../../../src/core/qolip/paddons.rs#L251) `canonicalizes_physical_selection` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/paddons.rs:269`](../../../src/core/qolip/paddons.rs#L269) `delete_requires_a_current_revision` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/paddons.rs:245`](../../../src/core/qolip/paddons.rs#L245) `refuses_stale_unversioned_actions` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/paddons.rs:264`](../../../src/core/qolip/paddons.rs#L264) `unknown_actions_and_empty_selection_fail` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/paddons.rs:276`](../../../src/core/qolip/paddons.rs#L276) `validates_archive_calendar_dates_and_order` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_paddon_access.rs:48`](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L48) `qolip_paddon_and_archive_routes_reject_wrong_methods_and_malformed_json` — o‘tdi [E11](../test-runs.md#e11)
- [`src/http/admin_route_tests/qolip_paddon_access.rs:16`](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L16) `qolip_paddon_and_archive_routes_require_authentication` — o‘tdi [E11](../test-runs.md#e11)

**Tayanch natijasi** Begona rollar tanlangan paddon va arxiv URL larida 403 oladi. [`tekshiruv`:37](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L37) · [`tekshiruv`:42](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L42)

**Given** muhrlangan to‘plam arxivga olinib, foydalanuvchi ombori o‘zgardi

**When** avval saqlangan action kaliti bilan retry

**Then** endi ombor doirasidan tashqaridagi actorga avvalgi javob qaytarilmaydi, to‘plam arxivda qoladi va yangi tashrif ochilmaydi

## BR-QOLIP-013

[BR-QOLIP-013](../rules/qolip.md#br-qolip-013) Qolipga tegishli ma’lumot va fayl · **IMPLEMENTED** · qisman

- [`tests/qolip_catalog.rs:333`](../../../tests/qolip_catalog.rs#L333) `qolip_catalog_postgres_pages_match_visible_inventory_and_details_are_unbounded` — ishga tushirilmadi, ignore
- [`test/qolip_product_information_test.dart:79`](../../../../accord_mobile_v2/test/qolip_product_information_test.dart#L79) `qolipchi attaches a file to an unavailable product and reopens it` — o‘tdi [V08](../test-runs.md#v08)
- [`test/qolip_storage_test.dart:106`](../../../../accord_mobile_v2/test/qolip_storage_test.dart#L106) `a locked paddon can save and reopen its own information` — o‘tdi [V04](../test-runs.md#v04)

**Given** bitta revisionda faylni ikki xodim tahrirlayapti

**When** birinchisi almashtiradi, ikkinchisi olib tashlaydi

**Then** eski tahrir conflict, yangi fayl saqlanadi

## BR-QOLIP-014

[BR-QOLIP-014](../rules/qolip.md#br-qolip-014) Qolip metrajini yuritish · **VERIFIED** · qisman

- [`src/core/qolip/rework_tests.rs:90`](../../../src/core/qolip/rework_tests.rs#L90) `rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` — o‘tdi [E11](../test-runs.md#e11)
- [`src/db/postgres_qolip/reworks_tests.rs:124`](../../../src/db/postgres_qolip/reworks_tests.rs#L124) `postgres_rework_full_migrations_runtime_role_lifecycle_and_identity_guards` — ishga tushirilmadi, ignore
- [`test/qolip_qr_mileage_test.dart:177`](../../../../accord_mobile_v2/test/qolip_qr_mileage_test.dart#L177) `untracked molds do not display a misleading zero distance` — o‘tdi [V04](../test-runs.md#v04)
- [`test/qolip_qr_mileage_test.dart:228`](../../../../accord_mobile_v2/test/qolip_qr_mileage_test.dart#L228) `a mileage failure preserves QR and copy without inventing zero` — o‘tdi [V04](../test-runs.md#v04)
- [`src/core/qolip/mileage.rs:173`](../../../src/core/qolip/mileage.rs#L173) `first_return_activates_and_retry_does_not_reset` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/qolip/mileage.rs:235`](../../../src/core/qolip/mileage.rs#L235) `pre_tracking_output_never_backfills_on_correction` — o‘tdi [E11](../test-runs.md#e11)
- **Tayanch** [`src/core/qolip/mileage.rs:193`](../../../src/core/qolip/mileage.rs#L193) `each_mold_gets_full_meter_and_only_returned_mold_resets` — o‘tdi [E11](../test-runs.md#e11)

**Tayanch natijasi** To‘plamdagi ikki qolipga ham to‘liq metraj tushadi, qaytarilgan qolipning joriy hisobi nolga o‘tadi. [`tekshiruv`:206](../../../src/core/qolip/mileage.rs#L206) · [`tekshiruv`:210](../../../src/core/qolip/mileage.rs#L210) · [`tekshiruv`:252](../../../src/core/qolip/mileage.rs#L252)

**Given** eski batchdan so‘ng qolip reworkdan qaytgan

**When** eski batch metri qayta tuzatiladi

**Then** faqat avvalgi cycle_id o‘zgaradi
