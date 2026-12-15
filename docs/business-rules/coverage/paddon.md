# Paddon va ombor chegarasi · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-paddon) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/paddon.md) · [Kirish va SQL](../trace/paddon.md) · [Sinovlar](../coverage/paddon.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-PADDON-001

[BR-PADDON-001](../rules/paddon.md#br-paddon-001) Ishlab chiqarish paddoni va ko‘rinish · **VERIFIED** · qisman

- [`src/http/admin_route_tests/active_paddon.rs:7`](../../../src/http/admin_route_tests/active_paddon.rs#L7) `paddon_delete_requires_write_access_and_valid_input` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/http/admin_route_tests/paddon_visibility.rs:7`](../../../src/http/admin_route_tests/paddon_visibility.rs#L7) `paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` — o‘tdi [E04](../test-runs.md#e04)
- [`test/paddon_apparatus_scope_test.dart:272`](../../../../accord_mobile_v2/test/paddon_apparatus_scope_test.dart#L272) `scoped route lists and creates only its apparatus paddons` — o‘tdi [V02](../test-runs.md#v02)
- [`test/aparatchi_paddons_test.dart:769`](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart#L769) `paddon with $count rolls remains when server rejects history` — o‘tdi [V03](../test-runs.md#v03)

**Tayanch natijasi** Boshlang‘ich ko‘rinish egaga cheklangan, begona ishchiga tanlangan kod 404 beradi. [`tekshiruv`:32](../../../src/http/admin_route_tests/paddon_visibility.rs#L32) · [`tekshiruv`:71](../../../src/http/admin_route_tests/paddon_visibility.rs#L71) · [`tekshiruv`:108](../../../src/http/admin_route_tests/paddon_visibility.rs#L108)

**Given** bo‘sh paddon ustida parallel delete va birinchi qo‘shish

**When** ikkalasi yakunlanadi

**Then** qulf bo‘yicha yoki delete rad, yoki qo‘shishda paddon topilmaydi

## BR-PADDON-002

[BR-PADDON-002](../rules/paddon.md#br-paddon-002) Paddon boshqaruv sozlamasi · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`src/http/admin_route_tests/paddon_management.rs:6`](../../../src/http/admin_route_tests/paddon_management.rs#L6) `paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/paddon_visibility.rs:7`](../../../src/http/admin_route_tests/paddon_visibility.rs#L7) `paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/tests/paddon_visibility.rs:5`](../../../src/db/tests/paddon_visibility.rs#L5) `postgres_paddon_visibility_filters_before_limit_and_persists_independent_settings` — DB testi bajarilmadi
- [`test/paddon_transfer_test.dart:315`](../../../../accord_mobile_v2/test/paddon_transfer_test.dart#L315) `visible other-worker destination still requires free movement` — o‘tdi [V09](../test-runs.md#v09)

**Tayanch natijasi** Erkin ko‘chirish avval o‘chiq. Ishchi va mijoz o‘zgartira olmaydi, sozlamani yana o‘chirish mumkin. [`tekshiruv`:29](../../../src/http/admin_route_tests/paddon_management.rs#L29) · [`tekshiruv`:48](../../../src/http/admin_route_tests/paddon_management.rs#L48) · [`tekshiruv`:120](../../../src/http/admin_route_tests/paddon_management.rs#L120)

**Given** Rezka masterga RezkaMasterAccess berilgan

**When** faqat worker_visibility_enabled o‘zgartiriladi

**Then** rol tekshiruvi o‘tadi, free_movement_enabled saqlanadi

## BR-PADDON-003

[BR-PADDON-003](../rules/paddon.md#br-paddon-003) Faol paddonni tanlash va natijaga qo‘llash · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/active_paddon.rs:43`](../../../src/http/admin_route_tests/active_paddon.rs#L43) `active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/active_paddon_snapshot_cache.rs:257`](../../../tests/active_paddon_snapshot_cache.rs#L257) `selection_set_change_repeat_clear_leave_shared_snapshot_untouched` — o‘tdi [E08](../test-runs.md#e08)
- [`tests/active_paddon_snapshot_cache.rs:314`](../../../tests/active_paddon_snapshot_cache.rs#L314) `selection_is_scoped_by_actor_role_reference_and_apparatus` — o‘tdi [E08](../test-runs.md#e08)
- [`src/db/postgres_production_map/paddon/active.rs:114`](../../../src/db/postgres_production_map/paddon/active.rs#L114) `active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` — DB testi bajarilmadi
- [`test/active_rezka_paddon_test.dart:227`](../../../../accord_mobile_v2/test/active_rezka_paddon_test.dart#L227) `late old-apparatus response cannot replace current selection` — o‘tdi [V02](../test-runs.md#v02)
- [`src/http/admin_route_tests/active_paddon.rs:142`](../../../src/http/admin_route_tests/active_paddon.rs#L142) `active_paddon_rejects_non_cut_apparatus_even_for_admin` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/active_paddon.rs:158`](../../../src/http/admin_route_tests/active_paddon.rs#L158) `worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:87`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L87) `legacy_output_paddon_is_validated_but_not_used_as_selection` — o‘tdi [E29](../test-runs.md#e29)

**Tayanch natijasi** Faol kod bir foydalanuvchining sessiyalarida bir xil. Rad etilgan tanlov avvalgi kodni o‘zgartirmaydi. [`tekshiruv`:98](../../../src/http/admin_route_tests/active_paddon.rs#L98) · [`tekshiruv`:119](../../../src/http/admin_route_tests/active_paddon.rs#L119)

**Given** operator tanlovni o‘zgartirish bilan bir vaqtda natija beradi

**When** output transactioni va PUT poygasi

**Then** bitta batch uchun ko‘pi bilan bitta faol membership qoladi

## BR-PADDON-004

[BR-PADDON-004](../rules/paddon.md#br-paddon-004) WIP qo‘shish va yechish · **VERIFIED** · qisman

- [`src/core/production_map/paddon/service.rs:346`](../../../src/core/production_map/paddon/service.rs#L346) `batch_ids_trim_and_deduplicate` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/service.rs:360`](../../../src/core/production_map/paddon/service.rs#L360) `batch_ids_reject_empty_and_oversized_inputs` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/tests/paddon_movement.rs:5`](../../../src/db/tests/paddon_movement.rs#L5) `paddon_free_movement_is_atomic_audited_and_preserves_receipts` — DB testi bajarilmadi
- [`test/aparatchi_paddon_qr_addition_test.dart:132`](../../../../accord_mobile_v2/test/aparatchi_paddon_qr_addition_test.dart#L132) `inline scanner stages unique rolls and confirms one bulk request` — o‘tdi [V03](../test-runs.md#v03)
- **Tayanch** [`test/aparatchi_paddons_test.dart:1494`](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart#L1494) `manually adds a Peremotka WIP to an empty paddon` — o‘tdi [V03](../test-runs.md#v03)

**Tayanch natijasi** V2 bo‘sh paddonga Peremotka rulonini qo‘shganda tanlangan kod va progress_batch_ids ni yuboradi. [`tekshiruv`:1526](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart#L1526) · [`tekshiruv`:1547](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart#L1547)

**Given** 500 noyob va 1 takroriy ID, oxirgisi poyga vaqtida qabul qilindi

**When** bitta add-batch

**Then** noyob son 500, qabul qilingan a’zo sababli yozuvlar bekor bo‘ladi

## BR-PADDON-005

[BR-PADDON-005](../rules/paddon.md#br-paddon-005) Paddonlar o‘rtasida ko‘chirish · **IMPLEMENTED** · qisman

- [`src/db/tests/paddon_transfer.rs:19`](../../../src/db/tests/paddon_transfer.rs#L19) `paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` — DB testi bajarilmadi
- [`src/db/tests/paddon_cross_apparatus.rs:302`](../../../src/db/tests/paddon_cross_apparatus.rs#L302) `paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` — DB testi bajarilmadi
- [`src/http/admin_route_tests/paddon_cross_apparatus.rs:57`](../../../src/http/admin_route_tests/paddon_cross_apparatus.rs#L57) `paddon_cross_apparatus_http_uses_current_server_scope_and_refreshes_mutation_candidates` — DB testi bajarilmadi
- [`test/paddon_transfer_test.dart:275`](../../../../accord_mobile_v2/test/paddon_transfer_test.dart#L275) `a pallet locked after selection is rejected and both sides are reloaded` — o‘tdi [V09](../test-runs.md#v09)
- [`test/paddon_transfer_test.dart:351`](../../../../accord_mobile_v2/test/paddon_transfer_test.dart#L351) `a lost response reloads committed membership without replaying the transfer` — o‘tdi [V09](../test-runs.md#v09)

**Given** manba va nishon ruxsatda, uchinchi apparatdan kelgan rulon ruxsatdan chiqdi

**When** aralash transfer

**Then** butun tanlov rad, qolgan rulonlar manbada

## BR-PADDON-006

[BR-PADDON-006](../rules/paddon.md#br-paddon-006) Paddon QR chop etish va muhrlash · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/paddon_qr_print.rs:154`](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) `paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/paddon_qr_print.rs:221`](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221) `paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/paddon_qr_print.rs:308`](../../../src/http/admin_route_tests/paddon_qr_print.rs#L308) `paddon_qr_first_print_only_offers_closing_to_an_authorized_cut_worker` — o‘tdi [E04](../test-runs.md#e04)
- [`test/paddon_print_workflow_test.dart:241`](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L241) `a concurrent print confirmation does not repeat the prompt` — o‘tdi [V09](../test-runs.md#v09)
- [`test/paddon_print_workflow_test.dart:268`](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L268) `printer failure does not seal, clear selection or offer another paddon` — o‘tdi [V09](../test-runs.md#v09)
- [`src/http/admin_route_tests/paddon_qr_print.rs:259`](../../../src/http/admin_route_tests/paddon_qr_print.rs#L259) `paddon_qr_print_requires_a_valid_existing_code_and_preserves_mutation_permissions` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Qayta chopda QR kodi saqlanadi, yorliq turi paddon_code va can_close_after_print false. [`tekshiruv`:191](../../../src/http/admin_route_tests/paddon_qr_print.rs#L191) · [`tekshiruv`:193](../../../src/http/admin_route_tests/paddon_qr_print.rs#L193) · [`tekshiruv`:198](../../../src/http/admin_route_tests/paddon_qr_print.rs#L198)

**Given** QueueManage, tegishli Cut va ko‘rinadigan muhrsiz paddon, chop kvitansiyasi yo‘q

**When** V2 da drayver xatosi qaytariladi, so‘ng sinov routeriga shu kodli alohida confirm beriladi

**Then** V2 avtomatik confirm yubormaydi. Alohida so‘rovda kvitansiya sharti yo‘q, locked_by va locked_at yoziladi, shu kod faol tanlovlardan ketadi

## BR-PADDON-007

[BR-PADDON-007](../rules/paddon.md#br-paddon-007) Muhrdan so‘ng navbatdagi paddon · **IMPLEMENTED** · qisman · rol almashuvi yo‘q

- [`src/db/tests/paddon_print_lock.rs:14`](../../../src/db/tests/paddon_print_lock.rs#L14) `printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` — DB testi bajarilmadi
- [`test/paddon_print_workflow_test.dart:175`](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L175) `Yes seals the old paddon and selects one new paddon; reprint has no prompt` — o‘tdi [V09](../test-runs.md#v09)
- [`test/paddon_print_workflow_test.dart:197`](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L197) `No keeps the old paddon sealed and leaves no active selection` — o‘tdi [V09](../test-runs.md#v09)

**Given** ikki ruxsatli operator bir muhrdan davomchi so‘raydi

**When** har ikkisi tasdiqlaydi

**Then** actor_ref kalitning qismi, xodimlararo bitta ID talabi tasdiqlanmagan

## BR-PADDON-008

[BR-PADDON-008](../rules/paddon.md#br-paddon-008) Paddon muhrini ochish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/production_map/tests/brigader.rs:56`](../../../src/core/production_map/tests/brigader.rs#L56) `brigader_can_unlock_another_workers_paddon_without_free_movement` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/paddon_unlock.rs:7`](../../../src/http/admin_route_tests/paddon_unlock.rs#L7) `paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/tests/paddon_unlock.rs:5`](../../../src/db/tests/paddon_unlock.rs#L5) `paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` — DB testi bajarilmadi
- [`test/paddon_unlock_test.dart:161`](../../../../accord_mobile_v2/test/paddon_unlock_test.dart#L161) `a revoked permission keeps the lock and refreshes the disabled action` — o‘tdi [V02](../test-runs.md#v02)
- [`test/paddon_unlock_test.dart:198`](../../../../accord_mobile_v2/test/paddon_unlock_test.dart#L198) `missing unlock permission fails closed` — o‘tdi [V02](../test-runs.md#v02)

**Tayanch natijasi** Brigader boshqa ishchi muhrini ochgach locked_at bo‘shaydi, dastlabki yaratuvchi ref saqlanadi. [`tekshiruv`:92](../../../src/core/production_map/tests/brigader.rs#L92) · [`tekshiruv`:93](../../../src/core/production_map/tests/brigader.rs#L93)

**Given** erkin rejim o‘chiq, receipt yo‘q, boshqa rol qulflagan ID bilan actor ref aynan teng

**When** aparatchi uchun paddon_unlock_actor_allowed chaqiriladi, so‘ng faqat ref almashtiriladi

**Then** teng ref bilan true, boshqa ref bilan false. Predikat qulflagan rolni tekshirmaydi, ikki rolda haqiqiy ref takrorlanishi UNKNOWN

## BR-PADDON-009

[BR-PADDON-009](../rules/paddon.md#br-paddon-009) Paddon vaznini hisoblash · **VERIFIED** · qisman

- **Tayanch** [`src/core/production_map/paddon/weights.rs:157`](../../../src/core/production_map/paddon/weights.rs#L157) `missing_gross_or_core_is_unknown_independently` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:167`](../../../src/core/production_map/paddon/weights.rs#L167) `sold_bobina_counts_in_net_even_when_its_weight_is_unknown` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:180`](../../../src/core/production_map/paddon/weights.rs#L180) `empty_is_zero_and_duplicate_members_are_counted_once` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:189`](../../../src/core/production_map/paddon/weights.rs#L189) `partial_pallet_does_not_report_a_partial_sum_as_total` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:286`](../../../src/core/production_map/paddon/weights.rs#L286) `overflowing_sums_are_unknown` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/tests/paddon_weights.rs:6`](../../../src/db/tests/paddon_weights.rs#L6) `postgres_paddon_product_totals_membership_corrections_and_frozen_receipts` — DB testi bajarilmadi
- [`test/paddon_weight_totals_test.dart:92`](../../../../accord_mobile_v2/test/paddon_weight_totals_test.dart#L92) `unknown differs from zero` — o‘tdi [V02](../test-runs.md#v02)
- [`src/core/production_map/paddon/weights.rs:223`](../../../src/core/production_map/paddon/weights.rs#L223) `audit_compares_stored_precision_and_only_kg` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Bobina yetishmasa brutto saqlanishi mumkin, ikkala o‘lchov yo‘qligida ikkala natija ham noma’lum. [`tekshiruv`:160](../../../src/core/production_map/paddon/weights.rs#L160) · [`tekshiruv`:163](../../../src/core/production_map/paddon/weights.rs#L163)

**Given** paddonda takror batch va alohida tuzatib olib tashlangan gross bor

**When** umumiy preview va mahsulot kesimi solishtiriladi

**Then** takror bir marta, yaroqsiz gross umumiy qiymatni noma’lum qiladi

## BR-PADDON-010

[BR-PADDON-010](../rules/paddon.md#br-paddon-010) Paddonni omborga qabul qilish · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/werka_paddon_receipt.rs:8`](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) `werka_paddon_receipt_requires_auth_and_exact_role` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/werka_paddon_receipt.rs:33`](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L33) `werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/tests/paddon_receipt.rs:7`](../../../src/db/tests/paddon_receipt.rs#L7) `postgres_werka_paddon_receipt_atomic_retry_and_locks` — DB testi bajarilmadi
- [`src/db/tests/paddon_cross_apparatus.rs:184`](../../../src/db/tests/paddon_cross_apparatus.rs#L184) `paddon_cross_apparatus_receipt_preserves_each_rolls_producer_and_stock_identity` — DB testi bajarilmadi
- [`test/werka_paddon_receive_test.dart:379`](../../../../accord_mobile_v2/test/werka_paddon_receive_test.dart#L379) `preview shows all rolls; confirm receives whole pallet once` — o‘tdi [V03](../test-runs.md#v03)
- [`test/werka_paddon_receive_test.dart:445`](../../../../accord_mobile_v2/test/werka_paddon_receive_test.dart#L445) `uncertain write forces reload and does not repeat receipt` — o‘tdi [V03](../test-runs.md#v03)

**Tayanch natijasi** Aynan werka vakolati yo‘q so‘rovga 401 yoki 403 qaytadi. Qabul tranzaksiyasi ushbu testning doirasiga kirmaydi. [`tekshiruv`:20](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L20)

**Given** bir xil a’zolar, o‘sha ombor, birinchi javob yo‘qoldi va nomlar o‘zgardi

**When** token eski, ID tartibi teskari holda replay

**Then** mavjud receipt, qo‘shimcha stock yo‘q

## BR-PADDON-011

[BR-PADDON-011](../rules/paddon.md#br-paddon-011) Bitta tayyor WIPni qabul qilish · **CONFLICT** · qisman · muqobil yo‘l qisman

- [`tests/warehouse_qr.rs:164`](../../../tests/warehouse_qr.rs#L164) `warehouse_wip_snapshot_rejects_every_nonreceivable_state` — o‘tdi [E09](../test-runs.md#e09)
- [`tests/warehouse_qr.rs:204`](../../../tests/warehouse_qr.rs#L204) `warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded` — o‘tdi [E09](../test-runs.md#e09)
- [`tests/warehouse_qr.rs:313`](../../../tests/warehouse_qr.rs#L313) `warehouse_wip_rejects_duplicate_qr_and_postscan_corrections` — o‘tdi [E09](../test-runs.md#e09)
- [`tests/warehouse_qr.rs:357`](../../../tests/warehouse_qr.rs#L357) `warehouse_wip_independent_services_recover_one_persisted_receipt` — o‘tdi [E09](../test-runs.md#e09)
- [`src/http/admin_route_tests/queue_progress/laminatsiya.rs:672`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L672) `finished_goods_stays_free_wip_until_assigned_warehouse_accepts` — o‘tdi [E04](../test-runs.md#e04)
- [`test/werka_paddon_api_test.dart:141`](../../../../accord_mobile_v2/test/werka_paddon_api_test.dart#L141) `single WIP stale token returns conflict without automatic POST retry` — o‘tdi [V03](../test-runs.md#v03)

**Given** bir xil final Waiting rulon allaqachon paddonda

**When** ikki alohida nusxada ikkala POST chaqiriladi

**Then** universal yo‘l paketga a’zolik sababli rad, yangi receipt yo‘q. Eski admin yo‘lida ayni filtr ko‘rinmadi. UNKNOWN — ichki cheklov qabulni to‘sadimi. Receipt, stock va membership ID lari ikkala nusxada qayd etiladi

## BR-PADDON-012

[BR-PADDON-012](../rules/paddon.md#br-paddon-012) Xomashyo paddoni kirimi · **IMPLEMENTED** · qisman

- [`tests/raw_material_paddons.rs:52`](../../../tests/raw_material_paddons.rs#L52) `both_roles_receive_only_their_paddons_and_read_live_stock` — ishga tushirilmadi, ignore

**Given** bir omborda ta’minotchi va master bir xil request_id ishlatdi

**When** ikkisi bir xil tarkib yuboradi

**Then** rol va ref ajratiladi, biri boshqasining javobini olmaydi

## BR-PADDON-013

[BR-PADDON-013](../rules/paddon.md#br-paddon-013) Rulonlarni xomashyo paddoniga biriktirish · **IMPLEMENTED** · qisman · parallel holat yo‘q

- [`tests/raw_material_paddons.rs:52`](../../../tests/raw_material_paddons.rs#L52) `both_roles_receive_only_their_paddons_and_read_live_stock` — ishga tushirilmadi, ignore

**Given** bitta tayyor QR ikki turli kirish yo‘lida tanlangan

**When** jurnal va inventory attach bir vaqtda

**Then** bitta faol paddon a’zoligi va bitta packed holat, ikkinchi yo‘l ayni rulonni boshqa paddonga qo‘sha olmaydi, ikki transfer yaratilmaydi

## BR-PADDON-014

[BR-PADDON-014](../rules/paddon.md#br-paddon-014) Paddondan to‘liq va qisman chiqim · **IMPLEMENTED** · qisman

- [`tests/raw_material_paddons.rs:52`](../../../tests/raw_material_paddons.rs#L52) `both_roles_receive_only_their_paddons_and_read_live_stock` — ishga tushirilmadi, ignore

**Given** bitta ochiq birlik ikki qurilmada ko‘ringan

**When** birinchisi qisman yechadi, ikkinchisi eski kutilgan kg bilan yuboradi

**Then** conflict, yangi qoldiq buzilmaydi

## BR-PADDON-015

[BR-PADDON-015](../rules/paddon.md#br-paddon-015) Paddon chiqimi yorlig‘ini belgilash · **IMPLEMENTED** · qisman · parallel holat qisman

- [`tests/raw_material_paddons.rs:52`](../../../tests/raw_material_paddons.rs#L52) `both_roles_receive_only_their_paddons_and_read_live_stock` — ishga tushirilmadi, ignore

**Given** bosma natijasi ma’lum emas va ikki qurilma bir xil previous_attempt ko‘rgan

**When** ikki yangi start turli attempt bilan bir vaqtda keladi

**Then** faqat bitta yangi joriy attempt, eski previous_attempt bilan ikkinchisi rad. G‘olibni tasdiqlash printed ni o‘zgartiradi, issue va stock soni o‘zgarmaydi
