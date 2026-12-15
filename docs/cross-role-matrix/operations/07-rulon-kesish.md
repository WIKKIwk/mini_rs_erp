# Rulon kesish

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Mustaqil xomashyo rulonini bo‘lish](../operations/07-rulon-kesish.md#split) | 14 | 5 | 9 | 0 | 0 | 0 | 0 |
| [Katta kesimdan kichikka yo‘naltirilgan rulon](../operations/07-rulon-kesish.md#guided) | 15 | 6 | 6 | 3 | 0 | 0 | 0 |
| [Qirqim vaznidagi tafovut va sabab](../operations/07-rulon-kesish.md#diff) | 9 | 2 | 6 | 1 | 0 | 0 | 0 |
| [Bo‘lingan rulon yorlig‘ini tiklash](../operations/07-rulon-kesish.md#splitqr) | 8 | 2 | 5 | 1 | 0 | 0 | 0 |
| [Eski Rezka Repack va printer tasdig‘i](../operations/07-rulon-kesish.md#repack) | 7 | 1 | 1 | 4 | 0 | 1 | 1 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## SPLIT

### Mustaqil xomashyo rulonini bo‘lish

**Flutter va state** · [`rawSplitSource` · mobile_api_raw_material_split.dart:119](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L119) · [`_sourceLookup` · raw_material_split_screen.dart:158](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L158) · [`rawSplitSave` · mobile_api_raw_material_split.dart:130](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L130) · [`rawSplitScope` · mobile_api_raw_material_split.dart:7](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L7) · [`rawSplitSave` · mobile_api_raw_material_split.dart:153](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L153)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/raw-material-split/snapshot` · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Router** · [`routes` · core.rs:19](../../../src/http/router/mobile/core.rs#L19) · [`routes` · core.rs:20](../../../src/http/router/mobile/core.rs#L20) · [`routes` · core.rs:21](../../../src/http/router/mobile/core.rs#L21)

**Ruxsat** · H va raw_material.split. O‘ziga biriktirilgan guruh bo‘lmagan ombor, available va SPLITTABLE, revision va o‘lchovlar mos.

**ERP, domen va saqlash** · [`authorize` · raw_material_split.rs:20](../../../src/http/handlers/raw_material_split.rs#L20) · [`split` · postgres_raw_material_split.rs:278](../../../src/db/postgres_raw_material_split.rs#L278) · [`split` · postgres_raw_material_split.rs:334](../../../src/db/postgres_raw_material_split.rs#L334) · [`allows_preparation_cutting` · brigader.rs:54](../../../src/http/router/mobile/brigader.rs#L54) · [`split` · postgres_raw_material_split.rs:467](../../../src/db/postgres_raw_material_split.rs#L467) · [`split` · postgres_raw_material_split.rs:518](../../../src/db/postgres_raw_material_split.rs#L518) · [`source` · raw_material_split.rs:76](../../../src/http/handlers/raw_material_split.rs#L76) · [`validate` · raw_material_split.rs:136](../../../src/core/raw_material_split.rs#L136) · [`validate_outputs` · raw_material_split.rs:154](../../../src/core/raw_material_split.rs#L154) · [`split` · raw_material_split.rs:110](../../../src/http/handlers/raw_material_split.rs#L110) · [`from` · postgres_raw_material_split.rs:23](../../../src/db/postgres_raw_material_split.rs#L23) · [`load` · postgres_raw_material_split.rs:79](../../../src/db/postgres_raw_material_split.rs#L79) · [`read_source` · postgres_raw_material_split.rs:246](../../../src/db/postgres_raw_material_split.rs#L246) · [`validate_cut_orders` · postgres_raw_material_split.rs:160](../../../src/db/postgres_raw_material_split.rs#L160) · [`split` · postgres_raw_material_split.rs:326](../../../src/db/postgres_raw_material_split.rs#L326) · [`split` · postgres_raw_material_split.rs:417](../../../src/db/postgres_raw_material_split.rs#L417) · [`split` · postgres_raw_material_split.rs:576](../../../src/db/postgres_raw_material_split.rs#L576)

**Yaqin testlar** · [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:52](../../../src/db/tests/raw_material_split.rs#L52) · [`test · independent role, home, admin kind and fail closed route` · raw_material_split_test.dart:686](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L686) · [`test · roll lookup shows preparation notes and keeps measured weights` · raw_material_split_test.dart:1559](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1559) · [`raw_material_split_minimum_width_and_exact_cut_plan` · raw_material_split_tests.rs:100](../../../src/core/raw_material_split_tests.rs#L100) · [`raw_material_split_exact_balance` · raw_material_split_tests.rs:127](../../../src/core/raw_material_split_tests.rs#L127) · [`raw_material_split_requires_positive_waste_even_with_balanced_net` · raw_material_split_tests.rs:174](../../../src/core/raw_material_split_tests.rs#L174) · [`raw_material_split_requires_measured_weights_and_explicit_waste` · raw_material_split_tests.rs:188](../../../src/core/raw_material_split_tests.rs#L188) · [`test · width plans enforce 355 mm, exact total and usable remainder` · raw_material_split_test.dart:495](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L495) · [`test · a narrow planned width can be cut only for its selected order` · raw_material_split_test.dart:524](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L524) · [`test · lost response survives restart and reuses exactly the saved command` · raw_material_split_test.dart:926](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L926) · [`test · malformed success and proxy failure preserve retry; domain rejection clears it` · raw_material_split_test.dart:951](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L951) · [`test · uncertain commands are isolated per account` · raw_material_split_test.dart:971](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L971) · [`test · parallel saves blocked; auth denial keeps retry key` · raw_material_split_test.dart:981](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L981)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-SPLIT-001](../operations/07-rulon-kesish.md#cr-split-001) | H1 → H1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-SPLIT-002](../operations/07-rulon-kesish.md#cr-split-002) | H1 → H1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-SPLIT-003](../operations/07-rulon-kesish.md#cr-split-003) | H1 → H2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLIT-004](../operations/07-rulon-kesish.md#cr-split-004) | H1 → H2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLIT-005](../operations/07-rulon-kesish.md#cr-split-005) | H1 → H1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-SPLIT-006](../operations/07-rulon-kesish.md#cr-split-006) | H1 → H1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-SPLIT-007](../operations/07-rulon-kesish.md#cr-split-007) | H1 → H1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-SPLIT-008](../operations/07-rulon-kesish.md#cr-split-008) | P1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLIT-009](../operations/07-rulon-kesish.md#cr-split-009) | T1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLIT-010](../operations/07-rulon-kesish.md#cr-split-010) | H1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLIT-011](../operations/07-rulon-kesish.md#cr-split-011) | H1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLIT-012](../operations/07-rulon-kesish.md#cr-split-012) | H1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLIT-013](../operations/07-rulon-kesish.md#cr-split-013) | H1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLIT-014](../operations/07-rulon-kesish.md#cr-split-014) | H1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-SPLIT-001

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. 100 kg, ikkita bola 39 va 59 kg, 2 kg chiqindi. Duplicate bir xil request_id bilan.

**When** homashyo_rezkachi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Ikki bola, uch movement, delta −2, bitta javob. Parent 0 va consumed. Child barcode lar available. Parent, split_id, kg, tare, metr, kelib chiqish, event va tegishli assignment birga saqlanadi. H saved natijadan chop etadi. T jurnali va P/A uchun yangi barcode larni qayta o‘qish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#split).

Aniq dalil — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:249](../../../src/db/tests/raw_material_split.rs#L249).

#### CR-SPLIT-002

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Ushbu manba boshqa kalit bilan allaqachon bo‘lingan.

**When** homashyo_rezkachi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Ikki qurilmadan biri yutadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#split).

Aniq dalil — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:356](../../../src/db/tests/raw_material_split.rs#L356).

#### CR-SPLIT-003

**homashyo_rezkachi#1 → homashyo_rezkachi#2** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Ikkala xodim omborga biriktirilgan, H1 parent ni oldin commit qildi.

**When** homashyo_rezkachi#2 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Qulfdan keyin consumed. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#split).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:356](../../../src/db/tests/raw_material_split.rs#L356).

#### CR-SPLIT-004

**homashyo_rezkachi#1 → homashyo_rezkachi#2** · P0 · PARTIALLY_COVERED · [Q44](../open-questions/README.md#q44)

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. H2 H1 hosil qilgan available bolani yana ajratadi.

**When** homashyo_rezkachi#2 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Oldingi saved nusxa o‘zgarmaydi. Yangi ombor ruxsati va o‘lchovlar kerak. Parent 0 va consumed. Child barcode lar available. Parent, split_id, kg, tare, metr, kelib chiqish, event va tegishli assignment birga saqlanadi. H saved natijadan chop etadi. T jurnali va P/A uchun yangi barcode larni qayta o‘qish.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Ochiq qaror Q44. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#split).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:348](../../../src/db/tests/raw_material_split.rs#L348).

#### CR-SPLIT-005

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Oddiy splitda sof kg teng bo‘lsa ham chiqindi nol.

**When** homashyo_rezkachi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** O‘lchangan musbat chiqindi shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#split).

Aniq dalil — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:89](../../../src/db/tests/raw_material_split.rs#L89).

#### CR-SPLIT-006

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Revision eski yoki manba nomi o‘zgargan.

**When** homashyo_rezkachi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#split).

Aniq dalil — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:360](../../../src/db/tests/raw_material_split.rs#L360).

#### CR-SPLIT-007

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Bolalarni saqlashning keyingi yozuvi yiqiladi.

**When** homashyo_rezkachi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Rollback. Parent 100 kg va available. Split yozuvi yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#split).

Aniq dalil — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:406](../../../src/db/tests/raw_material_split.rs#L406).

#### CR-SPLIT-008

**material_taminotchi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q44](../open-questions/README.md#q44)

**Given** material_taminotchi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Oddiy rulon orderga bog‘langan.

**When** homashyo_rezkachi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Boshqa orderga yuborilsa konflikt. Aks holda mos bog‘lanish bolalar bo‘yicha ko‘chadi. Parent 0 va consumed. Child barcode lar available. Parent, split_id, kg, tare, metr, kelib chiqish, event va tegishli assignment birga saqlanadi. H saved natijadan chop etadi. T jurnali va P/A uchun yangi barcode larni qayta o‘qish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Ochiq qaror Q44. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#split).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:52](../../../src/db/tests/raw_material_split.rs#L52).

#### CR-SPLIT-009

**tayyorlov_masteri#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q44](../open-questions/README.md#q44)

**Given** tayyorlov_masteri#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Oddiy rulon orderga bog‘langan.

**When** homashyo_rezkachi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Boshqa orderga yuborilsa konflikt. Aks holda mos bog‘lanish bolalar bo‘yicha ko‘chadi. Parent 0 va consumed. Child barcode lar available. Parent, split_id, kg, tare, metr, kelib chiqish, event va tegishli assignment birga saqlanadi. H saved natijadan chop etadi. T jurnali va P/A uchun yangi barcode larni qayta o‘qish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Ochiq qaror Q44. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#split).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:52](../../../src/db/tests/raw_material_split.rs#L52).

#### CR-SPLIT-010

**homashyo_rezkachi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Mustaqil raw-material-split endpointi.

**When** aparatchi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Boshqa operator H rolini olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#split).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:146](../../../src/db/tests/raw_material_split.rs#L146).

#### CR-SPLIT-011

**homashyo_rezkachi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Mustaqil raw-material-split endpointi.

**When** rezka_master#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Boshqa operator H rolini olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#split).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:146](../../../src/db/tests/raw_material_split.rs#L146).

#### CR-SPLIT-012

**homashyo_rezkachi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Mustaqil raw-material-split endpointi.

**When** tayyorlov_masteri#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Boshqa operator H rolini olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#split).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:146](../../../src/db/tests/raw_material_split.rs#L146).

#### CR-SPLIT-013

**homashyo_rezkachi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. Mustaqil raw-material-split endpointi.

**When** admin#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** Boshqa operator H rolini olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#split).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:146](../../../src/db/tests/raw_material_split.rs#L146).

#### CR-SPLIT-014

**homashyo_rezkachi#1 → tayyorlov_ishchisi#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 bilan bog‘liq oddiy rulon va manba revision ma’lum. H ning oddiy rulonida I uchun T egasi va rejasi yo‘q.

**When** tayyorlov_ishchisi#1 bolalar eni, gross, bobina, netto va chiqindini yuboradi.

**Then** I faqat master manbasini yechadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#split).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:612](../../../src/db/tests/raw_material_split.rs#L612).


## GUIDED

### Katta kesimdan kichikka yo‘naltirilgan rulon

**Flutter va state** · [`rawSplitSource` · mobile_api_raw_material_split.dart:119](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L119) · [`_sourceLookup` · raw_material_split_screen.dart:158](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L158) · [`rawSplitScope` · mobile_api_raw_material_split.dart:7](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L7) · [`rawSplitSave` · mobile_api_raw_material_split.dart:130](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L130) · [`rawSplitSave` · mobile_api_raw_material_split.dart:153](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L153)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/raw-material-split/snapshot` · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split` · `GET /v1/mobile/preparation/rezka-machines` · `GET /v1/mobile/preparation/rezka-layout` · `PUT /v1/mobile/preparation/rezka-layout`

**Router** · [`routes` · core.rs:19](../../../src/http/router/mobile/core.rs#L19) · [`routes` · core.rs:20](../../../src/http/router/mobile/core.rs#L20) · [`routes` · core.rs:21](../../../src/http/router/mobile/core.rs#L21) · [`routes` · core.rs:49](../../../src/http/router/mobile/core.rs#L49) · [`routes` · core.rs:51](../../../src/http/router/mobile/core.rs#L51)

**Ruxsat** · I faol, large/small a’zolik, master ombori va tayyorlov egasi, mos sozlangan apparat hamda guided layout. T eski sxemada o‘z submitted rulonini tasdiqlaydi.

**ERP, domen va saqlash** · [`authorize` · raw_material_split.rs:20](../../../src/http/handlers/raw_material_split.rs#L20) · [`split` · postgres_raw_material_split.rs:278](../../../src/db/postgres_raw_material_split.rs#L278) · [`split` · postgres_raw_material_split.rs:334](../../../src/db/postgres_raw_material_split.rs#L334) · [`allows_preparation_cutting` · brigader.rs:54](../../../src/http/router/mobile/brigader.rs#L54) · [`resolve_source` · postgres_raw_material_split.rs:89](../../../src/db/postgres_raw_material_split.rs#L89) · [`allows_cut` · postgres_raw_material_split.rs:134](../../../src/db/postgres_raw_material_split.rs#L134) · [`split` · postgres_raw_material_split.rs:403](../../../src/db/postgres_raw_material_split.rs#L403) · [`legacy_rezka_layout` · guided_rezka.rs:58](../../../src/db/postgres_preparation/guided_rezka.rs#L58) · [`source` · raw_material_split.rs:76](../../../src/http/handlers/raw_material_split.rs#L76) · [`guided` · guided.rs:20](../../../src/core/raw_material_split/guided.rs#L20) · [`cut` · guided.rs:70](../../../src/core/raw_material_split/guided.rs#L70) · [`rezka_machines` · apparatus_settings.rs:83](../../../src/http/handlers/preparation/apparatus_settings.rs#L83) · [`confirm_legacy_rezka_layout` · apparatus_settings.rs:116](../../../src/http/handlers/preparation/apparatus_settings.rs#L116) · [`build_guided_roll` · cutting_work.rs:297](../../../src/core/preparation_parts/cutting_work.rs#L297) · [`split` · raw_material_split.rs:110](../../../src/http/handlers/raw_material_split.rs#L110) · [`from` · postgres_raw_material_split.rs:23](../../../src/db/postgres_raw_material_split.rs#L23) · [`load` · postgres_raw_material_split.rs:79](../../../src/db/postgres_raw_material_split.rs#L79) · [`read_source` · postgres_raw_material_split.rs:246](../../../src/db/postgres_raw_material_split.rs#L246) · [`split` · postgres_raw_material_split.rs:379](../../../src/db/postgres_raw_material_split.rs#L379) · [`split` · postgres_raw_material_split.rs:502](../../../src/db/postgres_raw_material_split.rs#L502) · [`legacy_rezka_layout` · guided_rezka.rs:10](../../../src/db/postgres_preparation/guided_rezka.rs#L10) · [`split` · postgres_raw_material_split.rs:417](../../../src/db/postgres_raw_material_split.rs#L417) · [`split` · postgres_raw_material_split.rs:467](../../../src/db/postgres_raw_material_split.rs#L467) · [`split` · postgres_raw_material_split.rs:518](../../../src/db/postgres_raw_material_split.rs#L518) · [`split` · postgres_raw_material_split.rs:576](../../../src/db/postgres_raw_material_split.rs#L576)

**Yaqin testlar** · [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:52](../../../src/db/tests/raw_material_split.rs#L52) · [`test · independent role, home, admin kind and fail closed route` · raw_material_split_test.dart:686](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L686) · [`test · roll lookup shows preparation notes and keeps measured weights` · raw_material_split_test.dart:1559](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1559) · [`dedicated_preparation_rezka_checks_assigned_stage_and_current_width` · postgres_raw_material_split.rs:694](../../../src/db/postgres_raw_material_split.rs#L694) · [`test · guided QR sets widths and prefills editable lengths` · raw_material_split_test.dart:1385](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1385) · [`rezka_layout_is_saved_without_lane_confirmation_and_selects_the_machine` · cutting_work.rs:546](../../../src/core/preparation_parts/cutting_work.rs#L546) · [`test · lost response survives restart and reuses exactly the saved command` · raw_material_split_test.dart:926](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L926) · [`test · malformed success and proxy failure preserve retry; domain rejection clears it` · raw_material_split_test.dart:951](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L951) · [`test · uncertain commands are isolated per account` · raw_material_split_test.dart:971](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L971) · [`test · parallel saves blocked; auth denial keeps retry key` · raw_material_split_test.dart:981](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L981)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-GUIDED-001](../operations/07-rulon-kesish.md#cr-guided-001) | T1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-GUIDED-002](../operations/07-rulon-kesish.md#cr-guided-002) | I1 → I2 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-GUIDED-003](../operations/07-rulon-kesish.md#cr-guided-003) | T1 → I1 → I2 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-GUIDED-004](../operations/07-rulon-kesish.md#cr-guided-004) | I1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-GUIDED-005](../operations/07-rulon-kesish.md#cr-guided-005) | I1 → T1 → I1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-GUIDED-006](../operations/07-rulon-kesish.md#cr-guided-006) | I1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-GUIDED-007](../operations/07-rulon-kesish.md#cr-guided-007) | I1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-GUIDED-008](../operations/07-rulon-kesish.md#cr-guided-008) | T1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-GUIDED-009](../operations/07-rulon-kesish.md#cr-guided-009) | T1 → T1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-GUIDED-010](../operations/07-rulon-kesish.md#cr-guided-010) | T1 → T2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-GUIDED-011](../operations/07-rulon-kesish.md#cr-guided-011) | T1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-GUIDED-012](../operations/07-rulon-kesish.md#cr-guided-012) | I1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-GUIDED-013](../operations/07-rulon-kesish.md#cr-guided-013) | I1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-GUIDED-014](../operations/07-rulon-kesish.md#cr-guided-014) | I1 → I2 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-GUIDED-015](../operations/07-rulon-kesish.md#cr-guided-015) | I1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-GUIDED-001

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 dan kelgan keng rulonning kadr tartibi ma’lum. T ga mos keng rulon, I1 katta apparatda.

**When** tayyorlov_ishchisi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** Qayta so‘rov bitta natijani beradi. Kadr bo‘yicha bolalar, kerak bo‘lsa requires_rezka, owner_role va owner_ref bilan tarix yoziladi. Bir necha kadr qolgan bola kichik apparatga o‘tadi. Oxirgi kesimdan so‘ng eligible rulon ishlab chiqarishga beriladi.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#guided).

Aniq dalil — [`verify_guided_rezka` · raw_material_split.rs:620](../../../src/db/tests/raw_material_split.rs#L620).

#### CR-GUIDED-002

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. I1 katta apparatda bo‘ldi. I2 o‘sha T ning kichik apparatida. 1300 mm bola, reja 600 va 700.

**When** tayyorlov_ishchisi#2 tavsiya qilingan bosqichda split yuboradi.

**Then** Har bir ishchining tarixi va kunligi alohida. Kadr bo‘yicha bolalar, kerak bo‘lsa requires_rezka, owner_role va owner_ref bilan tarix yoziladi. Bir necha kadr qolgan bola kichik apparatga o‘tadi. Oxirgi kesimdan so‘ng eligible rulon ishlab chiqarishga beriladi.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#guided).

Aniq dalil — [`verify_guided_rezka` · raw_material_split.rs:692](../../../src/db/tests/raw_material_split.rs#L692).

#### CR-GUIDED-003

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · COVERED

**Given** tayyorlov_masteri#1 dan kelgan keng rulonning kadr tartibi ma’lum. I1 katta apparatda bo‘ldi. I2 o‘sha T ning kichik apparatida. 1300 mm bola, reja 600 va 700.

**When** tayyorlov_ishchisi#2 tavsiya qilingan bosqichda split yuboradi.

**Then** Har bir ishchining tarixi va kunligi alohida. Kadr bo‘yicha bolalar, kerak bo‘lsa requires_rezka, owner_role va owner_ref bilan tarix yoziladi. Bir necha kadr qolgan bola kichik apparatga o‘tadi. Oxirgi kesimdan so‘ng eligible rulon ishlab chiqarishga beriladi.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#guided).

Aniq dalil — [`verify_guided_rezka` · raw_material_split.rs:692](../../../src/db/tests/raw_material_split.rs#L692).

#### CR-GUIDED-004

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. Katta apparatga biriktirilgan ijrochi o‘zgarmagan. Keyingi bosqich kichik.

**When** tayyorlov_ishchisi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#guided).

Aniq dalil — [`verify_guided_rezka` · raw_material_split.rs:690](../../../src/db/tests/raw_material_split.rs#L690).

#### CR-GUIDED-005

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q15](../open-questions/README.md#q15)

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. T1 I1 apparatini katta kesimdan kichikka o‘tkazdi. Paused bichim yo‘q.

**When** tayyorlov_ishchisi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** Biznes qarori ochiq (Q15). Tekshiriladigan kod natijasi — Amaldagi apparat va retained master hal qiladi. Kichik kesim shartlari mos bo‘lsa mumkin. Kunlikda eski katta kesim qanday qolishini alohida tekshirish zarur. Bir necha kadr qolgan bola kichik apparatga o‘tadi. Oxirgi kesimdan so‘ng eligible rulon ishlab chiqarishga beriladi.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Ochiq qaror Q15. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#guided).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:52](../../../src/db/tests/raw_material_split.rs#L52) · [`test · independent role, home, admin kind and fail closed route` · raw_material_split_test.dart:686](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L686). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-GUIDED-006

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. I2 ning jamoa masteri boshqa. Bir xil ombor bo‘lsa ham original preparation_owner_ref farq qiladi.

**When** tayyorlov_ishchisi#2 tavsiya qilingan bosqichda split yuboradi.

**Then** Master tengligi shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#guided).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:612](../../../src/db/tests/raw_material_split.rs#L612).

#### CR-GUIDED-007

**tayyorlov_ishchisi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. Guided rulon. H omborga ruxsatli.

**When** homashyo_rezkachi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** H scope da guided cut ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#guided).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:689](../../../src/db/tests/raw_material_split.rs#L689).

#### CR-GUIDED-008

**tayyorlov_masteri#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 dan kelgan keng rulonning kadr tartibi ma’lum. Guided rulon. H omborga ruxsatli.

**When** homashyo_rezkachi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** H scope da guided cut ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#guided).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:689](../../../src/db/tests/raw_material_split.rs#L689).

#### CR-GUIDED-009

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 dan kelgan keng rulonning kadr tartibi ma’lum. Eski 2–100 kadrli variantsiz bichim va to‘g‘ri revision.

**When** tayyorlov_masteri#1 eski rulonga sxemani tasdiqlaydi.

**Then** Eski manba uchun kadr tartibi tasdiqlanadi. Split hali yo‘q. Bir necha kadr qolgan bola kichik apparatga o‘tadi. Oxirgi kesimdan so‘ng eligible rulon ishlab chiqarishga beriladi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#guided).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:585](../../../src/db/tests/raw_material_split.rs#L585).

#### CR-GUIDED-010

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · COVERED

**Given** tayyorlov_masteri#1 dan kelgan keng rulonning kadr tartibi ma’lum. Boshqa master eski rulonni tanladi.

**When** tayyorlov_masteri#2 legacy sxemani tasdiqlaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#guided).

Aniq dalil — [`verify_guided_rezka` · raw_material_split.rs:582](../../../src/db/tests/raw_material_split.rs#L582).

#### CR-GUIDED-011

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 dan kelgan keng rulonning kadr tartibi ma’lum. guided_apparatus_id tavsiyaga mos emas.

**When** tayyorlov_ishchisi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** 409, qayta skan kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#guided).

Aniq dalil — [`verify_guided_rezka` · raw_material_split.rs:619](../../../src/db/tests/raw_material_split.rs#L619).

#### CR-GUIDED-012

**tayyorlov_ishchisi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. Katta bosqichdan chiqqan ko‘p kadrli bola, requires_rezka=true.

**When** admin#1 bolani orderga biriktiradi.

**Then** Tayyor rulon sifatida ishlatilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#guided).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:667](../../../src/db/tests/raw_material_split.rs#L667).

#### CR-GUIDED-013

**tayyorlov_ishchisi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. Katta bosqichdan chiqqan ko‘p kadrli bola, requires_rezka=true.

**When** material_taminotchi#1 bolani orderga biriktiradi.

**Then** Tayyor rulon sifatida ishlatilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#guided).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:667](../../../src/db/tests/raw_material_split.rs#L667).

#### CR-GUIDED-014

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q44](../open-questions/README.md#q44)

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. Kichik apparat ishchisi I2 tugatgan, bolada qayta kesish yo‘q.

**When** tayyorlov_ishchisi#1 tavsiya qilingan bosqichda split yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Layout tugagan, qayta split o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Ochiq qaror Q44. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#guided).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:692](../../../src/db/tests/raw_material_split.rs#L692). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-GUIDED-015

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q44](../open-questions/README.md#q44)

**Given** tayyorlov_ishchisi#1 dan kelgan keng rulonning kadr tartibi ma’lum. I reja bo‘yicha ishlayapti, T buyurtma uchun mas’ul.

**When** T1 I1 nomidan guided split yuboradi.

**Then** Biznes qarori ochiq (Q44). Tekshiriladigan kod natijasi — Reja tuzuvchi I loginisiz ishchi qirqimini bajarolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-split/source` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Ochiq qaror Q44. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#guided).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:52](../../../src/db/tests/raw_material_split.rs#L52) · [`test · independent role, home, admin kind and fail closed route` · raw_material_split_test.dart:686](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L686). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## DIFF

### Qirqim vaznidagi tafovut va sabab

**Flutter va state** · [`rawSplitReportIssue` · mobile_api_raw_material_split.dart:40](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L40) · [`rawSplitSource` · mobile_api_raw_material_split.dart:119](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L119) · [`_sourceLookup` · raw_material_split_screen.dart:158](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L158) · [`rawSplitReportIssue` · mobile_api_raw_material_split.dart:65](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L65) · [`rawSplitSave` · mobile_api_raw_material_split.dart:153](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L153)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/raw-material-split/issues` · `POST /v1/mobile/raw-material-split/split` · `GET /v1/mobile/raw-material-split/snapshot` · `GET /v1/mobile/raw-material-split/source`

**Router** · [`routes` · core.rs:23](../../../src/http/router/mobile/core.rs#L23) · [`routes` · core.rs:21](../../../src/http/router/mobile/core.rs#L21) · [`routes` · core.rs:19](../../../src/http/router/mobile/core.rs#L19) · [`routes` · core.rs:20](../../../src/http/router/mobile/core.rs#L20)

**Ruxsat** · H va raw_material.split. O‘ziga biriktirilgan guruh bo‘lmagan ombor, available va SPLITTABLE, revision va o‘lchovlar mos.  Issues faqat H, I uchun router ham yopiq.

**ERP, domen va saqlash** · [`authorize` · raw_material_split.rs:20](../../../src/http/handlers/raw_material_split.rs#L20) · [`split` · postgres_raw_material_split.rs:278](../../../src/db/postgres_raw_material_split.rs#L278) · [`split` · postgres_raw_material_split.rs:334](../../../src/db/postgres_raw_material_split.rs#L334) · [`allows_preparation_cutting` · brigader.rs:54](../../../src/http/router/mobile/brigader.rs#L54) · [`report_issue` · postgres_raw_material_split.rs:605](../../../src/db/postgres_raw_material_split.rs#L605) · [`report_issue` · raw_material_split.rs:131](../../../src/http/handlers/raw_material_split.rs#L131) · [`validate_recorded_issue` · raw_material_split.rs:100](../../../src/core/raw_material_split.rs#L100) · [`validate` · raw_material_split.rs:286](../../../src/core/raw_material_split.rs#L286) · [`source` · raw_material_split.rs:76](../../../src/http/handlers/raw_material_split.rs#L76) · [`split` · postgres_raw_material_split.rs:314](../../../src/db/postgres_raw_material_split.rs#L314) · [`report_issue` · postgres_raw_material_split.rs:601](../../../src/db/postgres_raw_material_split.rs#L601) · [`from` · postgres_raw_material_split.rs:23](../../../src/db/postgres_raw_material_split.rs#L23) · [`load` · postgres_raw_material_split.rs:79](../../../src/db/postgres_raw_material_split.rs#L79) · [`read_source` · postgres_raw_material_split.rs:246](../../../src/db/postgres_raw_material_split.rs#L246)

**Yaqin testlar** · [`raw_material_split_recorded_issue_requires_unchanged_measurements` · raw_material_split_tests.rs:3](../../../src/core/raw_material_split_tests.rs#L3) · [`raw_material_split_issues_record_exact_discrepancy_without_accepting_split` · raw_material_split_tests.rs:34](../../../src/core/raw_material_split_tests.rs#L34) · [`test · issue retry survives lost or invalid response and stays separate from stock` · raw_material_split_test.dart:189](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L189) · [`test · issue completion preserves exact net, measured waste and signed discrepancy` · raw_material_split_test.dart:231](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L231) · [`test · saved issue permits measured stock and printing; edited measurements need a new report` · raw_material_split_test.dart:311](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L311) · [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:52](../../../src/db/tests/raw_material_split.rs#L52) · [`test · independent role, home, admin kind and fail closed route` · raw_material_split_test.dart:686](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L686) · [`test · roll lookup shows preparation notes and keeps measured weights` · raw_material_split_test.dart:1559](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1559)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-DIFF-001](../operations/07-rulon-kesish.md#cr-diff-001) | H1 → H1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-DIFF-002](../operations/07-rulon-kesish.md#cr-diff-002) | H1 → H1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-DIFF-003](../operations/07-rulon-kesish.md#cr-diff-003) | H1 → H2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DIFF-004](../operations/07-rulon-kesish.md#cr-diff-004) | H1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DIFF-005](../operations/07-rulon-kesish.md#cr-diff-005) | I1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DIFF-006](../operations/07-rulon-kesish.md#cr-diff-006) | I1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DIFF-007](../operations/07-rulon-kesish.md#cr-diff-007) | H1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DIFF-008](../operations/07-rulon-kesish.md#cr-diff-008) | T1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DIFF-009](../operations/07-rulon-kesish.md#cr-diff-009) | I1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-DIFF-001

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · COVERED

**Given** homashyo_rezkachi#1 manba bilan natija kg teng emasligini aniqlagan. 100 kg, bolalar 98, kiritilgan chiqindi 1, tafovut 1.

**When** homashyo_rezkachi#1 tafovutni sabab bilan qayd etadi.

**Then** Takroriy so‘rovda bitta issue. Issue va aniq o‘lchovlar yoziladi. Parent, stock va split chiqishi o‘zgarmaydi. H shu issue_id va aynan bir xil o‘lchovlar bilan splitga qaytadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-split/issues`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#diff).

Aniq dalil — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:181](../../../src/db/tests/raw_material_split.rs#L181).

#### CR-DIFF-002

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · COVERED

**Given** homashyo_rezkachi#1 manba bilan natija kg teng emasligini aniqlagan. O‘z issue si, command mos.

**When** homashyo_rezkachi#1 issue bilan split qiladi.

**Then** Farq, izoh va issue_id natijada. Parent consumed, bolalar stock ga yoziladi. Tafovut yo‘qolmaydi. H shu issue_id va aynan bir xil o‘lchovlar bilan splitga qaytadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-split/issues` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#diff).

Aniq dalil — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:473](../../../src/db/tests/raw_material_split.rs#L473).

#### CR-DIFF-003

**homashyo_rezkachi#1 → homashyo_rezkachi#2** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 manba bilan natija kg teng emasligini aniqlagan. H2 boshqa xodimning issue_id sini olgan.

**When** homashyo_rezkachi#2 H1 issue si bilan split qiladi.

**Then** owner_ref to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/issues` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#diff).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:448](../../../src/db/tests/raw_material_split.rs#L448).

#### CR-DIFF-004

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 manba bilan natija kg teng emasligini aniqlagan. O‘z issue si, ammo o‘lchovlar o‘zgargan.

**When** homashyo_rezkachi#1 yangi o‘lchov bilan eski issue ni qo‘llaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/issues` · `POST /v1/mobile/raw-material-split/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#diff).

Yaqin test — [`raw_material_split_recorded_issue_requires_unchanged_measurements` · raw_material_split_tests.rs:3](../../../src/core/raw_material_split_tests.rs#L3).

#### CR-DIFF-005

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 manba bilan natija kg teng emasligini aniqlagan. I loginida issues yo‘li yo‘q.

**When** tayyorlov_ishchisi#1 tafovutni sabab bilan qayd etadi.

**Then** Guided cut da issue_id ham o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#diff).

Yaqin test — [`preparation_rezka_workers_can_read_save_and_print_guided_cuts` · brigader.rs:208](../../../src/http/router/mobile/brigader.rs#L208).

#### CR-DIFF-006

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 manba bilan natija kg teng emasligini aniqlagan. I loginida issues yo‘li yo‘q.

**When** tayyorlov_ishchisi#2 tafovutni sabab bilan qayd etadi.

**Then** Guided cut da issue_id ham o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#diff).

Yaqin test — [`preparation_rezka_workers_can_read_save_and_print_guided_cuts` · brigader.rs:208](../../../src/http/router/mobile/brigader.rs#L208).

#### CR-DIFF-007

**homashyo_rezkachi#1 → tayyorlov_ishchisi#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 manba bilan natija kg teng emasligini aniqlagan. I loginida issues yo‘li yo‘q.

**When** tayyorlov_ishchisi#1 tafovutni sabab bilan qayd etadi.

**Then** Guided cut da issue_id ham o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#diff).

Yaqin test — [`preparation_rezka_workers_can_read_save_and_print_guided_cuts` · brigader.rs:208](../../../src/http/router/mobile/brigader.rs#L208).

#### CR-DIFF-008

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 manba bilan natija kg teng emasligini aniqlagan. I loginida issues yo‘li yo‘q.

**When** tayyorlov_ishchisi#1 tafovutni sabab bilan qayd etadi.

**Then** Guided cut da issue_id ham o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#diff).

Yaqin test — [`preparation_rezka_workers_can_read_save_and_print_guided_cuts` · brigader.rs:208](../../../src/http/router/mobile/brigader.rs#L208).

#### CR-DIFF-009

**tayyorlov_ishchisi#1 → homashyo_rezkachi#1** · P0 · NOT_COVERED

**Given** tayyorlov_ishchisi#1 manba bilan natija kg teng emasligini aniqlagan. I1 uchun katta yoki kichik tayyorlov bichimi, H1 da faqat mustaqil qirqim bor.

**When** H1 tayyorlovning guided bosqichidagi farqni I1 o‘rniga yozmoqchi.

**Then** Mustaqil qirqim vakolati tayyorlov jamoasi nomidan operatsiya bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#diff).

Yaqin test — [`raw_material_split_recorded_issue_requires_unchanged_measurements` · raw_material_split_tests.rs:3](../../../src/core/raw_material_split_tests.rs#L3) · [`raw_material_split_issues_record_exact_discrepancy_without_accepting_split` · raw_material_split_tests.rs:34](../../../src/core/raw_material_split_tests.rs#L34). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## SPLITQR

### Bo‘lingan rulon yorlig‘ini tiklash

**Flutter va state** · [`rawSplitPrint` · mobile_api_raw_material_split.dart:183](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L183) · [`rawSplitSource` · mobile_api_raw_material_split.dart:119](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L119) · [`_sourceLookup` · raw_material_split_screen.dart:158](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L158) · [`rawSplitPrint` · mobile_api_raw_material_split.dart:193](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L193)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/raw-material-split/print` · `GET /v1/mobile/raw-material-split/snapshot` · `GET /v1/mobile/raw-material-split/source`

**Router** · [`routes` · core.rs:22](../../../src/http/router/mobile/core.rs#L22) · [`routes` · core.rs:19](../../../src/http/router/mobile/core.rs#L19) · [`routes` · core.rs:20](../../../src/http/router/mobile/core.rs#L20)

**Ruxsat** · H yoki faol I va aynan bir xil (owner_role, owner_ref, split_id), outputs ichidagi barcode.

**ERP, domen va saqlash** · [`authorize` · raw_material_split.rs:20](../../../src/http/handlers/raw_material_split.rs#L20) · [`split` · postgres_raw_material_split.rs:278](../../../src/db/postgres_raw_material_split.rs#L278) · [`split` · postgres_raw_material_split.rs:334](../../../src/db/postgres_raw_material_split.rs#L334) · [`allows_preparation_cutting` · brigader.rs:54](../../../src/http/router/mobile/brigader.rs#L54) · [`saved` · postgres_raw_material_split.rs:266](../../../src/db/postgres_raw_material_split.rs#L266) · [`report_issue` · raw_material_split.rs:145](../../../src/http/handlers/raw_material_split.rs#L145) · [`saved_print_request` · raw_material_split.rs:186](../../../src/http/handlers/raw_material_split.rs#L186) · [`source` · raw_material_split.rs:76](../../../src/http/handlers/raw_material_split.rs#L76) · [`from` · postgres_raw_material_split.rs:23](../../../src/db/postgres_raw_material_split.rs#L23) · [`load` · postgres_raw_material_split.rs:79](../../../src/db/postgres_raw_material_split.rs#L79) · [`read_source` · postgres_raw_material_split.rs:246](../../../src/db/postgres_raw_material_split.rs#L246)

**Yaqin testlar** · [`raw_material_split_reprint_uses_saved_child_name_gross_and_core` · raw_material_split.rs:238](../../../src/http/handlers/raw_material_split.rs#L238) · [`test · split labels replace source dimensions and preserve measured weights` · raw_material_split_test.dart:733](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L733) · [`test · printer failure and reprint do not submit stock again` · raw_material_split_test.dart:1003](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1003) · [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:52](../../../src/db/tests/raw_material_split.rs#L52) · [`test · independent role, home, admin kind and fail closed route` · raw_material_split_test.dart:686](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L686) · [`test · roll lookup shows preparation notes and keeps measured weights` · raw_material_split_test.dart:1559](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L1559)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-SPLITQR-001](../operations/07-rulon-kesish.md#cr-splitqr-001) | H1 → H1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLITQR-002](../operations/07-rulon-kesish.md#cr-splitqr-002) | I1 → I1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLITQR-003](../operations/07-rulon-kesish.md#cr-splitqr-003) | H1 → H2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-SPLITQR-004](../operations/07-rulon-kesish.md#cr-splitqr-004) | I1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLITQR-005](../operations/07-rulon-kesish.md#cr-splitqr-005) | I1 → I2 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLITQR-006](../operations/07-rulon-kesish.md#cr-splitqr-006) | I1 → H1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-SPLITQR-007](../operations/07-rulon-kesish.md#cr-splitqr-007) | H1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLITQR-008](../operations/07-rulon-kesish.md#cr-splitqr-008) | I1 → T1 → I1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-SPLITQR-001

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P1 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 ning muvaffaqiyatli split yozuvi bor. Bola keyinchalik boshqa kesimga ketgan.

**When** homashyo_rezkachi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Original 39 kg saqlanadi. Saqlangan o‘lchovlardan chop. Joriy stockdan qayta hisoblanmaydi. Kirim va split takrorlanmaydi. Qurilma javobi noaniq bo‘lsa ayni bola kodi bilan qayta chop.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-split/print`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#splitqr).

Yaqin test — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:348](../../../src/db/tests/raw_material_split.rs#L348).

#### CR-SPLITQR-002

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 ning muvaffaqiyatli split yozuvi bor. I1 o‘z katta splitini so‘raydi.

**When** tayyorlov_ishchisi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Saqlangan o‘lchovlardan chop. Joriy stockdan qayta hisoblanmaydi. Kirim va split takrorlanmaydi. Qurilma javobi noaniq bo‘lsa ayni bola kodi bilan qayta chop.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-split/print`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#splitqr).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:623](../../../src/db/tests/raw_material_split.rs#L623).

#### CR-SPLITQR-003

**homashyo_rezkachi#1 → homashyo_rezkachi#2** · P1 · COVERED

**Given** homashyo_rezkachi#1 ning muvaffaqiyatli split yozuvi bor. Boshqa ref.

**When** homashyo_rezkachi#2 saved orqali bola yorlig‘ini so‘raydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#splitqr).

Aniq dalil — [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:293](../../../src/db/tests/raw_material_split.rs#L293).

#### CR-SPLITQR-004

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 ning muvaffaqiyatli split yozuvi bor. So‘ralgan split boshqa kesim ishchisiniki.

**When** tayyorlov_ishchisi#2 saved orqali bola yorlig‘ini so‘raydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#splitqr).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:696](../../../src/db/tests/raw_material_split.rs#L696).

#### CR-SPLITQR-005

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2 → tayyorlov_ishchisi#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 ning muvaffaqiyatli split yozuvi bor. So‘ralgan split boshqa kesim ishchisiniki.

**When** tayyorlov_ishchisi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#splitqr).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:696](../../../src/db/tests/raw_material_split.rs#L696).

#### CR-SPLITQR-006

**tayyorlov_ishchisi#1 → homashyo_rezkachi#1** · P1 · COVERED

**Given** tayyorlov_ishchisi#1 ning muvaffaqiyatli split yozuvi bor. Ref bir xil qiymat, rol farqli.

**When** homashyo_rezkachi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#splitqr).

Aniq dalil — [`verify_guided_rezka` · raw_material_split.rs:626](../../../src/db/tests/raw_material_split.rs#L626).

#### CR-SPLITQR-007

**homashyo_rezkachi#1 → tayyorlov_ishchisi#1** · P1 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 ning muvaffaqiyatli split yozuvi bor. Ref bir xil bo‘lsa ham role farq qiladi.

**When** tayyorlov_ishchisi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-split/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#splitqr).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:626](../../../src/db/tests/raw_material_split.rs#L626).

#### CR-SPLITQR-008

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q17](../open-questions/README.md#q17)

**Given** tayyorlov_ishchisi#1 ning muvaffaqiyatli split yozuvi bor. T I ni boshqa apparatga o‘tkazdi. I faol va o‘z saved id sini biladi.

**When** tayyorlov_ishchisi#1 saved orqali bola yorlig‘ini so‘raydi.

**Then** Biznes qarori ochiq (Q17). Tekshiriladigan kod natijasi — Saved yo‘li joriy jamoa, apparat va omborni qayta yuklamaydi. Saqlangan o‘lchovlardan chop. Joriy stockdan qayta hisoblanmaydi. Kirim va split takrorlanmaydi. Qurilma javobi noaniq bo‘lsa ayni bola kodi bilan qayta chop.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-split/print`

**Talab asosi** · Ochiq qaror Q17. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#splitqr).

Yaqin test — [`raw_material_split_reprint_uses_saved_child_name_gross_and_core` · raw_material_split.rs:238](../../../src/http/handlers/raw_material_split.rs#L238) · [`test · split labels replace source dimensions and preserve measured weights` · raw_material_split_test.dart:733](../../../../accord_mobile_v2/test/raw_material_split_test.dart#L733). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## REPACK

### Eski Rezka Repack va printer tasdig‘i

**Flutter va state** · [`rezkaSplit` · mobile_api_rezka.dart:31](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L31) · [`_submit` · rezka_split_screen__RezkaSplitScreenState_methods_01.dart:397](../../../../accord_mobile_v2/lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart#L397) · [`rezkaSource` · mobile_api_rezka.dart:8](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L8) · [`rezkaSplitClientPrintPrepare` · mobile_api_rezka.dart:38](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L38) · [`rezkaSplitClientPrintConfirm` · mobile_api_rezka.dart:47](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L47)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/rezka/source` · `POST /v1/mobile/rezka/split` · `POST /v1/mobile/rezka/split/client-print/prepare` · `POST /v1/mobile/rezka/split/client-print/confirm`

**Router** · [`routes` · core.rs:363](../../../src/http/router/mobile/core.rs#L363) · [`routes` · core.rs:364](../../../src/http/router/mobile/core.rs#L364) · [`routes` · core.rs:366](../../../src/http/router/mobile/core.rs#L366) · [`routes` · core.rs:370](../../../src/http/router/mobile/core.rs#L370)

**Ruxsat** · rezka.split.manage odatda D ga tegishli. G va R yo‘llarida ham router alohida. Oddiy AppState da with_repack_store ulanmaydi. Sinovdagi ijobiy yo‘l FakeRezkaRepackStore bilan cheklangan.

**ERP, domen va saqlash** · [`authz_catalog` · authz_catalog.rs:340](../../../src/core/authz_catalog.rs#L340) · [`allows` · rezka_master.rs:51](../../../src/http/router/mobile/rezka_master.rs#L51) · [`ensure_rezka_access` · rezka.rs:118](../../../src/http/handlers/rezka.rs#L118) · [`rezka_error` · rezka.rs:216](../../../src/http/handlers/rezka.rs#L216) · [`new` · service.rs:35](../../../src/core/rezka/service.rs#L35) · [`from_request` · normalize.rs:17](../../../src/core/rezka/service/normalize.rs#L17) · [`confirm_client_split` · flow.rs:19](../../../src/core/rezka/service/flow.rs#L19) · [`split` · flow.rs:58](../../../src/core/rezka/service/flow.rs#L58) · [`build_rezka_service` · build_admin_service.rs:29](../../../src/app_parts/build_admin_service.rs#L29) · [`repack_store` · service.rs:46](../../../src/core/rezka/service.rs#L46) · [`rezka_error` · rezka.rs:219](../../../src/http/handlers/rezka.rs#L219)

**Yaqin testlar** · [`split_keeps_scrap_in_repack_without_printing_qr` · service_tests.rs:83](../../../src/core/rezka/service_tests.rs#L83) · [`client_split_commits_only_after_prepared_epcs_are_confirmed` · service_tests.rs:244](../../../src/core/rezka/service_tests.rs#L244) · [`client_split_rejects_duplicate_prepared_epcs` · service_tests.rs:284](../../../src/core/rezka/service_tests.rs#L284) · [`app_state_routes_gscale_receipts_to_postgres_when_database_url_is_configured` · app_tests.rs:221](../../../src/app_tests.rs#L221) · [`rezka_split_creates_repack_and_prints_output_qrs` · rezka_route_tests.rs:47](../../../src/http/rezka_route_tests.rs#L47) · [`app_state_routes_gscale_receipts_to_postgres_when_database_url_is_configured` · app_tests.rs:236](../../../src/app_tests.rs#L236) · [`rezka_split_creates_repack_and_prints_output_qrs` · rezka_route_tests.rs:51](../../../src/http/rezka_route_tests.rs#L51)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · source barcode, ajralgan rulonlar, vazn, qoldiq, yorliq va chop qaydi.

**Chegara** · Bu legacy port orqali Repack. Oddiy konfiguratsiyada port ulanmaydi. H va I ning raw-material-split yo‘llari boshqa.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REPACK-001](../operations/07-rulon-kesish.md#cr-repack-001) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-REPACK-002](../operations/07-rulon-kesish.md#cr-repack-002) | D1 → D2 | UNKNOWN | UNKNOWN | UNKNOWN | UNKNOWN | UNKNOWN |
| [CR-REPACK-003](../operations/07-rulon-kesish.md#cr-repack-003) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPACK-004](../operations/07-rulon-kesish.md#cr-repack-004) | D1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPACK-005](../operations/07-rulon-kesish.md#cr-repack-005) | D1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPACK-006](../operations/07-rulon-kesish.md#cr-repack-006) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPACK-007](../operations/07-rulon-kesish.md#cr-repack-007) | D1 → D1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-REPACK-001

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 Repack manbasini tanlagan. Sinov portida 600 m → 400 va 200 m.

**When** admin#1 Repack split yuboradi.

**Then** Ikki etiketka va bitta submit. Draft, yangi EPC lar, chop va submit. Bu yo‘lda stock entry port ishlaydi. Qaytgan entry va har bir EPC holatini tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/rezka/split`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#repack).

Aniq dalil — [`rezka_split_creates_repack_and_prints_output_qrs` · rezka_route_tests.rs:98](../../../src/http/rezka_route_tests.rs#L98). Faqat FakeRezkaRepackStore o‘rnatilgan fixture. [Bajarildi · E05](../test-coverage/runs.md).

#### CR-REPACK-002

**admin#1 → admin#2** · P1 · UNKNOWN · [Q17](../open-questions/README.md#q17)

**Given** admin#1 Repack manbasini tanlagan. Boshqa admin tayyorlangan client-print ni davom ettirmoqchi.

**When** admin#2 client-print/confirm yuboradi.

**Then** Biznes qarori ochiq (Q17). Tekshiriladigan kod natijasi — Tasdiqdagi egani port darajasida ham tekshirish kerak. Natija isbotlanmagan. Oldin va keyin obyekt, tarix va boshqa profil ko‘rinishini solishtirish kerak. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** UNKNOWN.

**So‘rov** · `POST /v1/mobile/rezka/split/client-print/confirm`

**Talab asosi** · Ochiq qaror Q17. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#repack).

Yaqin test — [`split_keeps_scrap_in_repack_without_printing_qr` · service_tests.rs:83](../../../src/core/rezka/service_tests.rs#L83) · [`client_split_commits_only_after_prepared_epcs_are_confirmed` · service_tests.rs:244](../../../src/core/rezka/service_tests.rs#L244).

#### CR-REPACK-003

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 Repack manbasini tanlagan. Standart vakolatlar.

**When** rezka_master#1 Repack split yuboradi.

**Then** Rol nomidagi kesim Repack huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rezka/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#repack).

Yaqin test — [`split_keeps_scrap_in_repack_without_printing_qr` · service_tests.rs:83](../../../src/core/rezka/service_tests.rs#L83) · [`client_split_commits_only_after_prepared_epcs_are_confirmed` · service_tests.rs:244](../../../src/core/rezka/service_tests.rs#L244). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPACK-004

**admin#1 → homashyo_rezkachi#1** · P1 · NOT_COVERED

**Given** admin#1 Repack manbasini tanlagan. Standart vakolatlar.

**When** homashyo_rezkachi#1 Repack split yuboradi.

**Then** Rol nomidagi kesim Repack huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rezka/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#repack).

Yaqin test — [`split_keeps_scrap_in_repack_without_printing_qr` · service_tests.rs:83](../../../src/core/rezka/service_tests.rs#L83) · [`client_split_commits_only_after_prepared_epcs_are_confirmed` · service_tests.rs:244](../../../src/core/rezka/service_tests.rs#L244). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPACK-005

**admin#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED

**Given** admin#1 Repack manbasini tanlagan. Standart vakolatlar.

**When** tayyorlov_ishchisi#1 Repack split yuboradi.

**Then** Rol nomidagi kesim Repack huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rezka/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#repack).

Yaqin test — [`split_keeps_scrap_in_repack_without_printing_qr` · service_tests.rs:83](../../../src/core/rezka/service_tests.rs#L83) · [`client_split_commits_only_after_prepared_epcs_are_confirmed` · service_tests.rs:244](../../../src/core/rezka/service_tests.rs#L244). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPACK-006

**admin#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** admin#1 Repack manbasini tanlagan. Standart vakolatlar.

**When** aparatchi#1 Repack split yuboradi.

**Then** Rol nomidagi kesim Repack huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rezka/split`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#repack).

Yaqin test — [`split_keeps_scrap_in_repack_without_printing_qr` · service_tests.rs:83](../../../src/core/rezka/service_tests.rs#L83) · [`client_split_commits_only_after_prepared_epcs_are_confirmed` · service_tests.rs:244](../../../src/core/rezka/service_tests.rs#L244). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPACK-007

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q17](../open-questions/README.md#q17)

**Given** admin#1 Repack manbasini tanlagan. Oddiy AppState, test porti ulanmagan. Hujjat to‘g‘ri va D ning ruxsati bor.

**When** admin#1 Repack split yuboradi.

**Then** Biznes qarori ochiq (Q17). Tekshiriladigan kod natijasi — build_rezka_service faqat driver va EPC beradi. repack_store bo‘sh. 503 Service Unavailable handlerga qaytadi. Bu 403 emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Ulangan port bo‘lmasa draft, chop va submit yo‘q. HTTP 503 fixture bilan alohida tekshiriladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rezka/split`

**Talab asosi** · Ochiq qaror Q17. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#repack).

Yaqin test — [`app_state_routes_gscale_receipts_to_postgres_when_database_url_is_configured` · app_tests.rs:236](../../../src/app_tests.rs#L236) · [`app_state_never_attaches_legacy_remote_clients` · app_tests.rs:256](../../../src/app_tests.rs#L256).
