# Bo‘yoq qaytarish · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-paint) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/paint.md) · [Kirish va SQL](../trace/paint.md) · [Sinovlar](../coverage/paint.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-PAINT-001

[BR-PAINT-001](../rules/paint.md#br-paint-001) Qaytarilgan bo‘yoq so‘rovini berish · **VERIFIED** · qisman · takror qisman

- **Tayanch** [`src/http/admin_route_tests/boyoqchi_returned_paint.rs:58`](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) `aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/boyoqchi_returned_paint.rs:132`](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) `image_only_report_waits_for_boyoqchi_and_completes_same_record_once` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/returned_paint_inline_tests.rs:60`](../../../src/core/returned_paint_inline_tests.rs#L60) `minimum_returned_paint_fields_are_checked_per_usage` — o‘tdi [E04](../test-runs.md#e04)
- [`test/returned_paint_models_test.dart:122`](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L122) `close rule requires three fields in each tab or image-only input` — o‘tdi [V02](../test-runs.md#v02)

**Tayanch natijasi** Aparatchi so‘rovni yaratadi, cheklangan o‘quvchi 403 oladi, bo‘yoqchi ro‘yxatni ochadi. [`tekshiruv`:87](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L87) · [`tekshiruv`:97](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L97) · [`tekshiruv`:107](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L107)

**Given** mustaqil POST saqlandi, javob kelmadi

**When** xuddi shu qiymatlar takror yuborildi

**Then** ikki ID ehtimoli va amaldagi qator soni qayd qilinadi

## BR-PAINT-002

[BR-PAINT-002](../rules/paint.md#br-paint-002) Bo‘yoq va spirt sarfini hisoblash · **VERIFIED** · qisman · chegara qisman

- **Tayanch** [`src/core/returned_paint_inline_tests.rs:6`](../../../src/core/returned_paint_inline_tests.rs#L6) `rasxot_and_astatka_stay_separate` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/returned_paint_inline_tests.rs:93`](../../../src/core/returned_paint_inline_tests.rs#L93) `calculates_color_mix_and_all_solvent_fields_as_pure_alcohol` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/returned_paint_inline_tests.rs:129`](../../../src/core/returned_paint_inline_tests.rs#L129) `treats_named_values_inside_mix_item_as_mix` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/returned_paint_inline_tests.rs:158`](../../../src/core/returned_paint_inline_tests.rs#L158) `rejects_astatka_that_would_make_a_final_value_negative` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/returned_paint_inline_tests.rs:187`](../../../src/core/returned_paint_inline_tests.rs#L187) `keeps_eleven_digit_input_precision_without_floating_point_rounding` — o‘tdi [E04](../test-runs.md#e04)
- [`test/returned_paint_models_test.dart:68`](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L68) `astatka values become the aggregate return ink amount` — o‘tdi [V02](../test-runs.md#v02)
- [`src/http/handlers/admin/production_maps/queue_action_tests.rs:164`](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L164) `astatka_exceeding_rasxot_returns_stable_queue_error_code` — o‘tdi [E29](../test-runs.md#e29)

**Tayanch natijasi** Rasxot Mix = 3 va astatka Mix = 1 alohida qoladi. Qaytgan jami 1. [`tekshiruv`:53](../../../src/core/returned_paint_inline_tests.rs#L53) · [`tekshiruv`:55](../../../src/core/returned_paint_inline_tests.rs#L55) · [`tekshiruv`:56](../../../src/core/returned_paint_inline_tests.rs#L56)

**Given** astatkada 1 kg lak va 1 kg mix, yetarli rasxot va uchinchi 0 maydon

**When** hisobot hisoblanadi

**Then** jami 2 kg, sof tarkib uchun lak qo‘shilmaydi, mix 0.7 va 0.3

## BR-PAINT-003

[BR-PAINT-003](../rules/paint.md#br-paint-003) Rasm yuklash, olish va o‘chirish · **VERIFIED** · qisman · parallel holat yo‘q

- **Tayanch** [`src/http/admin_route_tests/boyoqchi_returned_paint.rs:132`](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) `image_only_report_waits_for_boyoqchi_and_completes_same_record_once` — o‘tdi [E04](../test-runs.md#e04)
- [`test/returned_paint_models_test.dart:94`](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L94) `image-only report keeps waiting status and image metadata` — o‘tdi [V02](../test-runs.md#v02)

**Tayanch natijasi** Rasm yuklanadi, boshqa buyurtmaga qo‘shish va bog‘langan rasmni o‘chirish 400 qaytaradi. [`tekshiruv`:155](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L155) · [`tekshiruv`:180](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L180) · [`tekshiruv`:324](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L324)

**Given** egasi rasmni so‘rovga qo‘shib turibdi

**When** parallel DELETE

**Then** so‘rov oldin saqlansa DELETE ruxsat olmaydi, rasm avval o‘chsa unga bog‘langan so‘rov FK orqali saqlanmaydi. Saqlangan image_id ga mos tasvir qoladi

## BR-PAINT-004

[BR-PAINT-004](../rules/paint.md#br-paint-004) Bo‘yoqchi hisobotni yakunlashi · **VERIFIED** · qisman · parallel holat yo‘q

- [`src/http/admin_route_tests/boyoqchi_returned_paint.rs:58`](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) `aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/http/admin_route_tests/boyoqchi_returned_paint.rs:132`](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) `image_only_report_waits_for_boyoqchi_and_completes_same_record_once` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Rasmli so‘rov waiting_for_boyoqchi_input dan completed ga o‘sha ID bilan o‘tadi, takrorda yana shu ID qaytadi. [`tekshiruv`:227](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L227) · [`tekshiruv`:272](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L272) · [`tekshiruv`:296](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L296)

**Given** ikki bo‘yoqchi bir waiting yozuvni ochdi

**When** ikki xil valid hisobot parallel yuborildi

**Then** bitta to‘plam saqlanadi, keyingi javob amalda saqlanganini ko‘rsatadi

## BR-PAINT-005

[BR-PAINT-005](../rules/paint.md#br-paint-005) Bo‘yoq qoralamasini tiklash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`test/returned_paint_draft_store_test.dart:13`](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L13) `returned paint draft restores named fields, tab and image` — o‘tdi [V02](../test-runs.md#v02)
- [`test/returned_paint_draft_store_test.dart:41`](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L41) `returned paint draft rejects malformed or over-precision values` — o‘tdi [V02](../test-runs.md#v02)
- [`test/returned_paint_draft_store_test.dart:57`](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L57) `pantone hybrid keeps paint and mix fields separate` — o‘tdi [V02](../test-runs.md#v02)

**Tayanch natijasi** Qoralama yuklangach nomlangan qiymat 12.5 va image-1 identifikatori qaytadi. [`tekshiruv`:34](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L34) · [`tekshiruv`:38](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L38)

**Given** bir actor ikki apparatda bitta orderga qiymat yozdi

**When** faqat birinchi scope clear qilindi

**Then** birinchi apparatda qayta yuklash bo‘sh, ikkinchisida o‘z qiymatlari, rasmi va tanlangan bo‘limi saqlanadi, ERP dagi hisobot o‘zgarmaydi
