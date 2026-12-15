# Xomashyoni bo‘lish · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-split) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/split.md) · [Kirish va SQL](../trace/split.md) · [Sinovlar](../coverage/split.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-SPLIT-001

[BR-SPLIT-001](../rules/split.md#br-split-001) Bo‘linadigan rulonni skanerlash · **IMPLEMENTED** · qisman

- [`src/db/tests/raw_material_split.rs:52`](../../../src/db/tests/raw_material_split.rs#L52) `raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` — DB testi bajarilmadi
- [`test/raw_material_split_test.dart:686`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L686) `independent role, home, admin kind and fail closed route` — o‘tdi [V02](../test-runs.md#v02)
- [`test/raw_material_split_test.dart:1559`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1559) `roll lookup shows preparation notes and keeps measured weights` — o‘tdi [V02](../test-runs.md#v02)
- [`src/core/authz_tests.rs:6`](../../../src/core/authz_tests.rs#L6) `raw_material_split_role_has_only_its_independent_workspace_capability` — o‘tdi [E17](../test-runs.md#e17)

**Given** tayyorlov masteriga tegishli manba boshqa teamga o‘tdi

**When** avvalgi ishchi barcode ni qayta oladi

**Then** yangi scope mos kelmasa kesimga ruxsat yo‘q

## BR-SPLIT-002

[BR-SPLIT-002](../rules/split.md#br-split-002) Oddiy rulonni bo‘lish · **VERIFIED** · qisman

- **Tayanch** [`src/core/raw_material_split_tests.rs:100`](../../../src/core/raw_material_split_tests.rs#L100) `raw_material_split_minimum_width_and_exact_cut_plan` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/raw_material_split_tests.rs:127`](../../../src/core/raw_material_split_tests.rs#L127) `raw_material_split_exact_balance` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/raw_material_split_tests.rs:174`](../../../src/core/raw_material_split_tests.rs#L174) `raw_material_split_requires_positive_waste_even_with_balanced_net` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/raw_material_split_tests.rs:188`](../../../src/core/raw_material_split_tests.rs#L188) `raw_material_split_requires_measured_weights_and_explicit_waste` — o‘tdi [E04](../test-runs.md#e04)
- [`test/raw_material_split_test.dart:495`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L495) `width plans enforce 355 mm, exact total and usable remainder` — o‘tdi [V02](../test-runs.md#v02)
- [`test/raw_material_split_test.dart:524`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L524) `a narrow planned width can be cut only for its selected order` — o‘tdi [V02](../test-runs.md#v02)
- [`src/core/raw_material_split_tests.rs:235`](../../../src/core/raw_material_split_tests.rs#L235) `raw_material_split_length_m_validation` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/raw_material_split_tests.rs:217`](../../../src/core/raw_material_split_tests.rs#L217) `raw_material_split_name_uses_child_width_and_inherited_micron` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/raw_material_split_tests.rs:160`](../../../src/core/raw_material_split_tests.rs#L160) `raw_material_split_rejects_invalid_sizes_and_quantities` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** 700 mm enni aniq bo‘lmaydigan ikkita bo‘lak rad, mos keluvchi reja qabul qilinadi. [`tekshiruv`:106](../../../src/core/raw_material_split_tests.rs#L106) · [`tekshiruv`:109](../../../src/core/raw_material_split_tests.rs#L109)

**Given** tor rulon eni mos, lekin order boshqa va metraj bo‘sh

**When** saqlash

**Then** validate_cut_orders rad, yangi barcode yo‘q

## BR-SPLIT-003

[BR-SPLIT-003](../rules/split.md#br-split-003) Katta va kichik Rezka yo‘li · **VERIFIED** · qisman

- **Tayanch** [`src/db/postgres_raw_material_split.rs:694`](../../../src/db/postgres_raw_material_split.rs#L694) `dedicated_preparation_rezka_checks_assigned_stage_and_current_width` — o‘tdi [E24](../test-runs.md#e24)
- [`src/db/tests/raw_material_split.rs:52`](../../../src/db/tests/raw_material_split.rs#L52) `raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` — DB testi bajarilmadi
- [`test/raw_material_split_test.dart:1385`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1385) `guided QR sets widths and prefills editable lengths` — o‘tdi [V02](../test-runs.md#v02)

**Tayanch natijasi** Katta va kichik apparat identifikatorlari alohida. Mos tayinlov va amaldagi en katta kesimga yo‘l beradi. [`tekshiruv`:718](../../../src/db/postgres_raw_material_split.rs#L718) · [`tekshiruv`:719](../../../src/db/postgres_raw_material_split.rs#L719) · [`tekshiruv`:727](../../../src/db/postgres_raw_material_split.rs#L727)

**Given** katta apparatdan ko‘p kadrli bola chiqdi

**When** avval katta, so‘ng kichik apparat ishchisi bir xil bolani skanerlaydi

**Then** sxemada small bo‘lsa faqat mos teamdagi kichik apparat ruxsatli

## BR-SPLIT-004

[BR-SPLIT-004](../rules/split.md#br-split-004) Vazn tafovutini qayd qilish va qo‘llash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/raw_material_split_tests.rs:3`](../../../src/core/raw_material_split_tests.rs#L3) `raw_material_split_recorded_issue_requires_unchanged_measurements` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/raw_material_split_tests.rs:34`](../../../src/core/raw_material_split_tests.rs#L34) `raw_material_split_issues_record_exact_discrepancy_without_accepting_split` — o‘tdi [E04](../test-runs.md#e04)
- [`test/raw_material_split_test.dart:189`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L189) `issue retry survives lost or invalid response and stays separate from stock` — o‘tdi [V02](../test-runs.md#v02)
- [`test/raw_material_split_test.dart:231`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L231) `issue completion preserves exact net, measured waste and signed discrepancy` — o‘tdi [V02](../test-runs.md#v02)
- [`test/raw_material_split_test.dart:311`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L311) `saved issue permits measured stock and printing; edited measurements need a new report` — o‘tdi [V02](../test-runs.md#v02)

**Tayanch natijasi** Saqlangan tafovutga mos o‘lchov o‘tadi, o‘zgargan qiymat yoki mavjud bo‘lmagan hisobot ID si rad. [`tekshiruv`:14](../../../src/core/raw_material_split_tests.rs#L14) · [`tekshiruv`:17](../../../src/core/raw_material_split_tests.rs#L17) · [`tekshiruv`:19](../../../src/core/raw_material_split_tests.rs#L19)

**Given** invalid_waste qayd etilgan

**When** sonli waste bilan shu issue_id da yakunlash

**Then** eski waste mos kelmaydi, o‘lchov qayta qayd etilishi kerak

## BR-SPLIT-005

[BR-SPLIT-005](../rules/split.md#br-split-005) Bo‘lishni saqlash va qayta yuborish · **IMPLEMENTED** · qisman · rol almashuvi yo‘q

- [`src/db/tests/raw_material_split.rs:52`](../../../src/db/tests/raw_material_split.rs#L52) `raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` — DB testi bajarilmadi
- [`test/raw_material_split_test.dart:926`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L926) `lost response survives restart and reuses exactly the saved command` — o‘tdi [V02](../test-runs.md#v02)
- [`test/raw_material_split_test.dart:951`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L951) `malformed success and proxy failure preserve retry; domain rejection clears it` — o‘tdi [V02](../test-runs.md#v02)
- [`test/raw_material_split_test.dart:971`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L971) `uncertain commands are isolated per account` — o‘tdi [V02](../test-runs.md#v02)
- [`test/raw_material_split_test.dart:981`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L981) `parallel saves blocked; auth denial keeps retry key` — o‘tdi [V02](../test-runs.md#v02)

**Given** bir xil ref, ikki ruxsatli rol, birinchisida pending qolgan

**When** rol almashtirib yuborish ochiladi

**Then** bir xil baseUrl va ref uchun V2 bir xil pending kalitni hisoblaydi, boshqa body ni jo‘natmaydi. ERP replay izlashda rol almashsa birinchi rol javobi berilmaydi. Bir ref ga ikki real rol birikishi UNKNOWN

## BR-SPLIT-006

[BR-SPLIT-006](../rules/split.md#br-split-006) Bola rulon yorlig‘ini qayta olish · **VERIFIED** · qisman

- **Tayanch** [`src/http/handlers/raw_material_split.rs:238`](../../../src/http/handlers/raw_material_split.rs#L238) `raw_material_split_reprint_uses_saved_child_name_gross_and_core` — o‘tdi [E11](../test-runs.md#e11)
- [`test/raw_material_split_test.dart:733`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L733) `split labels replace source dimensions and preserve measured weights` — o‘tdi [V02](../test-runs.md#v02)
- [`test/raw_material_split_test.dart:1003`](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1003) `printer failure and reprint do not submit stock again` — o‘tdi [V02](../test-runs.md#v02)

**Tayanch natijasi** Bola rulonning saqlangan nomi, 3.5 brutto va 0.5 tara chopga tushadi. Eski variantda tara o‘chiq. [`tekshiruv`:248](../../../src/http/handlers/raw_material_split.rs#L248) · [`tekshiruv`:249](../../../src/http/handlers/raw_material_split.rs#L249) · [`tekshiruv`:260](../../../src/http/handlers/raw_material_split.rs#L260)

**Given** apparatning ish turi o‘zgargan, ishchining split roli, ruxsati, ref va ilgari saqlangan bola kodi o‘sha

**When** sinov drayveri bilan o‘z bola ruloniga qayta chop so‘raladi

**Then** saved yo‘li eski og‘irlik va bobinani beradi, yangi split yoki stock yo‘q. Hozirgi apparat doirasi bilan cheklash talabi UNKNOWN

## BR-SPLIT-007

[BR-SPLIT-007](../rules/split.md#br-split-007) Eski Rezka Repack · **CONFLICT** · qisman · integratsiya yo‘q

- [`src/core/rezka/service_tests.rs:83`](../../../src/core/rezka/service_tests.rs#L83) `split_keeps_scrap_in_repack_without_printing_qr` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/rezka/service_tests.rs:244`](../../../src/core/rezka/service_tests.rs#L244) `client_split_commits_only_after_prepared_epcs_are_confirmed` — o‘tdi [E11](../test-runs.md#e11)
- [`src/core/rezka/service_tests.rs:284`](../../../src/core/rezka/service_tests.rs#L284) `client_split_rejects_duplicate_prepared_epcs` — o‘tdi [E11](../test-runs.md#e11)
- [`src/app_tests.rs:221`](../../../src/app_tests.rs#L221) `app_state_routes_gscale_receipts_to_postgres_when_database_url_is_configured` — o‘tdi [E24](../test-runs.md#e24)
- [`src/http/rezka_route_tests.rs:47`](../../../src/http/rezka_route_tests.rs#L47) `rezka_split_creates_repack_and_prints_output_qrs` — o‘tdi [E11](../test-runs.md#e11)

**Given** AppState oddiy konfiguratsiyada, lookup muvaffaqiyatli

**When** V2 dan confirm yuborildi

**Then** NotConfigured va 503, yangi repack yoki stock yozuvi yo‘q, xomashyoni bo‘lish so‘roviga avtomatik o‘tmaydi
