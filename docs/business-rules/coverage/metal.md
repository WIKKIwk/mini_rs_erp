# Metalayzer · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-metal) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/metal.md) · [Kirish va SQL](../trace/metal.md) · [Sinovlar](../coverage/metal.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-METAL-001

[BR-METAL-001](../rules/metal.md#br-metal-001) Metalayzer materialini skanerlash · **VERIFIED** · qisman · istisno qisman

- [`tests/metalayzer_role.rs:89`](../../../tests/metalayzer_role.rs#L89) `metalayzer_accounts_use_the_existing_provisioning_and_login_with_only_their_capability` — o‘tdi [E01](../test-runs.md#e01)
- **Tayanch** [`tests/metalayzer.rs:274`](../../../tests/metalayzer.rs#L274) `scan_mark_rescan_is_role_scoped_and_does_not_change_stock` — o‘tdi [E05](../test-runs.md#e05)
- [`test/metalayzer_test.dart:287`](../../../../accord_mobile_v2/test/metalayzer_test.dart#L287) `API rejects another role, missing capability and demo sessions before HTTP` — o‘tdi [V09](../test-runs.md#v09)
- [`test/metalayzer_test.dart:441`](../../../../accord_mobile_v2/test/metalayzer_test.dart#L441) `account changes clear old material and discard late replies` — o‘tdi [V09](../test-runs.md#v09)

**Tayanch natijasi** Ruxsatli skanda avval belgi yo‘q. Belgilangandan so‘ng qayta o‘qish o‘zgargan holatni beradi. [`tekshiruv`:367](../../../tests/metalayzer.rs#L367) · [`tekshiruv`:368](../../../tests/metalayzer.rs#L368) · [`tekshiruv`:374](../../../tests/metalayzer.rs#L374)

**Given** to‘g‘ri skandan keyin ombor huquqi olib tashlandi

**When** eski sahifadan complete

**Then** huquq bekor qilingan ombordagi rulonga yangi belgi va actor yozilmaydi, miqdor o‘zgarmaydi

## BR-METAL-002

[BR-METAL-002](../rules/metal.md#br-metal-002) Metallashni tasdiqlash · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`tests/metalayzer.rs:274`](../../../tests/metalayzer.rs#L274) `scan_mark_rescan_is_role_scoped_and_does_not_change_stock` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/metalayzer.rs:386`](../../../tests/metalayzer.rs#L386) `postgres_mark_is_atomic_scoped_idempotent_and_retains_other_fields` — o‘tkazib yuborildi [E05](../test-runs.md#e05)
- [`test/metalayzer_test.dart:237`](../../../../accord_mobile_v2/test/metalayzer_test.dart#L237) `API reads and marks only barcode, then reads persisted true` — o‘tdi [V09](../test-runs.md#v09)
- [`test/metalayzer_test.dart:266`](../../../../accord_mobile_v2/test/metalayzer_test.dart#L266) `rejects stale-account replies, wrong barcode and false completion` — o‘tdi [V09](../test-runs.md#v09)
- [`test/metalayzer_test.dart:314`](../../../../accord_mobile_v2/test/metalayzer_test.dart#L314) `failed mark keeps false and allows an explicit retry` — o‘tdi [V09](../test-runs.md#v09)

**Tayanch natijasi** Belgilashdan so‘ng stock boshqa qiymatlari bilan saqlanadi, faqat is_metalayzer true bo‘ladi. [`tekshiruv`:372](../../../tests/metalayzer.rs#L372) · [`tekshiruv`:381](../../../tests/metalayzer.rs#L381)

**Given** saqlangandan so‘ng javob uzildi

**When** o‘sha kod qayta yuborildi

**Then** belgi true, ikkinchi updated_at va miqdor o‘zgarishi yo‘q

## BR-METAL-003

[BR-METAL-003](../rules/metal.md#br-metal-003) Metallanganlar tarixini varaqlash · **VERIFIED** · qisman · chegara qisman

- **Tayanch** [`tests/metalayzer.rs:203`](../../../tests/metalayzer.rs#L203) `marked_material_list_is_scoped_paginated_and_includes_consumed_stock` — o‘tdi [E05](../test-runs.md#e05)
- [`test/metalayzer_test.dart:99`](../../../../accord_mobile_v2/test/metalayzer_test.dart#L99) `marked materials can be paged, retried and refreshed` — o‘tdi [V09](../test-runs.md#v09)
- [`test/metalayzer_test.dart:167`](../../../../accord_mobile_v2/test/metalayzer_test.dart#L167) `drawer opens the list and switching accounts drops pending pages` — o‘tdi [V09](../test-runs.md#v09)

**Tayanch natijasi** Birinchi sahifaning a kursoridan keyin b kodi qaytadi va oxirgi kursor bo‘sh. [`tekshiruv`:267](../../../tests/metalayzer.rs#L267) · [`tekshiruv`:269](../../../tests/metalayzer.rs#L269) · [`tekshiruv`:270](../../../tests/metalayzer.rs#L270)

**Given** 101 ta ruxsatli belgilangan qator va deleted nusxa

**When** limit 500 va keyingi cursor

**Then** birinchi sahifada 100 ta, keyingi cursordan so‘ng 1 ta alohida ID, deleted qatori va takroriy ID yo‘q
