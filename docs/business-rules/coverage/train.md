# O‘quv buyurtmalari · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-train) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/train.md) · [Kirish va SQL](../trace/train.md) · [Sinovlar](../coverage/train.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-TRAIN-001

[BR-TRAIN-001](../rules/train.md#br-train-001) O‘quv rejimini apparatga ulash · **VERIFIED** · qisman · rollar qisman

- [`src/http/handlers/admin/training_inline_tests.rs:387`](../../../src/http/handlers/admin/training_inline_tests.rs#L387) `training_selection_is_independent_of_display_rename` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/training_inline_tests.rs:414`](../../../src/http/handlers/admin/training_inline_tests.rs#L414) `training_virtual_input_cannot_be_a_production_apparatus_id` — o‘tdi [E13](../test-runs.md#e13)
- **Tayanch** [`test/admin_training_mode_bridge_test.dart:54`](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart#L54) `training toggle writes the dedicated canonical-id mode switch` — o‘tdi [V09](../test-runs.md#v09)
- [`test/admin_training_mode_bridge_test.dart:83`](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart#L83) `training page reads its mode from the dedicated switch` — o‘tdi [V09](../test-runs.md#v09)

**Tayanch natijasi** O‘quv rejimini o‘chirganda bitta so‘rov maxsus yo‘lga uskunaning kanonik ID si va enabled false bilan yuboriladi. [`tekshiruv`:74](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart#L74) · [`tekshiruv`:76](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart#L76) · [`tekshiruv`:77](../../../../accord_mobile_v2/test/admin_training_mode_bridge_test.dart#L77)

**Given** aparatchi va master bitta kesish apparatini ko‘radi

**When** training enabled bo‘lib ikkalasi training Start yuboradi

**Then** master 403 oladi, aparatchiga faqat enabled va biriktirilgan apparatning mashq xaritasi hamda control keladi, real orderga Start yozilmaydi

## BR-TRAIN-002

[BR-TRAIN-002](../rules/train.md#br-train-002) O‘quv xaritasi va buyurtmasini saqlash · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/handlers/admin/training_inline_tests.rs:158`](../../../src/http/handlers/admin/training_inline_tests.rs#L158) `new_training_order_snapshots_rezka_frame_count` — o‘tdi [E13](../test-runs.md#e13)
- [`src/db/tests/training_workspace.rs:22`](../../../src/db/tests/training_workspace.rs#L22) `deleting_training_order_removes_only_its_queue_states` — DB testi bajarilmadi
- [`src/db/tests/training_workspace.rs:136`](../../../src/db/tests/training_workspace.rs#L136) `training_map_save_requires_existing_primary_and_alternative_apparatus_ids` — DB testi bajarilmadi
- [`test/admin_training_order_flow_test.dart:35`](../../../../accord_mobile_v2/test/admin_training_order_flow_test.dart#L35) `training order flow includes the selected apparatus stage` — o‘tdi [V05](../test-runs.md#v05)
- [`test/admin_training_order_flow_test.dart:72`](../../../../accord_mobile_v2/test/admin_training_order_flow_test.dart#L72) `order flow rejects a display name without canonical apparatus id` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Yangi o‘quv xaritasida ikkinchi tugunning rezka_kadr_count qiymati 4 bo‘ladi. [`tekshiruv`:175](../../../src/http/handlers/admin/training_inline_tests.rs#L175)

**Given** bir xil raqam bilan ikki trening order

**When** parallel saqlash

**Then** bitta raqamli bitta training order va unga mos andoza, ikkinchi variant rad, muvaffaqiyatsiz tranzaksiyaning andozasi qolmaydi

## BR-TRAIN-003

[BR-TRAIN-003](../rules/train.md#br-train-003) O‘quv WIP to‘plamini yaratish va olish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/handlers/admin/training_inline_tests.rs:195`](../../../src/http/handlers/admin/training_inline_tests.rs#L195) `cold_glue_training_reuses_lamination_input_and_preserves_its_identity` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/training_inline_tests.rs:218`](../../../src/http/handlers/admin/training_inline_tests.rs#L218) `laminatsiya_training_map_gets_virtual_bosma_input` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/training_inline_tests.rs:262`](../../../src/http/handlers/admin/training_inline_tests.rs#L262) `rezka_training_map_gets_virtual_laminatsiya_input` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/training_inline_tests.rs:431`](../../../src/http/handlers/admin/training_inline_tests.rs#L431) `unsupported_training_map_does_not_get_virtual_input` — o‘tdi [E13](../test-runs.md#e13)
- [`test/admin_training_api_test_cases_resplit_part_01.dart:26`](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart#L26) `missing training generation endpoint does not use legacy map fallback` — o‘tdi [V05](../test-runs.md#v05)
- [`test/admin_training_api_test_cases_resplit_part_02.dart:5`](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_02.dart#L5) `training rezka order gets a Laminatsiya input batch on generation` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Sovuq yelimda laminatsiya oqimi va o‘quv kirishi ishlatiladi, maqsad roli glue bo‘lib qoladi. [`tekshiruv`:201](../../../src/http/handlers/admin/training_inline_tests.rs#L201) · [`tekshiruv`:213](../../../src/http/handlers/admin/training_inline_tests.rs#L213) · [`tekshiruv`:214](../../../src/http/handlers/admin/training_inline_tests.rs#L214)

**Given** alohida sinov bazasida boshlangan T1 va tegilmagan T2 uchun training input va bog‘liq progress bor

**When** T1 ga apparatus hamda QR filtrlarisiz DELETE yuboriladi

**Then** T1 ning mos input va progress yozuvlari bitta tranzaksiyada olinadi, T2 o‘zgarishsiz. Boshlangan T1 ni shunday o‘chirishga ruxsat berish talabi UNKNOWN

## BR-TRAIN-004

[BR-TRAIN-004](../rules/train.md#br-train-004) O‘quv materialini ulash va Start · **IMPLEMENTED** · qisman · salbiy holat qisman

- [`test/admin_training_api_test_cases_resplit_part_01.dart:61`](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_01.dart#L61) `training raw material is linked to order and apparatus state` — o‘tdi [V05](../test-runs.md#v05)
- [`src/http/handlers/admin/training_inline_tests.rs:374`](../../../src/http/handlers/admin/training_inline_tests.rs#L374) `training_input_qr_order_id_is_case_insensitive` — o‘tdi [E13](../test-runs.md#e13)

**Given** ikkita ulangan material va bitta yaroqli skan, WIP tayyor

**When** training Start

**Then** ushbu skan sharti o‘tadi, yot ikkinchi skan bilan rad

## BR-TRAIN-005

[BR-TRAIN-005](../rules/train.md#br-train-005) O‘quv ishini topshirish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/handlers/admin/training_inline_tests.rs:301`](../../../src/http/handlers/admin/training_inline_tests.rs#L301) `training_input_batch_set_uses_partial_then_full_completion` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/training_inline_tests.rs:480`](../../../src/http/handlers/admin/training_inline_tests.rs#L480) `rezka_training_output_matches_production_frame_fan_out` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/training_inline_tests.rs:578`](../../../src/http/handlers/admin/training_inline_tests.rs#L578) `intermediate_training_rezka_uses_configured_output_groups` — o‘tdi [E13](../test-runs.md#e13)
- [`src/http/handlers/admin/training_inline_tests.rs:638`](../../../src/http/handlers/admin/training_inline_tests.rs#L638) `rezka_training_output_requires_kadr_count_before_state_change` — o‘tdi [E13](../test-runs.md#e13)
- [`test/admin_training_api_test_cases_resplit_part_02.dart:237`](../../../../accord_mobile_v2/test/admin_training_api_test_cases_resplit_part_02.dart#L237) `training input batch set keeps partial and final completion separate` — o‘tdi [V05](../test-runs.md#v05)

**Tayanch natijasi** Ishlanmagan kirish qolganda to‘liq hisobot talab qilinmaydi, oxirgi kirishda talab qilinadi. [`tekshiruv`:326](../../../src/http/handlers/admin/training_inline_tests.rs#L326) · [`tekshiruv`:333](../../../src/http/handlers/admin/training_inline_tests.rs#L333) · [`tekshiruv`:361](../../../src/http/handlers/admin/training_inline_tests.rs#L361)

**Given** bir xil training input va oxirgi Waiting uchun ikki apparatchi bir xil eski snapshotni olgan

**When** ikkalasi Start, so‘ng qabul qilingan holatda Complete yuboradi

**Then** oxirgi input muvaffaqiyatda processed va queue completed. UNKNOWN — nechta urinish qabul qilinadi. Actor, training event, output ID lari va inputga bog‘langan yozuvlar soni qayd etiladi

## BR-TRAIN-006

[BR-TRAIN-006](../rules/train.md#br-train-006) O‘quv holati va tarixini ko‘rish · **IMPLEMENTED** · bevosita test topilmadi · bevosita yo‘q

Bevosita nomlangan sinov aniqlanmadi.

**Given** birinchi input yopildi, ikkinchisi waiting

**When** completed-orders va statuses so‘raldi

**Then** qisman complete yakuniy completed sifatida ko‘rsatilmaydi

## BR-TRAIN-007

[BR-TRAIN-007](../rules/train.md#br-train-007) O‘quv navbatini qayta boshlash · **IMPLEMENTED** · bevosita test topilmadi · bevosita yo‘q

Bevosita nomlangan sinov aniqlanmadi.

**Given** ikki apparatda ishlatilgan WIP va voqealar bor

**When** avval bir apparat, keyin bo‘sh parametr bilan restart

**Then** birinchi urinishda faqat tanlangan uskuna, ikkinchisida qolgan training queue state va eventlar ketadi, reset_count o‘chgan state soniga teng. Alohida input va progress qayta yaratilmaydi

## BR-TRAIN-008

[BR-TRAIN-008](../rules/train.md#br-train-008) O‘quv rasmini yuklash va olib tashlash · **IMPLEMENTED** · bevosita test topilmadi · bevosita yo‘q

Bevosita nomlangan sinov aniqlanmadi.

**Given** ikki turli ref, bir xil rasm ID

**When** ikkinchi actor GET va DELETE qiladi

**Then** topilmaydi, birinchi actor rasmi saqlanadi
