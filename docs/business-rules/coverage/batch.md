# Tarozi, kirim va partiya · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-batch) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/batch.md) · [Kirish va SQL](../trace/batch.md) · [Sinovlar](../coverage/batch.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-BATCH-001

[BR-BATCH-001](../rules/batch.md#br-batch-001) GScale material vazifalari va katalogi · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/gscale_route_tests/order_materials.rs:203`](../../../src/http/gscale_route_tests/order_materials.rs#L203) `material_tasks_reads_window_once_with_user_group_scope` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/order_materials.rs:222`](../../../src/http/gscale_route_tests/order_materials.rs#L222) `material_tasks_rejects_other_roles` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/material_receipt.rs:270`](../../../src/http/gscale_route_tests/material_receipt.rs#L270) `material_taminotchi_gscale_items_include_child_groups_from_assigned_parent` — o‘tdi [E06](../test-runs.md#e06)
- [`test/gscale_catalog_test.dart:90`](../../../../accord_mobile_v2/test/gscale_catalog_test.dart#L90) `material taminotchi always uses dimension-aware catalog` — o‘tdi [V04](../test-runs.md#v04)
- [`test/gscale_catalog_test.dart:107`](../../../../accord_mobile_v2/test/gscale_catalog_test.dart#L107) `tayyorlov masteri always uses responsibility-scoped catalog` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Biriktirilgan material assigned bilan qaytadi. Xato so‘rov 400 beradi va manbaga jami bitta murojaat bo‘ladi. [`tekshiruv`:211](../../../src/http/gscale_route_tests/order_materials.rs#L211) · [`tekshiruv`:217](../../../src/http/gscale_route_tests/order_materials.rs#L217) · [`tekshiruv`:218](../../../src/http/gscale_route_tests/order_materials.rs#L218)

**Given** takrorlangan bir ID bilan 51 element bor

**When** vazifa POST

**Then** takrorlar qisqarishidan oldin 400

## BR-BATCH-002

[BR-BATCH-002](../rules/batch.md#br-batch-002) RPS partiya ochish · **VERIFIED** · qisman

- **Tayanch** [`src/http/gscale_route_tests/rps_batch.rs:18`](../../../src/http/gscale_route_tests/rps_batch.rs#L18) `tayyorlov_batch_accepts_other_warehouse_but_rejects_missing_destination` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/rps_batch.rs:669`](../../../src/http/gscale_route_tests/rps_batch.rs#L669) `rps_batch_start_rejects_overwriting_active_cycle` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/rps_batch.rs:1032`](../../../src/http/gscale_route_tests/rps_batch.rs#L1032) `rps_batch_start_requires_positive_material_length` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/rps_batch.rs:1116`](../../../src/http/gscale_route_tests/rps_batch.rs#L1116) `material_taminotchi_rps_batch_start_requires_roll_dimensions` — o‘tdi [E06](../test-runs.md#e06)
- [`src/core/rps_batch/store_tests.rs:72`](../../../src/core/rps_batch/store_tests.rs#L72) `lmdb_batch_store_rejects_batch_code_reuse` — o‘tdi [E06](../test-runs.md#e06)
- [`test/material_receipt_batch_order_test.dart:435`](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart#L435) `HTTP 409 refresh preserves the other-order conflict message` — o‘tdi [V04](../test-runs.md#v04)
- [`tests/rps_batch_codes.rs:111`](../../../tests/rps_batch_codes.rs#L111) `service_generates_batch_code_once_and_preserves_it_through_stop` — o‘tdi [E08](../test-runs.md#e08)

**Tayanch natijasi** Tayyorlov masteriga mavjud Other W omborida kodli partiya ochiladi, Missing W uchun 403 qaytadi. [`tekshiruv`:35](../../../src/http/gscale_route_tests/rps_batch.rs#L35) · [`tekshiruv`:37](../../../src/http/gscale_route_tests/rps_batch.rs#L37) · [`tekshiruv`:39](../../../src/http/gscale_route_tests/rps_batch.rs#L39)

**Given** bir xodim ikki ekranidan start yuborib, birinchi javobni olmadi

**When** keyingi start va GET state

**Then** bir faol kontekst qaytadi, kalitning o‘zi start replay emas

## BR-BATCH-003

[BR-BATCH-003](../rules/batch.md#br-batch-003) Partiya parametrlarini yangilash · **VERIFIED** · qisman

- **Tayanch** [`src/http/gscale_route_tests/rps_batch.rs:156`](../../../src/http/gscale_route_tests/rps_batch.rs#L156) `material_taminotchi_updates_active_batch_context_in_place` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/handlers/material_catalog.rs:221`](../../../src/http/handlers/material_catalog.rs#L221) `batch_recipe_is_retained_and_cannot_follow_another_order_or_material` — o‘tdi [E11](../test-runs.md#e11)
- [`test/material_receipt_batch_order_test.dart:73`](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart#L73) `order picker stays locked until state resolves and while active` — o‘tdi [V04](../test-runs.md#v04)
- [`test/material_receipt_batch_order_test.dart:117`](../../../../accord_mobile_v2/test/material_receipt_batch_order_test.dart#L117) `a result from an already open order sheet is ignored once locked` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Tahrirdan so‘ng material-edit identifikatori o‘zgarmaydi, qayta o‘qilgan versiya 3 va tara 0,78 kg. [`tekshiruv`:275](../../../src/http/gscale_route_tests/rps_batch.rs#L275) · [`tekshiruv`:276](../../../src/http/gscale_route_tests/rps_batch.rs#L276) · [`tekshiruv`:284](../../../src/http/gscale_route_tests/rps_batch.rs#L284)

**Given** ikkala ekran eski bir xil revision bilan omborni yangilaydi

**When** ikkita update

**Then** birinchi revisionni oshiradi, ikkinchisi context conflict

## BR-BATCH-004

[BR-BATCH-004](../rules/batch.md#br-batch-004) Partiyadan drayver orqali chop etish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/gscale_route_tests/rps_batch.rs:288`](../../../src/http/gscale_route_tests/rps_batch.rs#L288) `rps_batch_rejects_stale_print_context_before_any_side_effect` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/rps_batch.rs:476`](../../../src/http/gscale_route_tests/rps_batch.rs#L476) `rps_batch_duplicate_count_records_distinct_products_and_epcs` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/rps_batch.rs:700`](../../../src/http/gscale_route_tests/rps_batch.rs#L700) `rps_batch_print_waits_for_receipt_submit_before_success` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/rps_batch.rs:842`](../../../src/http/gscale_route_tests/rps_batch.rs#L842) `rps_batch_print_failure_is_returned_and_stops_the_batch` — o‘tdi [E06](../test-runs.md#e06)
- [`test/gscale_batch_endpoints_test.dart:53`](../../../../accord_mobile_v2/test/gscale_batch_endpoints_test.dart#L53) `batch changes retain their payloads and print decodes a receipt` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Eskirgan kontekst 409 va batch_context_conflict qaytaradi, sinov drayverida hodisa yo‘q. [`tekshiruv`:348](../../../src/http/gscale_route_tests/rps_batch.rs#L348) · [`tekshiruv`:349](../../../src/http/gscale_route_tests/rps_batch.rs#L349) · [`tekshiruv`:350](../../../src/http/gscale_route_tests/rps_batch.rs#L350)

**Given** uch mahsulot so‘ralgan, ikkinchi EPC drayverda chop etiladi, lekin receipt commitdan oldin xato chiqadi

**When** sinov drayveri va store bilan batch javobi va tarix o‘qiladi

**Then** bitta muvaffaqiyat va fail_batch, ikkita drayver chaqiruvi, ikkinchi EPC uchun submitted stock yo‘q, uchinchi nusxa boshlanmaydi

## BR-BATCH-005

[BR-BATCH-005](../rules/batch.md#br-batch-005) Mijoz printerini tasdiqlash · **VERIFIED** · faqat ijobiy misol · ijobiy

- **Tayanch** [`src/http/gscale_route_tests/rps_batch.rs:574`](../../../src/http/gscale_route_tests/rps_batch.rs#L574) `rps_batch_client_print_prepares_then_confirms_without_driver` — o‘tdi [E06](../test-runs.md#e06)

**Tayanch natijasi** Tayyorlashda drayver hodisasi yo‘q, tasdiqdan keyin printed qaytadi va partiya tarixida EPC ko‘rinadi. [`tekshiruv`:623](../../../src/http/gscale_route_tests/rps_batch.rs#L623) · [`tekshiruv`:649](../../../src/http/gscale_route_tests/rps_batch.rs#L649) · [`tekshiruv`:665](../../../src/http/gscale_route_tests/rps_batch.rs#L665)

**Given** EPC tayyorlandi, boshqa qurilma batchni to‘xtatdi

**When** eski context bilan confirm

**Then** BatchNotActive, tayyor yorliqdan yangi stock yo‘q

## BR-BATCH-006

[BR-BATCH-006](../rules/batch.md#br-batch-006) Partiyani yopish va tarixni ko‘rish · **VERIFIED** · qisman

- **Tayanch** [`src/http/gscale_route_tests/rps_batch.rs:45`](../../../src/http/gscale_route_tests/rps_batch.rs#L45) `rps_batch_start_state_stop_is_persisted_by_rs` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/rps_batch.rs:766`](../../../src/http/gscale_route_tests/rps_batch.rs#L766) `rps_batch_stop_waits_for_in_flight_print_and_then_closes_exact_batch` — o‘tdi [E06](../test-runs.md#e06)
- [`src/core/rps_batch/store_tests.rs:45`](../../../src/core/rps_batch/store_tests.rs#L45) `lmdb_batch_store_completes_and_lists_history` — o‘tdi [E06](../test-runs.md#e06)
- [`test/gscale_material_receipt_print_test_cases_resplit_part_04.dart:335`](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_04.dart#L335) `live monitor does not resurrect stopped RS batch session` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** Stop partiyani nofaol qilib versiyani 2 ga olib chiqadi, yana Stop berilganda versiya 2 bo‘lib qoladi. [`tekshiruv`:117](../../../src/http/gscale_route_tests/rps_batch.rs#L117) · [`tekshiruv`:118](../../../src/http/gscale_route_tests/rps_batch.rs#L118) · [`tekshiruv`:133](../../../src/http/gscale_route_tests/rps_batch.rs#L133)

**Given** batch allaqachon inactive, mos ID lekin eski musbat revision

**When** stop qaytariladi

**Then** inactive holat qaytadi, yana bir tarix yozilmaydi

## BR-BATCH-007

[BR-BATCH-007](../rules/batch.md#br-batch-007) Partiyasiz QR kirimi · **VERIFIED** · qisman

- **Tayanch** [`src/http/gscale_route_tests/material_receipt.rs:55`](../../../src/http/gscale_route_tests/material_receipt.rs#L55) `material_receipt_print_uses_parallel_driver_first_flow` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/material_receipt.rs:101`](../../../src/http/gscale_route_tests/material_receipt.rs#L101) `material_taminotchi_can_print_material_receipt` — o‘tdi [E06](../test-runs.md#e06)
- [`src/http/gscale_route_tests/material_receipt.rs:320`](../../../src/http/gscale_route_tests/material_receipt.rs#L320) `material_taminotchi_direct_receipt_requires_catalog_dimensions` — o‘tdi [E06](../test-runs.md#e06)
- [`crates/mini_rs_gscale_domain/src/service_tests.rs:153`](../../../crates/mini_rs_gscale_domain/src/service_tests.rs#L153) `driver_first_starts_draft_before_slow_driver_finishes_and_submits_after_print_success` — o‘tdi [E25](../test-runs.md#e25)

**Tayanch natijasi** Sinovda 1,72 miqdor qaytadi va hodisalar chop etish, yaratish, topshirish tartibida yoziladi. [`tekshiruv`:89](../../../src/http/gscale_route_tests/material_receipt.rs#L89) · [`tekshiruv`:92](../../../src/http/gscale_route_tests/material_receipt.rs#L92) · [`tekshiruv`:94](../../../src/http/gscale_route_tests/material_receipt.rs#L94)

**Given** drayver muvaffaqiyatli, stock submit keyin xato qiladi

**When** darhol QR o‘qiladi

**Then** chop javobi muvaffaqiyatli bo‘lishi mumkin, lekin submit saqlanmagan EPC uchun submitted receipt va yangi stock yo‘q. Qayta chop tartibi UNKNOWN

## BR-BATCH-008

[BR-BATCH-008](../rules/batch.md#br-batch-008) Avtomatik tarozi chopi · **VERIFIED** · qisman

- **Tayanch** [`test/gscale_material_receipt_print_test_cases_resplit_part_05.dart:102`](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_05.dart#L102) `auto batch print triggers once per stable scale reading` — o‘tdi [V04](../test-runs.md#v04)

**Tayanch natijasi** 2.750 kaliti birinchi chopni ishga tushiradi, oxirgi chop kaliti ham 2.750 bo‘lsa qayta ishga tushirmaydi. [`tekshiruv`:110](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_05.dart#L110) · [`tekshiruv`:111](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_05.dart#L111) · [`tekshiruv`:120](../../../../accord_mobile_v2/test/gscale_material_receipt_print_test_cases_resplit_part_05.dart#L120)

**Given** ikki gross turli, lekin uch kasrli satri bir xil, kalit saqlangan

**When** navbatdagi barqaror o‘lchov

**Then** ikkinchi avtomatik so‘rov yo‘q
