# Chiqindi · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-waste) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/waste.md) · [Kirish va SQL](../trace/waste.md) · [Sinovlar](../coverage/waste.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-WASTE-001

[BR-WASTE-001](../rules/waste.md#br-waste-001) Kunlik chiqindini o‘qish · **CONFLICT** · qisman · qatlamlararo test yo‘q

- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`test/worker_daily_waste_screen_test.dart:22`](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22) `daily waste for ${role.name}` — o‘tdi [V02](../test-runs.md#v02)

**Given** tayyorlov ishchisi, shu kunda astatka bor

**When** V2 haqiqiy router orqali daily chaqiradi

**Then** amaldagi HTTP 403 va UI xatosi qayd qilinadi, boshqa ishchining yozuvi chiqmaydi

## BR-WASTE-002

[BR-WASTE-002](../rules/waste.md#br-waste-002) Quti va sikllarni ko‘rish · **CONFLICT** · qisman · rollar qisman

- [`test/waste_bins_test.dart:73`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) `the waste receiver has its own capability-gated system workspace` — o‘tdi [V02](../test-runs.md#v02)
- [`tests/metalayzer_role.rs:280`](../../../tests/metalayzer_role.rs#L280) `waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/waste_warehouse.rs:83`](../../../tests/waste_warehouse.rs#L83) `waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` — ishga tushirilmadi, ignore

**Given** Rezka masterida faol kesish uskunasi va ikkala queue huquqi bor

**When** oddiy token bilan active so‘raladi

**Then** umumiy router 403 qaytaradi, active natijasi ochilmaydi, quti va joriy sikl o‘zgarmaydi

## BR-WASTE-003

[BR-WASTE-003](../rules/waste.md#br-waste-003) Quti ochish va sozlash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`tests/waste_bin_options.rs:119`](../../../tests/waste_bin_options.rs#L119) `receiver_can_configure_bins_with_apparatuses_and_no_operator_selection` — o‘tdi [E08](../test-runs.md#e08)
- [`tests/metalayzer_role.rs:280`](../../../tests/metalayzer_role.rs#L280) `waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` — o‘tdi [E01](../test-runs.md#e01)
- [`test/waste_bins_test.dart:90`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L90) `the API does not request operator options without a token and passes QR denial through` — o‘tdi [V02](../test-runs.md#v02)
- [`tests/waste_warehouse.rs:83`](../../../tests/waste_warehouse.rs#L83) `waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` — ishga tushirilmadi, ignore

**Tayanch natijasi** Uskuna tanlovida operatorlar ro‘yxati yo‘q. Yaroqsiz kirish sozlamasi waste_access_invalid beradi. [`tekshiruv`:196](../../../tests/waste_bin_options.rs#L196) · [`tekshiruv`:197](../../../tests/waste_bin_options.rs#L197) · [`tekshiruv`:205](../../../tests/waste_bin_options.rs#L205)

**Given** quti open, apparatlar tartibi teskari, tara o‘sha

**When** configure takrorlandi

**Then** doira bir xil, yangi bog‘lanish yo‘q

## BR-WASTE-004

[BR-WASTE-004](../rules/waste.md#br-waste-004) Qutini uskunaga bog‘lash · **IMPLEMENTED** · qisman · rollar qisman

- [`src/db/postgres_waste_bins/tests.rs:24`](../../../src/db/postgres_waste_bins/tests.rs#L24) `waste_bin_lifecycle` — DB testi bajarilmadi
- [`tests/waste_warehouse.rs:83`](../../../tests/waste_warehouse.rs#L83) `waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` — ishga tushirilmadi, ignore
- [`test/waste_bins_test.dart:310`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) `operator attaches reported waste and swaps the bin` — o‘tdi [V02](../test-runs.md#v02)

**Given** bir apparatning ikki turli ruxsatli operatori

**When** bir xil qutini parallel bog‘laydi

**Then** bitta ochiq sikl, dastlabki ochgan shaxs saqlanadi

## BR-WASTE-005

[BR-WASTE-005](../rules/waste.md#br-waste-005) Hisobotdan chiqindi yozish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/db/postgres_production_map/waste.rs:102`](../../../src/db/postgres_production_map/waste.rs#L102) `a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` — o‘tdi [E27](../test-runs.md#e27)
- [`src/db/postgres_waste_bins/tests.rs:24`](../../../src/db/postgres_waste_bins/tests.rs#L24) `waste_bin_lifecycle` — DB testi bajarilmadi

**Tayanch natijasi** 5 kg jami va aynan shu yig‘indidagi toifalar birga berilsa 5 kg olinadi. Jami bo‘lmasa toifalar yig‘iladi, aniq nol berilsa nol qoladi. [`tekshiruv`:104](../../../src/db/postgres_production_map/waste.rs#L104) · [`tekshiruv`:105](../../../src/db/postgres_production_map/waste.rs#L105) · [`tekshiruv`:106](../../../src/db/postgres_production_map/waste.rs#L106)

**Given** eski manual 3 kg, boshqa ishchi manual 2 kg

**When** birinchi ishchi 4 kg hisobot, keyin ayni ID bilan takror

**Then** faqat o‘zidan 3 kg qoplanadi, yangi units 1 kg bir marta

## BR-WASTE-006

[BR-WASTE-006](../rules/waste.md#br-waste-006) Chiqindini siklga qo‘shish · **IMPLEMENTED** · qisman · salbiy holat qisman

- [`test/waste_bins_test.dart:310`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) `operator attaches reported waste and swaps the bin` — o‘tdi [V02](../test-runs.md#v02)
- [`src/db/postgres_waste_bins/tests.rs:24`](../../../src/db/postgres_waste_bins/tests.rs#L24) `waste_bin_lifecycle` — DB testi bajarilmadi

**Given** 199 o‘z yozuvi va 1 yot yozuv

**When** bitta reconcile

**Then** NotFound, o‘z yozuvlari ham pending

## BR-WASTE-007

[BR-WASTE-007](../rules/waste.md#br-waste-007) Qutini topshirish va almashtirish · **IMPLEMENTED** · qisman · rollar qisman

- [`test/waste_bins_test.dart:310`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) `operator attaches reported waste and swaps the bin` — o‘tdi [V02](../test-runs.md#v02)
- [`src/db/postgres_waste_bins/tests.rs:24`](../../../src/db/postgres_waste_bins/tests.rs#L24) `waste_bin_lifecycle` — DB testi bajarilmadi

**Given** A qutini almashtirgan, B ham shu apparatda

**When** B bir xil replacement bilan takrorlaydi

**Then** almashtiruvchi siklni ochgan actor mos emasligi bilan conflict, avvalgi sealed va yangi open saqlanadi, uchinchi sikl yaratilmaydi

## BR-WASTE-008

[BR-WASTE-008](../rules/waste.md#br-waste-008) Chiqindi qabul qilish · **IMPLEMENTED** · qisman · chegara qisman

- [`tests/waste_warehouse.rs:83`](../../../tests/waste_warehouse.rs#L83) `waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` — ishga tushirilmadi, ignore
- [`test/waste_bins_test.dart:249`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L249) `weighing requires a destination and a reason for a difference outside tolerance` — o‘tdi [V02](../test-runs.md#v02)
- [`test/waste_bins_test.dart:123`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L123) `camera codes are reserved and receive/reset target one exact cycle` — o‘tdi [V02](../test-runs.md#v02)

**Given** expected 10 kg, tolerance 0.5, tara 1

**When** gross 11.5 va izoh bo‘sh

**Then** 10.5 netto ruxsat, 11.500001 gross uchun izoh talab qilinadi

## BR-WASTE-009

[BR-WASTE-009](../rules/waste.md#br-waste-009) Eski kirimga ombor tanlash va qutini bo‘shatish · **IMPLEMENTED** · qisman · parallel holat qisman

- [`tests/waste_warehouse.rs:83`](../../../tests/waste_warehouse.rs#L83) `waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` — ishga tushirilmadi, ignore
- [`test/waste_bins_test.dart:210`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L210) `an old receipt retains its measured kg when a destination is assigned` — o‘tdi [V02](../test-runs.md#v02)
- [`test/waste_bins_test.dart:123`](../../../../accord_mobile_v2/test/waste_bins_test.dart#L123) `camera codes are reserved and receive/reset target one exact cycle` — o‘tdi [V02](../test-runs.md#v02)

**Given** ikki qabulchi eski kirimga ikki ombor tanladi

**When** parallel destination

**Then** faqat bitta kirim, ikkinchi tanlov conflict
