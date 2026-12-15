# Uskuna va xodim · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-machine) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/machine.md) · [Kirish va SQL](../trace/machine.md) · [Sinovlar](../coverage/machine.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-MACHINE-001

[BR-MACHINE-001](../rules/machine.md#br-machine-001) Uskuna doirasini olish · **VERIFIED** · qisman

- **Tayanch** [`src/http/admin_route_tests/rezka_master.rs:90`](../../../src/http/admin_route_tests/rezka_master.rs#L90) `rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:347`](../../../src/core/production_map/queue_state/tests.rs#L347) `apparatus_search_key_accepts_canonical_id_only` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:326`](../../../src/core/production_map/queue_state/tests.rs#L326) `apparatus_ids_match_requires_canonical_id` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue_state/tests.rs:314`](../../../src/core/production_map/queue_state/tests.rs#L314) `apparatus_storage_key_requires_exact_canonical_id` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/production_map/queue/apparatus_identity.rs:55`](../../../src/core/production_map/queue/apparatus_identity.rs#L55) `queue_identity_does_not_match_titles_or_instance_suffixes` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/queue/apparatus_identity.rs:41`](../../../src/core/production_map/queue/apparatus_identity.rs#L41) `queue_identity_requires_canonical_ids` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/queue/apparatus_identity.rs:81`](../../../src/core/production_map/queue/apparatus_identity.rs#L81) `search_key_is_canonical_id_only` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/queue/apparatus_identity.rs:72`](../../../src/core/production_map/queue/apparatus_identity.rs#L72) `storage_resolution_is_exact_and_fails_closed_for_legacy_keys` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Masterga faqat kesish apparati qaytadi, barcha uskunalar tabini ko‘rsatish o‘chiq. [`tekshiruv`:135](../../../src/http/admin_route_tests/rezka_master.rs#L135) · [`tekshiruv`:164](../../../src/http/admin_route_tests/rezka_master.rs#L164)

**Given** master sahifa ochganidan keyin uskuna inactive bo‘ldi

**When** shu ID bilan queue-action

**Then** 403, sessiya yaratilmaydi

## BR-MACHINE-002

[BR-MACHINE-002](../rules/machine.md#br-machine-002) Kesuvchini biriktirish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/rezka_master.rs:171`](../../../src/http/admin_route_tests/rezka_master.rs#L171) `rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` — o‘tdi [E03](../test-runs.md#e03)
- [`src/http/admin_route_tests/rezka_master.rs:364`](../../../src/http/admin_route_tests/rezka_master.rs#L364) `reassignment_blocks_only_running_work_for_that_worker_on_removed_machines` — o‘tdi [E03](../test-runs.md#e03)
- [`test/rezka_master_role_test.dart:65`](../../../../accord_mobile_v2/test/rezka_master_role_test.dart#L65) `master can move or add cutting apparatus and cannot save none` — o‘tdi [V01](../test-runs.md#v01)
- [`src/core/production_map/service_mutation_guard_tests.rs:60`](../../../src/core/production_map/service_mutation_guard_tests.rs#L60) `broad_mutations_exclude_every_scoped_action` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Kesish tayinlovi yangilanganda Bosma apparati va material guruhlari saqlanadi. Eski tanlovlar ham tekshiriladi. [`tekshiruv`:312](../../../src/http/admin_route_tests/rezka_master.rs#L312) · [`tekshiruv`:325](../../../src/http/admin_route_tests/rezka_master.rs#L325) · [`tekshiruv`:326](../../../src/http/admin_route_tests/rezka_master.rs#L326)

**Given** A dan B ga o‘tkazish va A da Start bir vaqtda

**When** ikkala so‘rov tugaydi

**Then** Bitta service ichida avval Start o‘tsa ochiq ish tufayli blocked_apparatus_ids qaytadi. Transfer avval tugasa olib tashlangan A apparatidagi Start qayta o‘qishdan keyin rad. Mustaqil jarayonlar orasidagi natija UNKNOWN.

## BR-MACHINE-003

[BR-MACHINE-003](../rules/machine.md#br-machine-003) Rezka parametrlarini saqlash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/rezka_master.rs:477`](../../../src/http/admin_route_tests/rezka_master.rs#L477) `rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` — o‘tdi [E03](../test-runs.md#e03)
- [`tests/cancel_start/scanned_wip.rs:96`](../../../tests/cancel_start/scanned_wip.rs#L96) `rezka_settings_changes_allow_both_unused_start_rollbacks` — ishga tushirilmadi, ignore
- [`src/core/production_map/progress_session/rezka_output_kadr_count_tests.rs:59`](../../../src/core/production_map/progress_session/rezka_output_kadr_count_tests.rs#L59) `bobina_sale_applies_only_to_the_final_rezka_occurrence` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/map_edit.rs:23`](../../../src/core/production_map/tests/map_edit.rs#L23) `legacy_map_save_preserves_bobina_sale_setting` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Yorliq nusxasi va bobinani hisobga olish ikkala qiymatda yangilanadi, ish tugagach o‘zgartirish 409 qaytaradi. [`tekshiruv`:548](../../../src/http/admin_route_tests/rezka_master.rs#L548) · [`tekshiruv`:549](../../../src/http/admin_route_tests/rezka_master.rs#L549) · [`tekshiruv`:586](../../../src/http/admin_route_tests/rezka_master.rs#L586)

**Given** ikkala flag null, ikkita master bir xil juftlikni tanladi

**When** ikkinchisi eski previous bilan takrorlaydi

**Then** joriy juftlik istalganiga teng bo‘lsa conflict yo‘q

## BR-MACHINE-004

[BR-MACHINE-004](../rules/machine.md#br-machine-004) Bosma tomonini tanlash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/rezka_master.rs:477`](../../../src/http/admin_route_tests/rezka_master.rs#L477) `rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` — o‘tdi [E03](../test-runs.md#e03)

**Tayanch natijasi** Tomon avval true bo‘ladi. Eski qiymat bilan print_side_changed qaytadi, joriy qiymat bilan false saqlanadi. [`tekshiruv`:602](../../../src/http/admin_route_tests/rezka_master.rs#L602) · [`tekshiruv`:608](../../../src/http/admin_route_tests/rezka_master.rs#L608) · [`tekshiruv`:615](../../../src/http/admin_route_tests/rezka_master.rs#L615)

**Given** calculation_json yo‘q, previous null va joriy null

**When** tomon belgilanadi

**Then** xarita yangilanadi, andoza yaratilmaydi

## BR-MACHINE-005

[BR-MACHINE-005](../rules/machine.md#br-machine-005) Laminatsiya yorliqlarini sozlash · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`tests/lamination_settings.rs:96`](../../../tests/lamination_settings.rs#L96) `only_managers_change_independent_labels_while_reporting_stays_available` — o‘tdi [E05](../test-runs.md#e05)
- [`test/lamination_layer_remainder_api_test.dart:125`](../../../../accord_mobile_v2/test/lamination_layer_remainder_api_test.dart#L125) `two-field protocol support and independent label settings are explicit` — o‘tdi [V03](../test-runs.md#v03)

**Tayanch natijasi** WIP va plyonka qoldig‘i uchun chop belgilari mustaqil o‘zgaradi. [`tekshiruv`:194](../../../tests/lamination_settings.rs#L194) · [`tekshiruv`:195](../../../tests/lamination_settings.rs#L195) · [`tekshiruv`:206](../../../tests/lamination_settings.rs#L206)

**Given** ikkala switch true, ikki xodim turli sahifada

**When** har biri faqat o‘z switch ini false qiladi

**Then** ikkalasi ham false, eski umumiy bayroq false

## BR-MACHINE-006

[BR-MACHINE-006](../rules/machine.md#br-machine-006) Ishchi guruhini tuzish yoki qayta nomlash · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/core/worker_groups/tests.rs:17`](../../../src/core/worker_groups/tests.rs#L17) `worker_group_accepts_custom_codes_schedule_and_rejects_duplicate_workers` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/worker_groups/tests.rs:137`](../../../src/core/worker_groups/tests.rs#L137) `worker_group_can_be_renamed_without_leaving_the_old_group` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/worker_groups/tests.rs:232`](../../../src/core/worker_groups/tests.rs#L232) `concurrent_edits_of_different_groups_preserve_both_changes` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/workers.rs:420`](../../../src/http/admin_route_tests/workers.rs#L420) `admin_worker_groups_save_custom_codes_schedule_and_reject_duplicate_worker` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/workers.rs:632`](../../../src/http/admin_route_tests/workers.rs#L632) `admin_worker_group_can_be_renamed_without_leaving_the_old_group` — o‘tdi [E17](../test-runs.md#e17)

**Tayanch natijasi** Guruh kodi saqlanadi, takroriy xodim DuplicateWorker bilan rad etiladi. [`tekshiruv`:38](../../../src/core/worker_groups/tests.rs#L38) · [`tekshiruv`:56](../../../src/core/worker_groups/tests.rs#L56)

**Given** ikki boshqaruvchi bitta worker ni ikki guruhga yukladi

**When** parallel PUT

**Then** faqat bitta guruhda worker qoladi, oldingi boshqa a’zolar saqlanadi

## BR-MACHINE-007

[BR-MACHINE-007](../rules/machine.md#br-machine-007) Uskuna yaratish, tahrirlash va faoliyatini tugatish · **VERIFIED** · qisman · parallel holat qisman

- [`src/http/admin_route_tests/warehouses_groups.rs:147`](../../../src/http/admin_route_tests/warehouses_groups.rs#L147) `legacy_apparatus_upsert_payload_is_rejected` — o‘tdi [E16](../test-runs.md#e16)
- **Tayanch** [`src/http/admin_route_tests/warehouses_groups.rs:266`](../../../src/http/admin_route_tests/warehouses_groups.rs#L266) `admin_can_create_list_and_rename_canonical_apparatus` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/warehouses_groups.rs:528`](../../../src/http/admin_route_tests/warehouses_groups.rs#L528) `apparatus_queue_reader_can_list_but_cannot_create_apparatus` — o‘tdi [E16](../test-runs.md#e16)
- [`src/http/admin_route_tests/apparatus_aasx.rs:14`](../../../src/http/admin_route_tests/apparatus_aasx.rs#L14) `authenticated_canonical_apparatus_routes_commit_only_through_postgres_service` — DB testi bajarilmadi
- [`test/admin_apparatus_master_data_test_cases_resplit_part_01.dart:198`](../../../../accord_mobile_v2/test/admin_apparatus_master_data_test_cases_resplit_part_01.dart#L198) `custom apparatus keeps its stable id while being renamed` — o‘tdi [V04](../test-runs.md#v04)
- [`test/admin_canonical_apparatus_contract_test.dart:167`](../../../../accord_mobile_v2/test/admin_canonical_apparatus_contract_test.dart#L167) `legacy display-only apparatus cannot synthesize an identity` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Qayta nomlashda apparat ID si saqlanadi, eski yaratish formati 400 oladi. [`tekshiruv`:329](../../../src/http/admin_route_tests/warehouses_groups.rs#L329) · [`tekshiruv`:330](../../../src/http/admin_route_tests/warehouses_groups.rs#L330) · [`tekshiruv`:352](../../../src/http/admin_route_tests/warehouses_groups.rs#L352)

**Given** bir revisiondan rename va retire yuborildi

**When** ikkinchi commit

**Then** stale revision yoki retired bilan rad, avvalgi outbox va head ajralmaydi

## BR-MACHINE-008

[BR-MACHINE-008](../rules/machine.md#br-machine-008) Uskuna AASX faylini olish va almashtirish · **IMPLEMENTED** · qisman · PG bajarilmagan

- [`src/http/admin_route_tests/apparatus_aasx.rs:14`](../../../src/http/admin_route_tests/apparatus_aasx.rs#L14) `authenticated_canonical_apparatus_routes_commit_only_through_postgres_service` — DB testi bajarilmadi

**Given** X ning yaroqli fayli va Y ning amaldagi revisioni

**When** Y ga X paketi yuborildi

**Then** IdentityConflict, head va runtime nusxasi o‘zgarmaydi

## BR-MACHINE-009

[BR-MACHINE-009](../rules/machine.md#br-machine-009) Apparatlar to‘plamini boshqarish · **VERIFIED** · qisman · chegara qisman

- **Tayanch** [`src/http/admin_route_tests/apparatus_collections.rs:4`](../../../src/http/admin_route_tests/apparatus_collections.rs#L4) `admin_creates_and_lists_custom_apparatus_collection_without_mutating_apparatus` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/admin_route_tests/apparatus_collections.rs:78`](../../../src/http/admin_route_tests/apparatus_collections.rs#L78) `collection_update_and_delete_require_current_revision` — o‘tdi [E19](../test-runs.md#e19)
- [`test/admin_apparatus_master_data_test_cases_resplit_part_01.dart:69`](../../../../accord_mobile_v2/test/admin_apparatus_master_data_test_cases_resplit_part_01.dart#L69) `custom apparatus collections CRUD does not mutate canonical apparatus` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Apparatlar to‘plami yaratilgandan keyin apparatlar ro‘yxati avvalgi mazmunida qoladi. [`tekshiruv`:74](../../../src/http/admin_route_tests/apparatus_collections.rs#L74)

**Given** bir xil ID 501 marta

**When** to‘plam saqlanadi

**Then** TooManyApparatus, mavjud to‘plam o‘zgarmaydi

## BR-MACHINE-010

[BR-MACHINE-010](../rules/machine.md#br-machine-010) Ishlab chiqarish joyini apparatga bog‘lash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/factory_locations.rs:6`](../../../src/http/admin_route_tests/factory_locations.rs#L6) `admin_factory_location_flow_keeps_identity_when_apparatus_changes` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/factory_locations_parts/part_02.rs:87`](../../../src/core/factory_locations_parts/part_02.rs#L87) `renaming_apparatus_display_name_does_not_change_placement_id` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/factory_locations_parts/part_02.rs:188`](../../../src/core/factory_locations_parts/part_02.rs#L188) `retired_apparatus_cannot_receive_new_placement` — o‘tdi [E17](../test-runs.md#e17)
- [`test/admin_factory_locations_test.dart:82`](../../../../accord_mobile_v2/test/admin_factory_locations_test.dart#L82) `apparatus replacement preserves state identity and name` — o‘tdi [V06](../test-runs.md#v06)
- [`test/admin_factory_locations_test.dart:121`](../../../../accord_mobile_v2/test/admin_factory_locations_test.dart#L121) `factory state route requires its dedicated capability` — o‘tdi [V06](../test-runs.md#v06)

**Tayanch natijasi** Joyga boshqa apparat ulanganida joyning ID si saqlanadi, unga tegishli apparat ID si yangilanadi. [`tekshiruv`:41](../../../src/http/admin_route_tests/factory_locations.rs#L41) · [`tekshiruv`:43](../../../src/http/admin_route_tests/factory_locations.rs#L43)

**Given** joyda eski apparat, shu apparat keyin retired bo‘ldi

**When** joriy bog‘lanish va yangi replace o‘qiladi

**Then** retired nishonga yangi bog‘lash rad. Oldingi joy ref va avvalgi joylashuv hodisalari qayta o‘qiladi

## BR-MACHINE-011

[BR-MACHINE-011](../rules/machine.md#br-machine-011) Zavod xaritasi obyektini bog‘lash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`test/factory_map_bindings_test.dart:42`](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L42) `attach, unlink, reattach persist and use fresh revisions` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_bindings_test.dart:55`](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L55) `already applied operations are idempotent without a new write` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_bindings_test.dart:63`](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L63) `does not steal a placement changed since the card was opened` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_bindings_test.dart:72`](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L72) `canonical duplicate owner is rejected before PATCH` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_bindings_test.dart:79`](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L79) `retired equipment can be unlinked but not attached` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_bindings_test.dart:87`](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L87) `double tap issues only one mutation and refresh cannot race it` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_bindings_test.dart:126`](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L126) `lost response is reconciled from server without repeating PATCH` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_bindings_test.dart:198`](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L198) `racing placement change is never overwritten by revision retry` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_binding_api_test.dart:61`](../../../../accord_mobile_v2/test/factory_map_binding_api_test.dart#L61) `real API facade sends authenticated revision PATCH with explicit null; reload persists` — o‘tdi [V10](../test-runs.md#v10)

**Tayanch natijasi** Bog‘lash, yechish va qayta bog‘lashda 5, 6 va 7 reviziyalar ketma-ket ishlatiladi. [`tekshiruv`:48](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L48) · [`tekshiruv`:52](../../../../accord_mobile_v2/test/factory_map_bindings_test.dart#L52)

**Given** faol bo‘lmagan canonical apparatda eski placement bor

**When** haqiqiy retired apparatni GET va PATCH null bilan yechish

**Then** V2 null qiymat yuboradi. PATCH statusi va keyingi GET da head revision hamda placementni yozib olish. Retired apparatni yechishga biznes ruxsati UNKNOWN

## BR-MACHINE-012

[BR-MACHINE-012](../rules/machine.md#br-machine-012) Zavod xaritasida rulonni sanash · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`test/factory_map_stock_test.dart:76`](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L76) `counts physical available Rulon descendants, not kg, item name or order` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_stock_test.dart:97`](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L97) `relocation adds, mounting and consumption subtract; return to state restores` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_stock_test.dart:114`](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L114) `inactive states, other asset kinds and cyclic non-Rulon groups are excluded` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_stock_test.dart:148`](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L148) `missing catalog and duplicate physical IDs fail closed instead of inventing a count` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_stock_test.dart:159`](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L159) `paginates past 500 and publishes complete counts; a shared state is not duplicated` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_stock_test.dart:207`](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L207) `events refresh mounted rolls without queue/order data; bursts are coalesced` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_stock_test.dart:237`](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L237) `partial/failed reads and stale timestamps cannot claim an empty or current pile` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_stock_test.dart:265`](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L265) `event during read discards that snapshot and follows up; stop rejects late completion` — o‘tdi [V10](../test-runs.md#v10)

**Tayanch natijasi** Ko‘rsatilgan joy uchun mos ikkita jismoniy rulon ID si sanaladi. [`tekshiruv`:92](../../../../accord_mobile_v2/test/factory_map_stock_test.dart#L92)

**Given** rulon 500 va 501 chegarasida, joriy state huquqi olindi

**When** ikkinchi sahifa oldidan foydalanuvchi o‘zgardi

**Then** eski hisobdan kech kelgan 501-rulon yangi hisobning jismoniy soniga qo‘shilmaydi

## BR-MACHINE-013

[BR-MACHINE-013](../rules/machine.md#br-machine-013) Xaritada apparat tayyorligini ko‘rsatish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`test/factory_map_status_test.dart:39`](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L39) `waiting input is ready even while its producer is not complete` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_status_test.dart:52`](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L52) `available WIP does not override queue or machine restrictions` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_status_test.dart:78`](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L78) `pending resumable work is explicitly requeued` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_status_test.dart:95`](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L95) `active, frozen, closed and inconsistent states cannot claim ready WIP` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_status_test.dart:178`](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L178) `map readiness stays within its stage occurrence and alternatives` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_order_filter_test.dart:13`](../../../../accord_mobile_v2/test/factory_map_order_filter_test.dart#L13) `jarayonda filter only keeps active and paused orders` — o‘tdi [V10](../test-runs.md#v10)
- [`test/factory_map_order_filter_test.dart:24`](../../../../accord_mobile_v2/test/factory_map_order_filter_test.dart#L24) `tugagan filter only keeps completed orders` — o‘tdi [V10](../test-runs.md#v10)

**Tayanch natijasi** Producer hali tugamaganida ham mos waiting yoki opening kirim bilan wipReady ko‘rsatiladi. [`tekshiruv`:40](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L40) · [`tekshiruv`:43](../../../../accord_mobile_v2/test/factory_map_status_test.dart#L43)

**Given** bitta apparat takror, bir xil guruh nomi turli xaritalarda

**When** oldingi xaritaning tayyorlik xabari kech yetib keldi

**Then** kech kelgan xabar boshqa order yoki occurrence uchun wipReady ni true qilmaydi
