# Tayyorlov kesimi · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-cut) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/cut.md) · [Kirish va SQL](../trace/cut.md) · [Sinovlar](../coverage/cut.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-CUT-001

[BR-CUT-001](../rules/cut.md#br-cut-001) Bichim topshirish · **IMPLEMENTED** · qisman

- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`test/preparation_orders_list_test.dart:1118`](../../../../accord_mobile_v2/test/preparation_orders_list_test.dart#L1118) `CPP apparatus mixes orders and formulas only in Barchasi` — o‘tdi [V03](../test-runs.md#v03)

**Given** formulasiz pending legacy so‘rov

**When** avvalgi request_id bilan ham variant, ham metr almashtiriladi

**Then** conflict, dastlabki request_json, metr va queue holati saqlanadi, yangi job yoki retsept yozilmaydi

## BR-CUT-002

[BR-CUT-002](../rules/cut.md#br-cut-002) Bichim va Seriyoni tahrirlash · **IMPLEMENTED** · qisman · istisno qisman

- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`test/preparation_cutting_edit_screen_test.dart:18`](../../../../accord_mobile_v2/test/preparation_cutting_edit_screen_test.dart#L18) `master edits the saved plan in place and running rolls stay read-only` — o‘tdi [V03](../test-runs.md#v03)

**Given** ish boshlangan, ombor bo‘sh

**When** master PATCH qiladi, so‘ng PUT bilan formulani yangilaydi

**Then** legacy ombor shartlari o‘tsa saqlanadi, to‘liq tahrir bloklanadi

## BR-CUT-003

[BR-CUT-003](../rules/cut.md#br-cut-003) Bichim navbatini siljitish · **IMPLEMENTED** · qisman

- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`test/preparation_work_map_screen_test.dart:101`](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L101) `master keeps the active roll fixed and saves the new pending order` — o‘tdi [V03](../test-runs.md#v03)

**Given** ikki master qurilmasida bir xil sequence_version

**When** ikki turli o‘zgartirish parallel yuboriladi

**Then** birinchi o‘zgarish versiyani almashtirsa ikkinchisi conflict

## BR-CUT-004

[BR-CUT-004](../rules/cut.md#br-cut-004) Bichim Start va Resume · **IMPLEMENTED** · qisman · rol almashuvi qisman

- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`test/preparation_cutting_work_screen_test.dart:92`](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L92) `worker swipes tabs, keeps the warehouse action, and reprints from QR` — o‘tdi [V03](../test-runs.md#v03)

**Given** X boshlagan ishdan rulonni ajratdi va jamoasi o‘zgardi

**When** Y avvalgi teamda Resume so‘raydi

**Then** worker_id saqlangan, Y ga Forbidden

## BR-CUT-005

[BR-CUT-005](../rules/cut.md#br-cut-005) Bichim Pause va astatka · **IMPLEMENTED** · qisman · istisno qisman

- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`test/preparation_cutting_work_screen_test.dart:92`](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L92) `worker swipes tabs, keeps the warehouse action, and reprints from QR` — o‘tdi [V03](../test-runs.md#v03)

**Given** bir xil paused ish

**When** remainder_m=0 bilan Remainder, so‘ng asosli Complete

**Then** birinchisi rad, Complete da nol mumkin

## BR-CUT-006

[BR-CUT-006](../rules/cut.md#br-cut-006) Rulonni ajratish va bichimni tugatish · **IMPLEMENTED** · qisman

- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`src/core/preparation_parts/cutting_work.rs:616`](../../../src/core/preparation_parts/cutting_work.rs#L616) `roll_reports_require_measurements_and_valid_order_ids` — o‘tdi [E04](../test-runs.md#e04)
- [`test/preparation_cutting_work_screen_test.dart:92`](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L92) `worker swipes tabs, keeps the warehouse action, and reprints from QR` — o‘tdi [V03](../test-runs.md#v03)

**Given** ajratish javobi yo‘qoldi, keyin jamoa almashdi

**When** aynan eski detach kaliti qaytdi

**Then** joriy team tekshiruvi replaydan oldin, boshqa teamga oldingi barcode berilmaydi

## BR-CUT-007

[BR-CUT-007](../rules/cut.md#br-cut-007) Bichimni muzlatish, erta yopish yoki bekor qilish · **IMPLEMENTED** · qisman · istisno qisman

- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`test/preparation_work_map_screen_test.dart:101`](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L101) `master keeps the active roll fixed and saves the new pending order` — o‘tdi [V03](../test-runs.md#v03)

**Given** early_close_requested va egasi rulonni yechmagan

**When** CancelFreeze so‘raladi

**Then** conflict, erta yopish so‘rovi qoladi

## BR-CUT-008

[BR-CUT-008](../rules/cut.md#br-cut-008) Bichim natijasini kirim qilish · **IMPLEMENTED** · qisman

- [`src/core/preparation_parts/cutting_work.rs:616`](../../../src/core/preparation_parts/cutting_work.rs#L616) `roll_reports_require_measurements_and_valid_order_ids` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi

**Given** ikkita rulon, faqat ikkinchisining eni boshqa

**When** bitta Complete

**Then** birinchi EPC ham stockka tushmaydi, revision saqlanadi

## BR-CUT-009

[BR-CUT-009](../rules/cut.md#br-cut-009) Bichim yorlig‘ini chop etish · **VERIFIED** · qisman

- **Tayanch** [`src/core/preparation_parts/cutting_work.rs:588`](../../../src/core/preparation_parts/cutting_work.rs#L588) `bluetooth_print_requires_one_roll_and_supported_printer` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`test/preparation_cutting_work_screen_test.dart:92`](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L92) `worker swipes tabs, keeps the warehouse action, and reprints from QR` — o‘tdi [V03](../test-runs.md#v03)

**Tayanch natijasi** Mos Bluetooth parametri o‘tadi, qo‘llanmaydigan printer yoki mos kelmaydigan rulon so‘rovi rad. [`tekshiruv`:604](../../../src/core/preparation_parts/cutting_work.rs#L604) · [`tekshiruv`:608](../../../src/core/preparation_parts/cutting_work.rs#L608) · [`tekshiruv`:610](../../../src/core/preparation_parts/cutting_work.rs#L610)

**Given** kirim commitidan keyin printer tayyorlash xato, so‘ng login o‘chirildi

**When** label endpointi qayta chaqiriladi

**Then** eski kirim qoladi, qayta yorliq berilmaydi

## BR-CUT-010

[BR-CUT-010](../rules/cut.md#br-cut-010) Eski rulon uchun Rezka sxemasi · **IMPLEMENTED** · qisman · PG va V2 birga sinalmagan

- [`src/core/preparation_parts/cutting_work.rs:546`](../../../src/core/preparation_parts/cutting_work.rs#L546) `rezka_layout_is_saved_without_lane_confirmation_and_selects_the_machine` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/tests/raw_material_split.rs:52`](../../../src/db/tests/raw_material_split.rs#L52) `raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` — DB testi bajarilmadi
- [`src/db/tests/raw_material_split.rs:530`](../../../src/db/tests/raw_material_split.rs#L530) `verify_guided_rezka` — DB testi bajarilmadi

Yuqoridagi PG testi [yordamchini chaqiradi](../../../src/db/tests/raw_material_split.rs#L521). `verify_guided_rezka` ichida [boshqa master](../../../src/db/tests/raw_material_split.rs#L582), [eski revision](../../../src/db/tests/raw_material_split.rs#L583) va [to‘liq bo‘lmagan orderlar](../../../src/db/tests/raw_material_split.rs#L584) rad etiladi. Bu ikkita mustaqil test degani emas.

**Given** bir barcode bo‘yicha ikkita master oynasi ochiq

**When** bir xil revision bilan ikki xil joylashuv tasdiqlanadi

**Then** birinchi guided_roll va yangi revision saqlanadi, keyingi tasdiq eskirgan revision yoki avvalgi sxema tufayli rad, label va stock miqdori saqlanadi

## BR-CUT-011

[BR-CUT-011](../rules/cut.md#br-cut-011) Bichim tarixi va kunlik ish · **IMPLEMENTED** · qisman · istisno qisman

- [`src/http/admin_route_tests/preparation_orders.rs:303`](../../../src/http/admin_route_tests/preparation_orders.rs#L303) `preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` — DB testi bajarilmadi
- [`test/preparation_work_map_screen_test.dart:31`](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31) `cutting socket applies the shared Admin sequence edit and row deltas` — o‘tdi [V03](../test-runs.md#v03)
- [`test/raw_material_split_test.dart:1033`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1033) `legacy daily response uses the assigned small machine on the selected day` — o‘tdi [V02](../test-runs.md#v02)
- [`test/raw_material_split_test.dart:1140`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1140) `legacy daily response never reports a truncated day as complete` — o‘tdi [V02](../test-runs.md#v02)

**Given** Toshkent vaqti bilan 23:59:59 va 00:00:00 da ayni ishchi ikkita split yuborgan

**When** keyingi kunning daily ro‘yxati olinadi

**Then** faqat yarim tundan boshlangan hodisa hisoblanadi

## BR-CUT-012

[BR-CUT-012](../rules/cut.md#br-cut-012) Kadr va variant rejasini tanlash · **VERIFIED** · qisman

- **Tayanch** [`test/preparation_cutting_test.dart:38`](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L38) `micron allowance is reserved once per parent and uses the saved range` — o‘tdi [V09](../test-runs.md#v09)
- [`test/preparation_cutting_test.dart:58`](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L58) `2200–2500 mm admits both endpoints and rejects outside layouts` — o‘tdi [V09](../test-runs.md#v09)
- [`test/preparation_cutting_test.dart:125`](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L125) `manual mixed lengths separate variant metres from order output` — o‘tdi [V09](../test-runs.md#v09)
- [`test/preparation_cutting_test.dart:161`](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L161) `automatic mode offers a variant only when the regular plan is narrow` — o‘tdi [V09](../test-runs.md#v09)
- [`src/core/preparation_parts/cutting_work.rs:546`](../../../src/core/preparation_parts/cutting_work.rs#L546) `rezka_layout_is_saved_without_lane_confirmation_and_selects_the_machine` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Saqlangan mikron chegarasida bir ota rulon uchun ikkita yo‘lak, 2400 en va 33000 metr olinadi. [`tekshiruv`:49](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L49) · [`tekshiruv`:50](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L50) · [`tekshiruv`:51](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L51)

**Given** V2 chegaradagi enni tanladi, serverda limit kamaydi

**When** eski taklif tasdiqlanadi

**Then** yangi min va max bo‘yicha rad, job yaratilmaydi
