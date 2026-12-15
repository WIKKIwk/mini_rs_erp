# Qolip

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Katak, QR va qolipni ishchiga berish](../operations/11-qolip.md#issue) | 16 | 3 | 10 | 3 | 0 | 0 | 3 |
| [Bosma Start va avtomatik qolip tasdig‘i](../operations/11-qolip.md#toolstart) | 22 | 6 | 13 | 3 | 0 | 0 | 6 |
| [Fizik qolipni qaytarish va Resume](../operations/11-qolip.md#toolback) | 24 | 3 | 13 | 8 | 0 | 0 | 3 |
| [Mahsulot, to‘plam va katalog bo‘yicha ko‘chirish](../operations/11-qolip.md#toolset) | 16 | 0 | 15 | 1 | 0 | 0 | 0 |
| [Qolipni qayta ishlash va metraj sikli](../operations/11-qolip.md#rework) | 14 | 4 | 8 | 2 | 0 | 0 | 4 |
| [Qolip paddoni, arxiv va ma’lumot](../operations/11-qolip.md#toolstore) | 14 | 0 | 4 | 10 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## ISSUE

### Katak, QR va qolipni ishchiga berish

**Flutter va state** · [`_issueSelectedQolips` · qolip_home_screen__QolipHomeScreenState_methods_03.dart:45](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_03.dart#L45) · [`submit` · qolip_checkout_return.dart:15](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_checkout_return.dart#L15) · [`qolipIssueCheckout` · mobile_api_qolip_MobileApiQolip_methods_03.dart:11](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L11) · [`qolipUpdateBlock` · mobile_api_qolip_MobileApiQolip_methods_01.dart:99](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L99) · [`qolipMoveLocations` · mobile_api_qolip_MobileApiQolip_methods_04.dart:5](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L5) · [`qolipScanQr` · mobile_api_qolip_MobileApiQolip_methods_04.dart:299](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L299) · [`qolipWorkers` · mobile_api_qolip_MobileApiQolip_methods_02.dart:447](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L447) · [`qolipIssueCheckout` · mobile_api_qolip_MobileApiQolip_methods_03.dart:74](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L74) · [`qolipCheckouts` · mobile_api_qolip_MobileApiQolip_methods_03.dart:124](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L124) · [`qolipBlocksData` · mobile_api_qolip_MobileApiQolip_methods_01.dart:21](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L21) · [`qolipCreateBlock` · mobile_api_qolip_MobileApiQolip_methods_01.dart:83](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L83) · [`qolipLocations` · mobile_api_qolip_MobileApiQolip_methods_02.dart:14](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L14) · [`qolipSaveLocation` · mobile_api_qolip_MobileApiQolip_methods_02.dart:111](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L111) · [`qolipMoveLocation` · mobile_api_qolip_MobileApiQolip_methods_03.dart:411](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L411) · [`qolipMoveLocations` · mobile_api_qolip_MobileApiQolip_methods_04.dart:56](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L56) · [`qolipScanQr` · mobile_api_qolip_MobileApiQolip_methods_04.dart:369](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L369) · [`qolipCellQrLookup` · mobile_api_qolip_MobileApiQolip_methods_04.dart:284](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L284) · [`qolipPrintCellQr` · mobile_api_qolip_MobileApiQolip_methods_04.dart:129](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L129) · [`qolipPrintCodeQr` · mobile_api_qolip_MobileApiQolip_methods_04.dart:202](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart#L202)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/qolip/workers` · `GET /v1/mobile/qolip/checkouts` · `POST /v1/mobile/qolip/checkouts` · `GET /v1/mobile/qolip/blocks` · `POST /v1/mobile/qolip/blocks` · `PUT /v1/mobile/qolip/blocks` · `DELETE /v1/mobile/qolip/blocks` · `GET /v1/mobile/qolip/locations` · `POST /v1/mobile/qolip/locations` · `POST /v1/mobile/qolip/locations/move` · `POST /v1/mobile/qolip/locations/move-batch` · `GET /v1/mobile/qolip/scan` · `GET /v1/mobile/qolip/cell-qr` · `POST /v1/mobile/qolip/cell-qr/print` · `POST /v1/mobile/qolip/code-qr/print`

**Router** · [`routes` · core.rs:353](../../../src/http/router/mobile/core.rs#L353) · [`routes` · core.rs:354](../../../src/http/router/mobile/core.rs#L354) · [`routes` · core.rs:284](../../../src/http/router/mobile/core.rs#L284) · [`routes` · core.rs:343](../../../src/http/router/mobile/core.rs#L343) · [`routes` · core.rs:344](../../../src/http/router/mobile/core.rs#L344) · [`routes` · core.rs:346](../../../src/http/router/mobile/core.rs#L346) · [`routes` · core.rs:349](../../../src/http/router/mobile/core.rs#L349) · [`routes` · core.rs:350](../../../src/http/router/mobile/core.rs#L350) · [`routes` · core.rs:351](../../../src/http/router/mobile/core.rs#L351) · [`routes` · core.rs:352](../../../src/http/router/mobile/core.rs#L352)

**Ruxsat** · Q uchun qolip.manage va amaldagi blok/ombor. D admin workspace. G umumiy /qolip ichida GET/HEAD bilan cheklangan.  Ishchi va real location identifikatori, qoldiq va joriy foydalanish tekshiriladi.

**ERP, domen va saqlash** · [`ensure_qolip_access` · support.rs:271](../../../src/http/handlers/qolip/support.rs#L271) · [`accessible_qolip_block` · support.rs:13](../../../src/http/handlers/qolip/support.rs#L13) · [`ensure_qolip_owner_access` · support.rs:71](../../../src/http/handlers/qolip/support.rs#L71) · [`allows` · brigader.rs:157](../../../src/http/router/mobile/brigader.rs#L157) · [`save_checkout_tx` · checkouts.rs:67](../../../src/db/postgres_qolip/checkouts.rs#L67) · [`save_checkout_tx` · checkouts.rs:164](../../../src/db/postgres_qolip/checkouts.rs#L164) · [`checkouts` · part_02.rs:10](../../../src/http/handlers/qolip_parts/part_02.rs#L10) · [`normalize_checkout` · normalize.rs:235](../../../src/core/qolip/normalize.rs#L235) · [`issue_checkout` · part_02.rs:94](../../../src/core/qolip/service_impl_parts/part_02.rs#L94) · [`blocks` · part_01.rs:2](../../../src/http/handlers/qolip_parts/part_01.rs#L2) · [`ensure_qolip_block_is_empty` · part_01.rs:159](../../../src/http/handlers/qolip_parts/part_01.rs#L159) · [`location_move` · part_02.rs:187](../../../src/http/handlers/qolip_parts/part_02.rs#L187) · [`location_move_batch` · part_02.rs:240](../../../src/http/handlers/qolip_parts/part_02.rs#L240) · [`normalize_location` · normalize.rs:46](../../../src/core/qolip/normalize.rs#L46) · [`normalize_row_letter` · normalize.rs:190](../../../src/core/qolip/normalize.rs#L190) · [`scan` · qolip_print_scan.rs:1](../../../src/http/handlers/qolip_print_scan.rs#L1) · [`cell_qr_print` · qolip_print_scan.rs:126](../../../src/http/handlers/qolip_print_scan.rs#L126) · [`code_qr_print` · qolip_print_scan.rs:195](../../../src/http/handlers/qolip_print_scan.rs#L195) · [`qolip_scan_code_from_qr` · normalize_qr.rs:8](../../../src/core/qolip/normalize_qr.rs#L8) · [`save_checkout_tx` · checkouts.rs:23](../../../src/db/postgres_qolip/checkouts.rs#L23) · [`save_checkout_tx` · checkouts.rs:132](../../../src/db/postgres_qolip/checkouts.rs#L132) · [`move_locations_to_cells` · locations.rs:194](../../../src/db/postgres_qolip/locations.rs#L194) · [`cell_qr` · cell_qr.rs:1](../../../src/db/postgres_qolip/cell_qr.rs#L1)

**Yaqin testlar** · [`qolip_checkout_decrements_location_and_rejects_overdraw` · qolip_checkout.rs:8](../../../src/http/admin_route_tests/qolip_checkout.rs#L8) · [`qolip_checkout_uses_authorized_location_snapshot` · qolip_checkout.rs:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834) · [`checkouts_without_block_are_limited_to_assigned_blocks` · service_tests.rs:454](../../../src/core/qolip/service_tests.rs#L454) · [`test · qolipchi issues multiple selected qolips to one worker` · qolip_bulk_issue_flow_test.dart:55](../../../../accord_mobile_v2/test/qolip_bulk_issue_flow_test.dart#L55) · [`normalize_location_requires_numeric_size_and_column_range` · normalize_inline_tests.rs:20](../../../src/core/qolip/normalize_inline_tests.rs#L20) · [`qolip_block_rename_preserves_existing_locations` · qolip_blocks.rs:7](../../../src/http/admin_route_tests/qolip_blocks.rs#L7) · [`qolip_move_changes_only_the_location_across_existing_blocks` · qolip_return_move.rs:125](../../../src/http/admin_route_tests/qolip_return_move.rs#L125) · [`qolip_batch_move_moves_all_selected_locations_to_one_cell_atomically` · qolip_return_move.rs:308](../../../src/http/admin_route_tests/qolip_return_move.rs#L308) · [`qolip_cell_qr_print_reuses_same_payload_for_same_cell` · qolip_cell_qr.rs:8](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L8) · [`qolip_cell_qr_lookup_forbidden_block_does_not_create_qr_row` · qolip_cell_qr.rs:99](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L99) · [`qolip_code_qr_print_scan_and_validate_preserve_slash_code` · qolip_cell_qr.rs:120](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L120) · [`qolip_scan_distinguishes_cell_and_qolip_with_location` · qolip_cell_qr.rs:240](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L240) · [`test · universal qolip scan resolves both qolip location and cell` · qolip_cell_qr_flow_test.dart:133](../../../../accord_mobile_v2/test/qolip_cell_qr_flow_test.dart#L133)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-ISSUE-001](../operations/11-qolip.md#cr-issue-001) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ISSUE-002](../operations/11-qolip.md#cr-issue-002) | D1 → D1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-ISSUE-003](../operations/11-qolip.md#cr-issue-003) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-004](../operations/11-qolip.md#cr-issue-004) | Q1 → Q1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-005](../operations/11-qolip.md#cr-issue-005) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-006](../operations/11-qolip.md#cr-issue-006) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-007](../operations/11-qolip.md#cr-issue-007) | Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-008](../operations/11-qolip.md#cr-issue-008) | A1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-009](../operations/11-qolip.md#cr-issue-009) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-010](../operations/11-qolip.md#cr-issue-010) | Q1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-011](../operations/11-qolip.md#cr-issue-011) | D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-012](../operations/11-qolip.md#cr-issue-012) | Q1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ISSUE-013](../operations/11-qolip.md#cr-issue-013) | Q1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ISSUE-014](../operations/11-qolip.md#cr-issue-014) | Q1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ISSUE-015](../operations/11-qolip.md#cr-issue-015) | Q1 → Q2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ISSUE-016](../operations/11-qolip.md#cr-issue-016) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |

#### CR-ISSUE-001

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 fizik qolip va katak jarayoniga kirgan. Checkout dan so‘ng 3 dona qoldi.

**When** admin#1 worker_id bilan checkout yaratadi.

**Then** Egasi ishchi. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#issue).

Aniq dalil — [`qolip_checkout_decrements_location_and_rejects_overdraw` · qolip_checkout.rs:95](../../../src/http/admin_route_tests/qolip_checkout.rs#L95). [Bajarildi · E09](../test-coverage/runs.md).

#### CR-ISSUE-002

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 fizik qolip va katak jarayoniga kirgan. Qoldiq 3, qo‘shimcha 4 talab qilindi.

**When** admin#1 worker_id bilan checkout yaratadi.

**Then** insufficient_stock. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#issue).

Aniq dalil — [`qolip_checkout_decrements_location_and_rejects_overdraw` · qolip_checkout.rs:108](../../../src/http/admin_route_tests/qolip_checkout.rs#L108). [Bajarildi · E09](../test-coverage/runs.md).

#### CR-ISSUE-003

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** admin#2 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_uses_authorized_location_snapshot` · qolip_checkout.rs:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834).

#### CR-ISSUE-004

**qolipchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** qolipchi#1 worker_id bilan checkout yaratadi.

**Then** Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_uses_authorized_location_snapshot` · qolip_checkout.rs:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834).

#### CR-ISSUE-005

**qolipchi#1 → qolipchi#2** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** qolipchi#2 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_uses_authorized_location_snapshot` · qolip_checkout.rs:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834).

#### CR-ISSUE-006

**admin#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** qolipchi#1 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_uses_authorized_location_snapshot` · qolip_checkout.rs:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834).

#### CR-ISSUE-007

**qolipchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. Boshqa lokatsiya yoki checkoutdan so‘ng dolzarb miqdor va ruxsat qayta tekshiriladi.

**When** admin#1 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Avvalgi snapshot o‘zgargan bo‘lsa identity mismatch. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_uses_authorized_location_snapshot` · qolip_checkout.rs:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834).

#### CR-ISSUE-008

**aparatchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** aparatchi#1 fizik qolip va katak jarayoniga kirgan. A tanlangan ishchi. Vosita bo‘sh, joriy warehouse mos.

**When** qolipchi#1 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Kimga berilishi va kim berishi alohida. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_decrements_location_and_rejects_overdraw` · qolip_checkout.rs:8](../../../src/http/admin_route_tests/qolip_checkout.rs#L8).

#### CR-ISSUE-009

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** aparatchi#1 fizik qolip va katak jarayoniga kirgan. A tanlangan ishchi. Vosita bo‘sh, joriy warehouse mos.

**When** admin#1 worker_id bilan checkout yaratadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Kimga berilishi va kim berishi alohida. Checkout open. issued_to_ref tanlangan ishchi, issued_by amaldagi profil. Katakdan real miqdor kamayadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_decrements_location_and_rejects_overdraw` · qolip_checkout.rs:8](../../../src/http/admin_route_tests/qolip_checkout.rs#L8).

#### CR-ISSUE-010

**qolipchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. A1 ga berilgan checkout shu mahsulot uchun.

**When** aparatchi#1 checkout bilan order boshlashga tayyorlikni tekshiradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Ikkinchi marta katakdan chiqarish talab qilinmaydi. Eski open checkout tan olinadi. Asl issued_by saqlanadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`order_start_accepts_existing_checkout_for_same_worker` · service_tests.rs:356](../../../src/core/qolip/service_tests.rs#L356).

#### CR-ISSUE-011

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 fizik qolip va katak jarayoniga kirgan. A1 ga berilgan checkout shu mahsulot uchun.

**When** aparatchi#1 checkout bilan order boshlashga tayyorlikni tekshiradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Ikkinchi marta katakdan chiqarish talab qilinmaydi. Eski open checkout tan olinadi. Asl issued_by saqlanadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`order_start_accepts_existing_checkout_for_same_worker` · service_tests.rs:356](../../../src/core/qolip/service_tests.rs#L356).

#### CR-ISSUE-012

**qolipchi#1 → brigader#1** · P1 · NOT_COVERED

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. To‘g‘ridan-to‘g‘ri checkout POST.

**When** brigader#1 worker_id bilan checkout yaratadi.

**Then** Ko‘rish yoki ishlab chiqarish vakolati berish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_decrements_location_and_rejects_overdraw` · qolip_checkout.rs:8](../../../src/http/admin_route_tests/qolip_checkout.rs#L8) · [`qolip_checkout_uses_authorized_location_snapshot` · qolip_checkout.rs:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ISSUE-013

**qolipchi#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. To‘g‘ridan-to‘g‘ri checkout POST.

**When** aparatchi#1 worker_id bilan checkout yaratadi.

**Then** Ko‘rish yoki ishlab chiqarish vakolati berish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_decrements_location_and_rejects_overdraw` · qolip_checkout.rs:8](../../../src/http/admin_route_tests/qolip_checkout.rs#L8) · [`qolip_checkout_uses_authorized_location_snapshot` · qolip_checkout.rs:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ISSUE-014

**qolipchi#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. To‘g‘ridan-to‘g‘ri checkout POST.

**When** rezka_master#1 worker_id bilan checkout yaratadi.

**Then** Ko‘rish yoki ishlab chiqarish vakolati berish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/checkouts`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_checkout_decrements_location_and_rejects_overdraw` · qolip_checkout.rs:8](../../../src/http/admin_route_tests/qolip_checkout.rs#L8) · [`qolip_checkout_uses_authorized_location_snapshot` · qolip_checkout.rs:834](../../../src/http/admin_route_tests/qolip_checkout.rs#L834). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ISSUE-015

**qolipchi#1 → qolipchi#2** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 fizik qolip va katak jarayoniga kirgan. Begona blok.

**When** qolipchi#2 begona blok uchun cell-qr so‘raydi.

**Then** Q2 ga tayinlanmagan katak QR ini yaratish mumkin emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/qolip/cell-qr`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#issue).

Yaqin test — [`qolip_cell_qr_lookup_forbidden_block_does_not_create_qr_row` · qolip_cell_qr.rs:99](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L99).

#### CR-ISSUE-016

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 fizik qolip va katak jarayoniga kirgan. Bir necha joydan bitta katakka ko‘chirish.

**When** admin#1 tanlangan lokatsiyalarni ko‘chiradi.

**Then** Atomar move-batch. Tabiiy qolip identifikatorlari va miqdor saqlanadi. Hammasi birga yangilanadi. A bosmada shu qolipni tekshiradi. Q qaytarish yoki boshqa katakka ko‘chirishni ko‘radi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/locations/move` · `POST /v1/mobile/qolip/locations/move-batch`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#issue).

Aniq dalil — [`qolip_batch_move_moves_all_selected_locations_to_one_cell_atomically` · qolip_return_move.rs:308](../../../src/http/admin_route_tests/qolip_return_move.rs#L308). [Bajarildi · E09](../test-coverage/runs.md).


## TOOLSTART

### Bosma Start va avtomatik qolip tasdig‘i

**Flutter va state** · [`_loadScanBootstrap` · scan_bootstrap.dart:71](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/scan_bootstrap.dart#L71) · [`_automaticQolipsReady` · automatic_qolips.dart:15](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/automatic_qolips.dart#L15) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminValidateProductionMapQolip` · mobile_api_admin_qolip_orders.dart:278](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_qolip_orders.dart#L278) · [`setQolipAutomaticConfirmationEnabled` · mobile_api_qolip_start_settings.dart:114](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_qolip_start_settings.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:101](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L101) · [`adminOrderScanBootstrap` · mobile_api_admin_order_scan_bootstrap.dart:364](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_scan_bootstrap.dart#L364) · [`qolipStartSettings` · mobile_api_qolip_start_settings.dart:108](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_qolip_start_settings.dart#L108) · [`setQolipAutomaticConfirmationEnabled` · mobile_api_qolip_start_settings.dart:118](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_qolip_start_settings.dart#L118)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap` · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/qolip-start-settings` · `PUT /v1/mobile/admin/production-maps/qolip-start-settings`

**Router** · [`production_routes` · production.rs:214](../../../src/http/router/mobile/admin_route_parts/production.rs#L214) · [`production_routes` · production.rs:130](../../../src/http/router/mobile/admin_route_parts/production.rs#L130) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:3](../../../src/http/router/mobile/admin_route_parts/production.rs#L3)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan. PUT settings uchun AdminAccess va admin workspace. Scan yoki amaldagi policy revision, set fingerprint, physical checkout va rework holati birga tekshiriladi.

**ERP, domen va saqlash** · [`production_map_qolip_validate` · qolip_validation.rs:53](../../../src/http/handlers/admin/production_maps/qolip_validation.rs#L53) · [`validate_reacquired_qolip_checkouts_tx` · session_helpers.rs:98](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L98) · [`reject_qolip_in_use_tx` · session_helpers.rs:138](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L138) · [`production_map_qolip_start_settings` · qolip_start.rs:23](../../../src/http/handlers/admin/production_maps/qolip_start.rs#L23) · [`validate_qolip_set_with_confirmation_tx` · session_helpers.rs:254](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L254) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`production_map_qolip_validate` · qolip_validation.rs:18](../../../src/http/handlers/admin/production_maps/qolip_validation.rs#L18) · [`production_map_queue_action` · queue_actions.rs:144](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L144) · [`required_qolips_for_layout` · service_shared_sets.rs:78](../../../src/core/qolip/service_shared_sets.rs#L78) · [`prepare_qolip_for_order_start` · part_01.rs:359](../../../src/core/qolip/service_impl_parts/part_01.rs#L359) · [`production_map_qolip_start_settings` · qolip_start.rs:10](../../../src/http/handlers/admin/production_maps/qolip_start.rs#L10) · [`automatic_readiness` · qolip_start.rs:75](../../../src/http/handlers/admin/production_maps/qolip_start.rs#L75) · [`resolve_automatic_codes` · qolip_start.rs:282](../../../src/http/handlers/admin/production_maps/qolip_start.rs#L282) · [`production_map_queue_action` · queue_actions.rs:156](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L156) · [`automatic_qolip_set_fingerprint` · qolip_start.rs:49](../../../src/core/production_map/qolip_start.rs#L49) · [`qolip_start_settings` · qolip_start_settings.rs:1](../../../src/db/postgres_production_map/qolip_start_settings.rs#L1) · [`validate_automatic_qolip_set_tx` · session_helpers.rs:248](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L248)

**Yaqin testlar** · [`bosma_queue_start_requires_qolip_scan_even_without_product_spec` · qolip_checkout.rs:114](../../../src/http/admin_route_tests/qolip_checkout.rs#L114) · [`pechat_queue_start_requires_matching_qolip_code_scan` · qolip_checkout.rs:185](../../../src/http/admin_route_tests/qolip_checkout.rs#L185) · [`catalog_qolip_starts_without_checkout_and_is_locked_by_active_order` · qolip_checkout.rs:508](../../../src/http/admin_route_tests/qolip_checkout.rs#L508) · [`failed_queue_commit_does_not_checkout_qolip` · qolip_checkout.rs:715](../../../src/http/admin_route_tests/qolip_checkout.rs#L715) · [`qolip_alternative_sets_accept_one_complete_batch_and_reject_mixing` · qolip_alternative_sets.rs:4](../../../src/http/admin_route_tests/qolip_alternative_sets.rs#L4) · [`multi_product_requires_a_complete_shared_mold_set` · service_tests.rs:60](../../../src/core/qolip/service_tests.rs#L60) · [`order_start_accepts_existing_checkout_for_same_worker` · service_tests.rs:356](../../../src/core/qolip/service_tests.rs#L356) · [`qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` · qolip_automatic_start.rs:208](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L208) · [`qolip_automatic_start_ready_read_is_non_mutating_and_start_records_physical_set` · qolip_automatic_start.rs:271](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L271) · [`qolip_automatic_start_rejects_disabled_stale_policy_changed_set_and_mixed_input` · qolip_automatic_start.rs:492](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L492) · [`qolip_automatic_start_multi_product_requires_one_common_complete_set_and_extensions` · qolip_automatic_start.rs:594](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L594) · [`qolip_automatic_start_readiness_remains_independent_from_material_assignment_gate` · qolip_automatic_start.rs:827](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L827) · [`automatic_fingerprint_and_common_product_binding_are_rechecked_at_commit` · automatic_start_tests.rs:10](../../../src/db/postgres_production_map/qolip/automatic_start_tests.rs#L10)

**Yozma asos** · [`qolip-automatic-start` · qolip-automatic-start.md:3](../../../docs/qolip-automatic-start.md#L3)

**Obyektlar** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TOOLSTART-001](../operations/11-qolip.md#cr-toolstart-001) | D1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TOOLSTART-002](../operations/11-qolip.md#cr-toolstart-002) | D1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TOOLSTART-003](../operations/11-qolip.md#cr-toolstart-003) | D1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TOOLSTART-004](../operations/11-qolip.md#cr-toolstart-004) | D1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TOOLSTART-005](../operations/11-qolip.md#cr-toolstart-005) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TOOLSTART-006](../operations/11-qolip.md#cr-toolstart-006) | A1 → A2 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TOOLSTART-007](../operations/11-qolip.md#cr-toolstart-007) | Q1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-008](../operations/11-qolip.md#cr-toolstart-008) | Q1 → A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-009](../operations/11-qolip.md#cr-toolstart-009) | A1 → Q1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-010](../operations/11-qolip.md#cr-toolstart-010) | A1 → Q1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-011](../operations/11-qolip.md#cr-toolstart-011) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-012](../operations/11-qolip.md#cr-toolstart-012) | D1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-013](../operations/11-qolip.md#cr-toolstart-013) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-014](../operations/11-qolip.md#cr-toolstart-014) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-015](../operations/11-qolip.md#cr-toolstart-015) | G1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-016](../operations/11-qolip.md#cr-toolstart-016) | D1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-017](../operations/11-qolip.md#cr-toolstart-017) | G1 → G2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-018](../operations/11-qolip.md#cr-toolstart-018) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-019](../operations/11-qolip.md#cr-toolstart-019) | D1 → D2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTART-020](../operations/11-qolip.md#cr-toolstart-020) | A1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTART-021](../operations/11-qolip.md#cr-toolstart-021) | A1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTART-022](../operations/11-qolip.md#cr-toolstart-022) | G1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-TOOLSTART-001

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Admin joriy avtomatik siyosatni yoqqan, tanlangan to‘plam to‘liq va mavjud.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Validation mutatsiyasiz, Start fizik to‘plam bilan. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#toolstart).

Aniq dalil — [`qolip_automatic_start_ready_read_is_non_mutating_and_start_records_physical_set` · qolip_automatic_start.rs:271](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L271). [Bajarildi · E09](../test-coverage/runs.md).

#### CR-TOOLSTART-002

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Policy revision yoki set o‘zgardi, eski tasdiq.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Stale. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#toolstart).

Aniq dalil — [`qolip_automatic_start_rejects_disabled_stale_policy_changed_set_and_mixed_input` · qolip_automatic_start.rs:492](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L492). [Bajarildi · E09](../test-coverage/runs.md).

#### CR-TOOLSTART-003

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Manual, mos kodlar to‘liq skanerlangan.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Sessiya yoziladi. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#toolstart).

Aniq dalil — [`pechat_queue_start_requires_matching_qolip_code_scan` · qolip_checkout.rs:486](../../../src/http/admin_route_tests/qolip_checkout.rs#L486). [Bajarildi · E09](../test-coverage/runs.md).

#### CR-TOOLSTART-004

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Manual, kod yo‘q yoki qisman.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Bad request. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#toolstart).

Aniq dalil — [`pechat_queue_start_requires_matching_qolip_code_scan` · qolip_checkout.rs:435](../../../src/http/admin_route_tests/qolip_checkout.rs#L435). [Bajarildi · E09](../test-coverage/runs.md).

#### CR-TOOLSTART-005

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Xuddi shu xodim ikkinchi apparat va order uchun birinchining band kodini ishlatmoqchi.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** qolip_already_in_use. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#toolstart).

Aniq dalil — [`qolip_automatic_start_cannot_claim_molds_from_another_active_order` · qolip_automatic_start.rs:541](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L541). [Bajarildi · E09](../test-coverage/runs.md).

#### CR-TOOLSTART-006

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Open physical checkout A1 da. A2 tayyorlikni oldin olgan.

**When** aparatchi#2 tasdiq bilan Start qiladi.

**Then** qolip_checkout_assigned_to_another_worker. Oldingi checkout saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#toolstart).

Aniq dalil — [`qolip_automatic_start_rechecks_physical_checkout_owned_by_another_worker` · qolip_automatic_start.rs:706](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L706). [Bajarildi · E09](../test-coverage/runs.md).

#### CR-TOOLSTART-007

**qolipchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Q1 checkout yaratgan yoki catalog-only.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Open fizik berish mavjud bo‘lsa ushlovchi A1 bo‘lishi kerak. Catalog-only uchun soxta berish yaratilmaydi. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`catalog_qolip_starts_without_checkout_and_is_locked_by_active_order` · qolip_checkout.rs:508](../../../src/http/admin_route_tests/qolip_checkout.rs#L508).

#### CR-TOOLSTART-008

**qolipchi#1 → aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Q1 A1 ga berdi, A2 ning skani ham shu kod.

**When** aparatchi#2 tasdiq bilan Start qiladi.

**Then** To‘plam yo‘q yoki boshqa egada. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_rechecks_physical_checkout_owned_by_another_worker` · qolip_automatic_start.rs:706](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L706).

#### CR-TOOLSTART-009

**aparatchi#1 → qolipchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Q1 A1 ga berdi, A2 ning skani ham shu kod.

**When** aparatchi#2 tasdiq bilan Start qiladi.

**Then** To‘plam yo‘q yoki boshqa egada. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_rechecks_physical_checkout_owned_by_another_worker` · qolip_automatic_start.rs:706](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L706).

#### CR-TOOLSTART-010

**aparatchi#1 → qolipchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Q1 tekshiruvdan so‘ng qolipni qayta ishlashga yubordi.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Butun mahsulot bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_rework_blocks_every_alternative_until_all_molds_return` · qolip_automatic_start.rs:404](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L404).

#### CR-TOOLSTART-011

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Queue commit ishlamadi.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Checkout qoldig‘i o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`failed_queue_commit_does_not_checkout_qolip` · qolip_checkout.rs:715](../../../src/http/admin_route_tests/qolip_checkout.rs#L715).

#### CR-TOOLSTART-012

**admin#1 → qolipchi#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Sozlamani o‘zgartirish, standart rol.

**When** qolipchi#1 automatic_confirmation_enabled ni PUT qiladi.

**Then** AdminAccess talab qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/qolip-start-settings`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` · qolip_automatic_start.rs:218](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L218).

#### CR-TOOLSTART-013

**admin#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Sozlamani o‘zgartirish, standart rol.

**When** aparatchi#1 automatic_confirmation_enabled ni PUT qiladi.

**Then** AdminAccess talab qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/qolip-start-settings`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` · qolip_automatic_start.rs:218](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L218).

#### CR-TOOLSTART-014

**admin#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** admin#1 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/qolip-start-settings`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` · qolip_automatic_start.rs:208](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L208).

#### CR-TOOLSTART-015

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** admin#1 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/qolip-start-settings`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` · qolip_automatic_start.rs:208](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L208).

#### CR-TOOLSTART-016

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** brigader#1 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/qolip-start-settings`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` · qolip_automatic_start.rs:208](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L208).

#### CR-TOOLSTART-017

**brigader#1 → brigader#2** · P0 · PARTIALLY_COVERED

**Given** brigader#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** brigader#2 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/qolip-start-settings`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` · qolip_automatic_start.rs:208](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L208).

#### CR-TOOLSTART-018

**brigader#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** brigader#1 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/qolip-start-settings`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` · qolip_automatic_start.rs:208](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L208).

#### CR-TOOLSTART-019

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED

**Given** admin#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Settings PUT, admin workspace va tegishli capability borligi shart.

**When** admin#2 siyosatni o‘zgartiradi.

**Then** Global siyosat mavjud ochiq oynalarga ta’sir qiladi. Yangi policy revision dan keyin eski set tasdig‘i bilan ish ochilmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/qolip-start-settings`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access` · qolip_automatic_start.rs:208](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L208).

#### CR-TOOLSTART-020

**aparatchi#1 → admin#1** · P0 · NOT_COVERED

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Biriktirilgan real Bosma apparati va fizik qolip tanlangan.

**When** admin#1 tasdiq bilan Start qiladi.

**Then** Boshqaruv vakolati operatorning apparat doirasi, apparat turi yoki to‘liq set talabini chetlab o‘tmaydi. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`bosma_queue_start_requires_qolip_scan_even_without_product_spec` · qolip_checkout.rs:114](../../../src/http/admin_route_tests/qolip_checkout.rs#L114) · [`pechat_queue_start_requires_matching_qolip_code_scan` · qolip_checkout.rs:185](../../../src/http/admin_route_tests/qolip_checkout.rs#L185). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTART-021

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** aparatchi#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Biriktirilgan real Bosma apparati va fizik qolip tanlangan.

**When** brigader#1 tasdiq bilan Start qiladi.

**Then** Boshqaruv vakolati operatorning apparat doirasi, apparat turi yoki to‘liq set talabini chetlab o‘tmaydi. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`bosma_queue_start_requires_qolip_scan_even_without_product_spec` · qolip_checkout.rs:114](../../../src/http/admin_route_tests/qolip_checkout.rs#L114) · [`pechat_queue_start_requires_matching_qolip_code_scan` · qolip_checkout.rs:185](../../../src/http/admin_route_tests/qolip_checkout.rs#L185). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTART-022

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** brigader#1 dan keyin bosma uchun tegishli to‘plam va mahsulot mavjud. Biriktirilgan real Bosma apparati va fizik qolip tanlangan.

**When** aparatchi#1 tasdiq bilan Start qiladi.

**Then** Boshqaruv vakolati operatorning apparat doirasi, apparat turi yoki to‘liq set talabini chetlab o‘tmaydi. Bir to‘liq set va kerakli extension lar session lineage va lock bilan saqlanadi. Faqat validation holatni yozmaydi. Boshqa bosma order band kodni ishlata olmaydi. Lamination shu WIP tarixini o‘qishi mumkin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolstart).

Yaqin test — [`bosma_queue_start_requires_qolip_scan_even_without_product_spec` · qolip_checkout.rs:114](../../../src/http/admin_route_tests/qolip_checkout.rs#L114) · [`pechat_queue_start_requires_matching_qolip_code_scan` · qolip_checkout.rs:185](../../../src/http/admin_route_tests/qolip_checkout.rs#L185). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## TOOLBACK

### Fizik qolipni qaytarish va Resume

**Flutter va state** · [`_issueSelectedQolips` · qolip_home_screen__QolipHomeScreenState_methods_03.dart:45](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_03.dart#L45) · [`submit` · qolip_checkout_return.dart:15](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_checkout_return.dart#L15) · [`_loadScanBootstrap` · scan_bootstrap.dart:71](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/scan_bootstrap.dart#L71) · [`_automaticQolipsReady` · automatic_qolips.dart:15](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/automatic_qolips.dart#L15) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`qolipReturnCheckout` · mobile_api_qolip_MobileApiQolip_methods_03.dart:187](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L187) · [`adminValidateProductionMapQolip` · mobile_api_admin_qolip_orders.dart:278](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_qolip_orders.dart#L278) · [`qolipCheckoutReturnPreview` · mobile_api_qolip_MobileApiQolip_methods_03.dart:164](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L164) · [`qolipReturnCheckout` · mobile_api_qolip_MobileApiQolip_methods_03.dart:287](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_03.dart#L287)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return` · `POST /v1/mobile/admin/production-maps/qolip-validate` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`routes` · core.rs:356](../../../src/http/router/mobile/core.rs#L356) · [`routes` · core.rs:360](../../../src/http/router/mobile/core.rs#L360) · [`production_routes` · production.rs:214](../../../src/http/router/mobile/admin_route_parts/production.rs#L214) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · Q uchun qolip.manage va amaldagi blok/ombor. D admin workspace. G umumiy /qolip ichida GET/HEAD bilan cheklangan.  Qaytarish uchun orderlar va apparatlar, keyin qolip qulfi. Resume da aktual assignment va to‘liq qayta egallash.

**ERP, domen va saqlash** · [`ensure_qolip_access` · support.rs:271](../../../src/http/handlers/qolip/support.rs#L271) · [`accessible_qolip_block` · support.rs:13](../../../src/http/handlers/qolip/support.rs#L13) · [`ensure_qolip_owner_access` · support.rs:71](../../../src/http/handlers/qolip/support.rs#L71) · [`allows` · brigader.rs:157](../../../src/http/router/mobile/brigader.rs#L157) · [`production_map_qolip_validate` · qolip_validation.rs:53](../../../src/http/handlers/admin/production_maps/qolip_validation.rs#L53) · [`validate_reacquired_qolip_checkouts_tx` · session_helpers.rs:98](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L98) · [`reject_qolip_in_use_tx` · session_helpers.rs:138](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L138) · [`prepare_qolip_return_tx` · returns.rs:121](../../../src/db/postgres_production_map/qolip/returns.rs#L121) · [`blocks_return` · returns.rs:199](../../../src/db/postgres_production_map/qolip/returns.rs#L199) · [`release_returned_qolips_tx` · returns.rs:340](../../../src/db/postgres_production_map/qolip/returns.rs#L340) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`checkout_return_preview` · part_02.rs:118](../../../src/http/handlers/qolip_parts/part_02.rs#L118) · [`checkout_return` · part_02.rs:148](../../../src/http/handlers/qolip_parts/part_02.rs#L148) · [`reusable_qolips_for_resume` · resume.rs:4](../../../src/core/production_map/qolip/resume.rs#L4) · [`reusable_specs` · resume.rs:24](../../../src/core/production_map/qolip/resume.rs#L24) · [`production_map_qolip_validate` · qolip_validation.rs:155](../../../src/http/handlers/admin/production_maps/qolip_validation.rs#L155) · [`prepare_qolip_code_for_order_reacquisition` · part_01.rs:432](../../../src/core/qolip/service_impl_parts/part_01.rs#L432) · [`return_checkout_once` · restore_checkout_location_tx.rs:80](../../../src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs#L80) · [`validate_returned_qolip_resume_tx` · returns.rs:55](../../../src/db/postgres_production_map/qolip/returns.rs#L55)

**Yaqin testlar** · [`qolip_return_restores_stock_and_move_changes_cell` · qolip_return_move.rs:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4) · [`qolip_return_can_restore_to_selected_cell` · qolip_return_move.rs:216](../../../src/http/admin_route_tests/qolip_return_move.rs#L216) · [`physical_qolip_return_requires_full_reacquisition_before_resuming` · qolip_returns.rs:8](../../../src/core/production_map/tests/qolip_returns.rs#L8) · [`unchanged_history_reuses_only_its_own_alternative` · resume.rs:106](../../../src/core/production_map/qolip/resume.rs#L106) · [`changed_members_metadata_or_set_require_fresh_confirmation` · resume.rs:119](../../../src/core/production_map/qolip/resume.rs#L119) · [`postgres_lamination_starts_from_wip_while_print_molds_remain_locked` · qolip_lock_scope.rs:218](../../../tests/qolip_lock_scope.rs#L218) · [`postgres_lamination_preserves_historical_set_without_revalidating_the_tooling_catalog` · qolip_lock_scope.rs:331](../../../tests/qolip_lock_scope.rs#L331) · [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` · qolip_lock_scope.rs:450](../../../tests/qolip_lock_scope.rs#L450)

**Yozma asos** · [`qolip-automatic-start` · qolip-automatic-start.md:3](../../../docs/qolip-automatic-start.md#L3)

**Bog‘liq qadam** · [Bosma Start va avtomatik qolip tasdig‘i](../operations/11-qolip.md#toolstart)

**Obyektlar** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TOOLBACK-001](../operations/11-qolip.md#cr-toolback-001) | A1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-002](../operations/11-qolip.md#cr-toolback-002) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-003](../operations/11-qolip.md#cr-toolback-003) | A1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-004](../operations/11-qolip.md#cr-toolback-004) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-005](../operations/11-qolip.md#cr-toolback-005) | A1 → Q1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-006](../operations/11-qolip.md#cr-toolback-006) | A1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-007](../operations/11-qolip.md#cr-toolback-007) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TOOLBACK-008](../operations/11-qolip.md#cr-toolback-008) | Q1 → Q1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-009](../operations/11-qolip.md#cr-toolback-009) | Q1 → Q2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-010](../operations/11-qolip.md#cr-toolback-010) | Q1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-011](../operations/11-qolip.md#cr-toolback-011) | D1 → Q1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-012](../operations/11-qolip.md#cr-toolback-012) | D1 → D2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-013](../operations/11-qolip.md#cr-toolback-013) | Q1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLBACK-014](../operations/11-qolip.md#cr-toolback-014) | Q1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLBACK-015](../operations/11-qolip.md#cr-toolback-015) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TOOLBACK-016](../operations/11-qolip.md#cr-toolback-016) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TOOLBACK-017](../operations/11-qolip.md#cr-toolback-017) | A1 → Q1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLBACK-018](../operations/11-qolip.md#cr-toolback-018) | A1 → D1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLBACK-019](../operations/11-qolip.md#cr-toolback-019) | A1 → Q1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLBACK-020](../operations/11-qolip.md#cr-toolback-020) | A1 → D1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLBACK-021](../operations/11-qolip.md#cr-toolback-021) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLBACK-022](../operations/11-qolip.md#cr-toolback-022) | A1 → A2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-023](../operations/11-qolip.md#cr-toolback-023) | A1 → A2 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLBACK-024](../operations/11-qolip.md#cr-toolback-024) | D1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-TOOLBACK-001

**aparatchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Bosma in_progress yoki print_preflight.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Ish bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_physical_print_claims_still_enforce_mold_locks_and_set_membership` · qolip_lock_scope.rs:353](../../../tests/qolip_lock_scope.rs#L353).

#### CR-TOOLBACK-002

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Bosma in_progress yoki print_preflight.

**When** admin#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Ish bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_physical_print_claims_still_enforce_mold_locks_and_set_membership` · qolip_lock_scope.rs:353](../../../tests/qolip_lock_scope.rs#L353).

#### CR-TOOLBACK-003

**aparatchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Pauzada yoki roll_detached, navbatda birinchi va muzlamagan.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Queue head qolipni saqlaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` · qolip_lock_scope.rs:450](../../../tests/qolip_lock_scope.rs#L450).

#### CR-TOOLBACK-004

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Pauzada yoki roll_detached, navbatda birinchi va muzlamagan.

**When** admin#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Queue head qolipni saqlaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` · qolip_lock_scope.rs:450](../../../tests/qolip_lock_scope.rs#L450).

#### CR-TOOLBACK-005

**aparatchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Frozen yoki completed, yoki pauzada bo‘lib boshdan tushgan.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Boshqa aktiv holder bo‘lmasin. Tanlangan katak va warehouse yaroqli bo‘lishi kerak. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_can_restore_to_selected_cell` · qolip_return_move.rs:216](../../../src/http/admin_route_tests/qolip_return_move.rs#L216).

#### CR-TOOLBACK-006

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Frozen yoki completed, yoki pauzada bo‘lib boshdan tushgan.

**When** admin#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Boshqa aktiv holder bo‘lmasin. Tanlangan katak va warehouse yaroqli bo‘lishi kerak. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_can_restore_to_selected_cell` · qolip_return_move.rs:216](../../../src/http/admin_route_tests/qolip_return_move.rs#L216).

#### CR-TOOLBACK-007

**admin#1 → admin#1** · P0 · COVERED

**Given** admin#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qo‘yish mumkin bo‘lgan boshqa katak tanlangan.

**When** admin#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Miqdor yangi joyda tiklanadi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#toolback).

Aniq dalil — [`qolip_return_can_restore_to_selected_cell` · qolip_return_move.rs:216](../../../src/http/admin_route_tests/qolip_return_move.rs#L216). [Bajarildi · E09](../test-coverage/runs.md).

#### CR-TOOLBACK-008

**qolipchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_restores_stock_and_move_changes_cell` · qolip_return_move.rs:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4).

#### CR-TOOLBACK-009

**qolipchi#1 → qolipchi#2** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** qolipchi#2 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_restores_stock_and_move_changes_cell` · qolip_return_move.rs:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4).

#### CR-TOOLBACK-010

**qolipchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** admin#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_restores_stock_and_move_changes_cell` · qolip_return_move.rs:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4).

#### CR-TOOLBACK-011

**admin#1 → qolipchi#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** qolipchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_restores_stock_and_move_changes_cell` · qolip_return_move.rs:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4).

#### CR-TOOLBACK-012

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED

**Given** admin#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qaytaruvchi dastlab bergan shaxs bo‘lishi shartligi isbotlanmagan.

**When** admin#2 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Blok, ombor, real checkout va faol bosma qulfi tekshiriladi. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_restores_stock_and_move_changes_cell` · qolip_return_move.rs:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4).

#### CR-TOOLBACK-013

**qolipchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Physical return endpointi, admin workspace GET bilan cheklangan G yoki A.

**When** brigader#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_restores_stock_and_move_changes_cell` · qolip_return_move.rs:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4) · [`qolip_return_can_restore_to_selected_cell` · qolip_return_move.rs:216](../../../src/http/admin_route_tests/qolip_return_move.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLBACK-014

**qolipchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** qolipchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Physical return endpointi, admin workspace GET bilan cheklangan G yoki A.

**When** aparatchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_restores_stock_and_move_changes_cell` · qolip_return_move.rs:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4) · [`qolip_return_can_restore_to_selected_cell` · qolip_return_move.rs:216](../../../src/http/admin_route_tests/qolip_return_move.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLBACK-015

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Oldin fizik qaytarilgan. Qayta olishsiz Resume.

**When** aparatchi#1 oddiy Resume qiladi.

**Then** ScanRequired. QolipCodeMismatch. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#toolback).

Aniq dalil — [`physical_qolip_return_requires_full_reacquisition_before_resuming` · qolip_returns.rs:81](../../../src/core/production_map/tests/qolip_returns.rs#L81). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-TOOLBACK-016

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Oldin fizik qaytarilgan. Ikkala kod amalda qayta egallangan.

**When** aparatchi#1 to‘liq qayta olib Resume qiladi.

**Then** Lock qaytadi, _resume_pause yaratilmaydi. Active, qolip_lock_owner=true. Released holatga Re-pause yo‘q. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#toolback).

Aniq dalil — [`physical_qolip_return_requires_full_reacquisition_before_resuming` · qolip_returns.rs:134](../../../src/core/production_map/tests/qolip_returns.rs#L134). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-TOOLBACK-017

**aparatchi#1 → qolipchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. O‘rtadagi shaxs qaytardi. Birinchi ishchi qaytib keldi.

**When** aparatchi#1 eski to‘plamni qayta olib Resume qiladi.

**Then** Eski snapshotdagi barcha code, size, color, set va extension mosligi tekshiriladi. To‘liq egallash yoki rollback. Boshqa ishga berilgan bir kod ham bloklaydi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` · qolip_lock_scope.rs:598](../../../tests/qolip_lock_scope.rs#L598). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLBACK-018

**aparatchi#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. O‘rtadagi shaxs qaytardi. Birinchi ishchi qaytib keldi.

**When** aparatchi#1 eski to‘plamni qayta olib Resume qiladi.

**Then** Eski snapshotdagi barcha code, size, color, set va extension mosligi tekshiriladi. To‘liq egallash yoki rollback. Boshqa ishga berilgan bir kod ham bloklaydi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` · qolip_lock_scope.rs:598](../../../tests/qolip_lock_scope.rs#L598). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLBACK-019

**aparatchi#1 → qolipchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q26](../open-questions/README.md#q26)

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. A1 dan keyin fizik qaytarilgan va A2 ga topshirish rejalangan.

**When** aparatchi#2 Resume ni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q26). Tekshiriladigan kod natijasi — Replay emas. Yangi egada barcha checkoutlar yoki catalog-only bo‘lishi talab qilinadi. Joriy session.worker_ref va physical issued_to mos bo‘lsa qayta lock, aks holda eski paused holat qoladi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q26. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` · qolip_lock_scope.rs:574](../../../tests/qolip_lock_scope.rs#L574). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLBACK-020

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · NOT_COVERED · [Q26](../open-questions/README.md#q26)

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. A1 dan keyin fizik qaytarilgan va A2 ga topshirish rejalangan.

**When** aparatchi#2 Resume ni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q26). Tekshiriladigan kod natijasi — Replay emas. Yangi egada barcha checkoutlar yoki catalog-only bo‘lishi talab qilinadi. Joriy session.worker_ref va physical issued_to mos bo‘lsa qayta lock, aks holda eski paused holat qoladi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q26. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` · qolip_lock_scope.rs:574](../../../tests/qolip_lock_scope.rs#L574). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLBACK-021

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q26](../open-questions/README.md#q26)

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. A1 dan keyin fizik qaytarilgan va A2 ga topshirish rejalangan.

**When** aparatchi#2 Resume ni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q26). Tekshiriladigan kod natijasi — Replay emas. Yangi egada barcha checkoutlar yoki catalog-only bo‘lishi talab qilinadi. Joriy session.worker_ref va physical issued_to mos bo‘lsa qayta lock, aks holda eski paused holat qoladi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q26. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` · qolip_lock_scope.rs:574](../../../tests/qolip_lock_scope.rs#L574). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLBACK-022

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Qayta olish talab qilingan. A2 fizik checkoutni saqlab turibdi.

**When** aparatchi#1 o‘z nomidan eski skan bilan davom ettiradi.

**Then** A1 egalikni chetlab o‘tolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_resume_after_freeze_reacquires_the_complete_physical_set_atomically` · qolip_lock_scope.rs:579](../../../tests/qolip_lock_scope.rs#L579).

#### CR-TOOLBACK-023

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishtirokidagi bosma order qolip bilan bog‘langan. Keyingi bosqich Laminatsiya. Bosma fizik lock saqlanmoqda.

**When** aparatchi#2 tegishli WIP dan Laminatsiyani boshlaydi.

**Then** Laminatsiya tarixiy to‘plamni qayta egallamaydi. WIP lineage davom etadi. Print lock boshqa jarayon tomonidan o‘zgartirilmaydi. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`postgres_lamination_starts_from_wip_while_print_molds_remain_locked` · qolip_lock_scope.rs:218](../../../tests/qolip_lock_scope.rs#L218).

#### CR-TOOLBACK-024

**admin#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** admin#1 ishtirokidagi bosma order qolip bilan bog‘langan. Fizik qolip operator nomiga biriktirilgan.

**When** aparatchi#1 return-preview ortidan fizik checkoutni qaytaradi.

**Then** Checkoutni kim ochgani, egasi va qaytarish vakolati alohida. Joyga qoldiq qaytadi. Zarur sessionda release marker va qayta olish talabi yoziladi. Bir xil kodni ikki marta sanamaslik kerak. A mos to‘plam bilan Resume qiladi. Katalog yoki egasi o‘zgarsa eski avtomatik tanlovni qayta ishlatmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/checkouts/return-preview` · `POST /v1/mobile/qolip/checkouts/return`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. qolip-automatic-start. [Yo‘l va funksiyalar](#toolback).

Yaqin test — [`qolip_return_restores_stock_and_move_changes_cell` · qolip_return_move.rs:4](../../../src/http/admin_route_tests/qolip_return_move.rs#L4) · [`qolip_return_can_restore_to_selected_cell` · qolip_return_move.rs:216](../../../src/http/admin_route_tests/qolip_return_move.rs#L216). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## TOOLSET

### Mahsulot, to‘plam va katalog bo‘yicha ko‘chirish

**Flutter va state** · [`_move` · qolip_product_transfer_actions.dart:229](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_product_transfer_actions.dart#L229) · [`qolipCatalogPage` · mobile_api_qolip_catalog.dart:24](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_catalog.dart#L24) · [`qolipSaveProductSpecsBatch` · mobile_api_qolip_MobileApiQolip_methods_02.dart:291](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L291) · [`qolipEditSet` · mobile_api_qolip_management.dart:231](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L231) · [`qolipReuseSet` · mobile_api_qolip_shared_sets.dart:297](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart#L297) · [`qolipTransferProducts` · mobile_api_qolip_product_transfer.dart:6](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_transfer.dart#L6) · [`qolipBlocksData` · mobile_api_qolip_MobileApiQolip_methods_01.dart:42](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_01.dart#L42) · [`_fetchQolipProducts` · mobile_api_qolip_products_cache.dart:99](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_products_cache.dart#L99) · [`qolipCatalogPage` · mobile_api_qolip_catalog.dart:79](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_catalog.dart#L79) · [`qolipCatalogPage` · mobile_api_qolip_catalog.dart:147](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_catalog.dart#L147) · [`qolipOrderProducts` · mobile_api_qolip_order_products.dart:12](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_order_products.dart#L12) · [`qolipSaveProductSpec` · mobile_api_qolip_MobileApiQolip_methods_02.dart:260](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L260) · [`qolipDeleteProductSpecs` · mobile_api_qolip_MobileApiQolip_methods_02.dart:417](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L417) · [`qolipSaveProductSpecsBatch` · mobile_api_qolip_MobileApiQolip_methods_02.dart:337](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_02.dart#L337) · [`qolipManagedSets` · mobile_api_qolip_management.dart:164](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L164) · [`qolipEditSet` · mobile_api_qolip_management.dart:321](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L321) · [`qolipCreateSet` · mobile_api_qolip_management.dart:119](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L119) · [`qolipRenameSet` · mobile_api_qolip_management.dart:211](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L211) · [`qolipResolveSet` · mobile_api_qolip_shared_sets.dart:283](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart#L283) · [`qolipReuseSet` · mobile_api_qolip_shared_sets.dart:325](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_shared_sets.dart#L325) · [`_editProductMolds` · mobile_api_qolip_management.dart:445](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_management.dart#L445) · [`qolipTransferProducts` · mobile_api_qolip_product_transfer.dart:101](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_transfer.dart#L101) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/qolip/products` · `GET /v1/mobile/qolip/products/page` · `GET /v1/mobile/qolip/products/detail` · `GET /v1/mobile/qolip/products/cover` · `POST /v1/mobile/qolip/order-products` · `POST /v1/mobile/qolip/product-specs` · `POST /v1/mobile/qolip/product-specs/batch` · `DELETE /v1/mobile/qolip/product-specs` · `GET /v1/mobile/qolip/sets` · `POST /v1/mobile/qolip/sets` · `POST /v1/mobile/qolip/sets/create` · `POST /v1/mobile/qolip/sets/rename` · `GET /v1/mobile/qolip/shared-sets` · `POST /v1/mobile/qolip/shared-sets` · `POST /v1/mobile/qolip/product-molds` · `POST /v1/mobile/qolip/product-transfer` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`routes` · core.rs:285](../../../src/http/router/mobile/core.rs#L285) · [`routes` · core.rs:286](../../../src/http/router/mobile/core.rs#L286) · [`routes` · core.rs:287](../../../src/http/router/mobile/core.rs#L287) · [`routes` · core.rs:288](../../../src/http/router/mobile/core.rs#L288) · [`routes` · core.rs:299](../../../src/http/router/mobile/core.rs#L299) · [`routes` · core.rs:300](../../../src/http/router/mobile/core.rs#L300) · [`routes` · core.rs:340](../../../src/http/router/mobile/core.rs#L340) · [`routes` · core.rs:334](../../../src/http/router/mobile/core.rs#L334) · [`routes` · core.rs:335](../../../src/http/router/mobile/core.rs#L335) · [`routes` · core.rs:336](../../../src/http/router/mobile/core.rs#L336) · [`routes` · core.rs:301](../../../src/http/router/mobile/core.rs#L301) · [`routes` · core.rs:337](../../../src/http/router/mobile/core.rs#L337) · [`routes` · core.rs:338](../../../src/http/router/mobile/core.rs#L338) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · Q uchun qolip.manage va amaldagi blok/ombor. D admin workspace. G umumiy /qolip ichida GET/HEAD bilan cheklangan.  Mahsulotlararo transfer faqat aniq Q roliga tegishli. Aktor va request_id, manba hamda qabul qiluvchi scope tekshiriladi.

**ERP, domen va saqlash** · [`ensure_qolip_access` · support.rs:271](../../../src/http/handlers/qolip/support.rs#L271) · [`accessible_qolip_block` · support.rs:13](../../../src/http/handlers/qolip/support.rs#L13) · [`ensure_qolip_owner_access` · support.rs:71](../../../src/http/handlers/qolip/support.rs#L71) · [`allows` · brigader.rs:157](../../../src/http/router/mobile/brigader.rs#L157) · [`reject_product_in_use` · product_transfer.rs:152](../../../src/db/postgres_qolip/product_transfer.rs#L152) · [`ensure_owner` · product_transfer.rs:183](../../../src/db/postgres_qolip/product_transfer.rs#L183) · [`catalog_page` · catalog.rs:81](../../../src/http/handlers/qolip/catalog.rs#L81) · [`order_products` · order_products.rs:8](../../../src/http/handlers/qolip/order_products.rs#L8) · [`product_specs` · part_01.rs:291](../../../src/http/handlers/qolip_parts/part_01.rs#L291) · [`resolve_qolip_spec_warehouse` · support.rs:132](../../../src/http/handlers/qolip/support.rs#L132) · [`normalize_product_spec` · normalize.rs:111](../../../src/core/qolip/normalize.rs#L111) · [`upsert_product_specs` · part_01.rs:186](../../../src/core/qolip/service_impl_parts/part_01.rs#L186) · [`rename_set` · management.rs:3](../../../src/http/handlers/qolip/management.rs#L3) · [`shared_sets` · shared_sets.rs:34](../../../src/http/handlers/qolip/shared_sets.rs#L34) · [`reuse_shared_set` · service_shared_sets.rs:146](../../../src/core/qolip/service_shared_sets.rs#L146) · [`edit_product_molds` · service_management.rs:75](../../../src/core/qolip/service_management.rs#L75) · [`product_transfer` · product_transfer.rs:5](../../../src/http/handlers/qolip/product_transfer.rs#L5) · [`catalog_page` · catalog_page.rs:1](../../../src/db/postgres_qolip/catalog_page.rs#L1) · [`rename_set` · management.rs:113](../../../src/db/postgres_qolip/management.rs#L113) · [`edit_set` · management.rs:261](../../../src/db/postgres_qolip/management.rs#L261) · [`reuse` · shared_sets.rs:97](../../../src/db/postgres_qolip/shared_sets.rs#L97) · [`transfer` · product_transfer.rs:7](../../../src/db/postgres_qolip/product_transfer.rs#L7) · [`transfer` · product_transfer.rs:113](../../../src/db/postgres_qolip/product_transfer.rs#L113) · [`reject_in_use` · product_transfer.rs:228](../../../src/db/postgres_qolip/product_transfer.rs#L228)

**Yaqin testlar** · [`qolip_catalog_revalidates_data_and_authorization_before_304` · qolip_products_cache.rs:5](../../../src/http/admin_route_tests/qolip_products_cache.rs#L5) · [`qolip_product_delete_is_blocked_by_open_checkout_and_removes_free_location` · qolip_cell_qr.rs:363](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L363) · [`material_order_mold_information_is_read_only` · qolip_cell_qr.rs:648](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L648) · [`exact_product_lookup_is_independent_of_catalog_pages` · service_tests.rs:85](../../../src/core/qolip/service_tests.rs#L85) · [`batch_product_spec_save_is_atomic` · service_tests.rs:145](../../../src/core/qolip/service_tests.rs#L145) · [`test · single and batch receipts send and restore persisted warehouse` · qolip_warehouse_ownership_test.dart:29](../../../../accord_mobile_v2/test/qolip_warehouse_ownership_test.dart#L29) · [`qolip_set_names_persist_and_enforce_unique_names_and_access` · qolip_set_names.rs:7](../../../src/http/admin_route_tests/qolip_set_names.rs#L7) · [`qolip_alternative_sets_database_rejects_reusing_a_set_across_warehouse_owners` · alternative_sets_tests.rs:221](../../../src/db/postgres_production_map/qolip/alternative_sets_tests.rs#L221) · [`test · ambiguous partial name opens choice cards and attaches only the chosen set` · qolip_set_lookup_test.dart:201](../../../../accord_mobile_v2/test/qolip_set_lookup_test.dart#L201) · [`test · invalid and duplicate names keep the dialog open for correction` · qolip_set_names_test.dart:124](../../../../accord_mobile_v2/test/qolip_set_names_test.dart#L124) · [`test · product molds sends the exact code and keeps every returned mold` · qolip_product_molds_api_test.dart:30](../../../../accord_mobile_v2/test/qolip_product_molds_api_test.dart#L30) · [`qolip_product_transfer_requires_qolipchi_even_for_admin` · qolip_product_transfer.rs:9](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L9) · [`qolip_product_transfer_preserves_qr_stock_history_and_is_atomic_in_postgres` · qolip_product_transfer.rs:27](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L27) · [`test · qolipchi selects EPCs and moves to another product without changing stock` · qolip_product_transfer_test.dart:99](../../../../accord_mobile_v2/test/qolip_product_transfer_test.dart#L99) · [`test · API sends stable QR identities and rejects an incomplete transfer response` · qolip_product_transfer_test.dart:401](../../../../accord_mobile_v2/test/qolip_product_transfer_test.dart#L401)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Bosma Start va avtomatik qolip tasdig‘i](../operations/11-qolip.md#toolstart)

**Obyektlar** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TOOLSET-001](../operations/11-qolip.md#cr-toolset-001) | Q1 → Q1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-002](../operations/11-qolip.md#cr-toolset-002) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-003](../operations/11-qolip.md#cr-toolset-003) | Q1 → Q2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-004](../operations/11-qolip.md#cr-toolset-004) | A1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-005](../operations/11-qolip.md#cr-toolset-005) | Q1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-006](../operations/11-qolip.md#cr-toolset-006) | Q1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-007](../operations/11-qolip.md#cr-toolset-007) | Q1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-008](../operations/11-qolip.md#cr-toolset-008) | Q1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSET-009](../operations/11-qolip.md#cr-toolset-009) | Q1 → Q1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-010](../operations/11-qolip.md#cr-toolset-010) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-011](../operations/11-qolip.md#cr-toolset-011) | Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-012](../operations/11-qolip.md#cr-toolset-012) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-013](../operations/11-qolip.md#cr-toolset-013) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-014](../operations/11-qolip.md#cr-toolset-014) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-015](../operations/11-qolip.md#cr-toolset-015) | Q1 → D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSET-016](../operations/11-qolip.md#cr-toolset-016) | Q1 → Q2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-TOOLSET-001

**qolipchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Maqsad ham ruxsatli va qolip band emas.

**When** qolipchi#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Mos tarkib va aktual joy bo‘yicha qayta tekshiriladi. QR va fizik qoldiq saqlanadi. Mahsulot aloqasi va transfer tarixi bir tranzaksiyada o‘zgaradi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/product-transfer`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_product_transfer_preserves_qr_stock_history_and_is_atomic_in_postgres` · qolip_product_transfer.rs:27](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L27).

#### CR-TOOLSET-002

**qolipchi#1 → qolipchi#2** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Maqsad ham ruxsatli va qolip band emas.

**When** qolipchi#2 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Mos tarkib va aktual joy bo‘yicha qayta tekshiriladi. QR va fizik qoldiq saqlanadi. Mahsulot aloqasi va transfer tarixi bir tranzaksiyada o‘zgaradi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/product-transfer`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_product_transfer_preserves_qr_stock_history_and_is_atomic_in_postgres` · qolip_product_transfer.rs:27](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L27).

#### CR-TOOLSET-003

**qolipchi#1 → qolipchi#2** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Q2 boshqa ombordagi vositani ko‘chirmoqda.

**When** qolipchi#2 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Ko‘rinish chegarasini kod orqali chetlab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/product-transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_product_transfer_preserves_qr_stock_history_and_is_atomic_in_postgres` · qolip_product_transfer.rs:27](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L27).

#### CR-TOOLSET-004

**aparatchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 kiritgan katalogda mahsulot to‘plami bor. Qolip ishlab turgan orderda band.

**When** qolipchi#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Ko‘chirish lock bilan zid. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/product-transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_product_transfer_preserves_qr_stock_history_and_is_atomic_in_postgres` · qolip_product_transfer.rs:27](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L27).

#### CR-TOOLSET-005

**qolipchi#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. POST product-transfer.

**When** admin#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Q shart. HTTP 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/product-transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_product_transfer_requires_qolipchi_even_for_admin` · qolip_product_transfer.rs:9](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L9).

#### CR-TOOLSET-006

**qolipchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. POST product-transfer.

**When** aparatchi#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Q shart. HTTP 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/product-transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_product_transfer_requires_qolipchi_even_for_admin` · qolip_product_transfer.rs:9](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L9).

#### CR-TOOLSET-007

**qolipchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. POST product-transfer.

**When** material_taminotchi#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Q shart. HTTP 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/product-transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_product_transfer_requires_qolipchi_even_for_admin` · qolip_product_transfer.rs:9](../../../src/http/admin_route_tests/qolip_product_transfer.rs#L9).

#### CR-TOOLSET-008

**qolipchi#1 → brigader#1** · P1 · NOT_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. G POST product-transfer qilmoqda.

**When** brigader#1 qolipni boshqa mahsulotga o‘tkazadi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Rol tekshiruvi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/product-transfer`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_catalog_revalidates_data_and_authorization_before_304` · qolip_products_cache.rs:5](../../../src/http/admin_route_tests/qolip_products_cache.rs#L5) · [`qolip_product_delete_is_blocked_by_open_checkout_and_removes_free_location` · qolip_cell_qr.rs:363](../../../src/http/admin_route_tests/qolip_cell_qr.rs#L363). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSET-009

**qolipchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** qolipchi#1 to‘plamni katalogda yangilaydi.

**Then** Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/sets` · `POST /v1/mobile/qolip/shared-sets` · `POST /v1/mobile/qolip/product-molds`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_set_names_persist_and_enforce_unique_names_and_access` · qolip_set_names.rs:7](../../../src/http/admin_route_tests/qolip_set_names.rs#L7).

#### CR-TOOLSET-010

**qolipchi#1 → qolipchi#2** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** qolipchi#2 to‘plamni katalogda yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/sets` · `POST /v1/mobile/qolip/shared-sets` · `POST /v1/mobile/qolip/product-molds`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_set_names_persist_and_enforce_unique_names_and_access` · qolip_set_names.rs:7](../../../src/http/admin_route_tests/qolip_set_names.rs#L7).

#### CR-TOOLSET-011

**qolipchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** admin#1 to‘plamni katalogda yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/sets` · `POST /v1/mobile/qolip/shared-sets` · `POST /v1/mobile/qolip/product-molds`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_set_names_persist_and_enforce_unique_names_and_access` · qolip_set_names.rs:7](../../../src/http/admin_route_tests/qolip_set_names.rs#L7).

#### CR-TOOLSET-012

**admin#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** qolipchi#1 to‘plamni katalogda yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/sets` · `POST /v1/mobile/qolip/shared-sets` · `POST /v1/mobile/qolip/product-molds`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_set_names_persist_and_enforce_unique_names_and_access` · qolip_set_names.rs:7](../../../src/http/admin_route_tests/qolip_set_names.rs#L7).

#### CR-TOOLSET-013

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** admin#1 to‘plamni katalogda yangilaydi.

**Then** Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/sets` · `POST /v1/mobile/qolip/shared-sets` · `POST /v1/mobile/qolip/product-molds`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_set_names_persist_and_enforce_unique_names_and_access` · qolip_set_names.rs:7](../../../src/http/admin_route_tests/qolip_set_names.rs#L7).

#### CR-TOOLSET-014

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 kiritgan katalogda mahsulot to‘plami bor. Mahsulotni almashtirmasdan set, nom yoki ulashish tahriri.

**When** admin#2 to‘plamni katalogda yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Katalog ruxsati, owner va tarkib tekshiriladi. Tarkib va tanlov qayta yuklanadi. Eski Start tasdig‘iga tayanilmaydi. Yangi set fingerprint bilan A qayta tayyorlik oladi. Umumiy to‘plam boshqa mahsulotga ham ta’sir qiladi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/sets` · `POST /v1/mobile/qolip/shared-sets` · `POST /v1/mobile/qolip/product-molds`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_set_names_persist_and_enforce_unique_names_and_access` · qolip_set_names.rs:7](../../../src/http/admin_route_tests/qolip_set_names.rs#L7).

#### CR-TOOLSET-015

**qolipchi#1 → admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. O‘rtadagi xodim tarkibni o‘zgartirdi.

**When** aparatchi#1 avvalgi tayyorlik bilan Start qilmoqchi.

**Then** Eskirgan fingerprint. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_automatic_start_rejects_disabled_stale_policy_changed_set_and_mixed_input` · qolip_automatic_start.rs:492](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L492).

#### CR-TOOLSET-016

**qolipchi#1 → qolipchi#2 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 kiritgan katalogda mahsulot to‘plami bor. O‘rtadagi xodim tarkibni o‘zgartirdi.

**When** aparatchi#1 avvalgi tayyorlik bilan Start qilmoqchi.

**Then** Eskirgan fingerprint. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolset).

Yaqin test — [`qolip_automatic_start_rejects_disabled_stale_policy_changed_set_and_mixed_input` · qolip_automatic_start.rs:492](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L492).


## REWORK

### Qolipni qayta ishlash va metraj sikli

**Flutter va state** · [`_load` · qolip_reworks_screen.dart:57](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_reworks_screen.dart#L57) · [`initState` · qolip_mileage_sheet.dart:43](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_mileage_sheet.dart#L43) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`qolipSendToRework` · mobile_api_qolip_reworks.dart:187](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L187) · [`qolipMileage` · mobile_api_qolip_reworks.dart:379](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L379) · [`qolipReworks` · mobile_api_qolip_reworks.dart:171](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L171) · [`qolipSendToRework` · mobile_api_qolip_reworks.dart:261](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L261) · [`qolipReturnFromRework` · mobile_api_qolip_reworks.dart:351](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L351) · [`qolipMileage` · mobile_api_qolip_reworks.dart:396](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_reworks.dart#L396) · [`adminProgressBatchCorrect` · mobile_api_admin_progress_qr_declarations_part_04.dart:372](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L372)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/qolip/reworks` · `POST /v1/mobile/qolip/reworks/send` · `POST /v1/mobile/qolip/reworks/return` · `GET /v1/mobile/qolip/mileage` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Router** · [`routes` · core.rs:330](../../../src/http/router/mobile/core.rs#L330) · [`routes` · core.rs:331](../../../src/http/router/mobile/core.rs#L331) · [`routes` · core.rs:332](../../../src/http/router/mobile/core.rs#L332) · [`routes` · core.rs:333](../../../src/http/router/mobile/core.rs#L333) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:226](../../../src/http/router/mobile/admin_route_parts/production.rs#L226)

**Ruxsat** · Q uchun qolip.manage va amaldagi blok/ombor. D admin workspace. G umumiy /qolip ichida GET/HEAD bilan cheklangan.  Bir xil tashrif, warehouse va qaytadigan kodlar tekshiriladi. Hisobga kelib chiqishi ishlab chiqarish bo‘lgan birinchi batch yozuvi kiradi.

**ERP, domen va saqlash** · [`ensure_qolip_access` · support.rs:271](../../../src/http/handlers/qolip/support.rs#L271) · [`accessible_qolip_block` · support.rs:13](../../../src/http/handlers/qolip/support.rs#L13) · [`ensure_qolip_owner_access` · support.rs:71](../../../src/http/handlers/qolip/support.rs#L71) · [`allows` · brigader.rs:157](../../../src/http/router/mobile/brigader.rs#L157) · [`production_source` · mileage.rs:209](../../../src/db/postgres_qolip/mileage.rs#L209) · [`record_new_output_tx` · mileage.rs:224](../../../src/db/postgres_qolip/mileage.rs#L224) · [`correct_output_tx` · mileage.rs:329](../../../src/db/postgres_qolip/mileage.rs#L329) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`send_reworks` · reworks.rs:40](../../../src/http/handlers/qolip/reworks.rs#L40) · [`return_reworks` · reworks.rs:66](../../../src/http/handlers/qolip/reworks.rs#L66) · [`require_qolips_available_for_layout` · service_shared_sets.rs:35](../../../src/core/qolip/service_shared_sets.rs#L35) · [`mileage` · mileage.rs:9](../../../src/http/handlers/qolip/mileage.rs#L9) · [`replay` · reworks.rs:126](../../../src/db/postgres_qolip/reworks.rs#L126) · [`send` · reworks.rs:172](../../../src/db/postgres_qolip/reworks.rs#L172) · [`receive` · reworks.rs:244](../../../src/db/postgres_qolip/reworks.rs#L244) · [`require_order_qolips_available_tx` · rework_availability.rs:7](../../../src/db/postgres_production_map/qolip/rework_availability.rs#L7) · [`begin_cycle_tx` · mileage.rs:23](../../../src/db/postgres_qolip/mileage.rs#L23) · [`capture_session_cycles_tx` · mileage.rs:124](../../../src/db/postgres_qolip/mileage.rs#L124)

**Yaqin testlar** · [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90) · [`rework_shared_mold_blocks_both_products_despite_an_intact_alternate_set` · rework_tests.rs:164](../../../src/core/qolip/rework_tests.rs#L164) · [`rework_preserves_home_stock_and_legacy_identity_without_phantom_return_copies` · rework_tests.rs:232](../../../src/core/qolip/rework_tests.rs#L232) · [`rework_batch_validation_is_atomic_and_retries_recheck_warehouse_scope` · rework_tests.rs:303](../../../src/core/qolip/rework_tests.rs#L303) · [`rework_concurrent_send_only_opens_one_visit` · rework_tests.rs:330](../../../src/core/qolip/rework_tests.rs#L330) · [`qolip_rework_blocks_requirements_for_every_order_until_all_codes_return` · qolip_reworks.rs:50](../../../src/http/admin_route_tests/qolip_reworks.rs#L50) · [`postgres_rework_full_migrations_runtime_role_lifecycle_and_identity_guards` · reworks_tests.rs:124](../../../src/db/postgres_qolip/reworks_tests.rs#L124) · [`test · untracked molds do not display a misleading zero distance` · qolip_qr_mileage_test.dart:177](../../../../accord_mobile_v2/test/qolip_qr_mileage_test.dart#L177) · [`test · a mileage failure preserves QR and copy without inventing zero` · qolip_qr_mileage_test.dart:228](../../../../accord_mobile_v2/test/qolip_qr_mileage_test.dart#L228)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REWORK-001](../operations/11-qolip.md#cr-rework-001) | Q1 → Q1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-REWORK-002](../operations/11-qolip.md#cr-rework-002) | Q1 → Q1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-REWORK-003](../operations/11-qolip.md#cr-rework-003) | Q1 → Q1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-REWORK-004](../operations/11-qolip.md#cr-rework-004) | Q1 → Q1 | CONDITIONAL | CONDITIONAL | CONDITIONAL | CONDITIONAL | COVERED |
| [CR-REWORK-005](../operations/11-qolip.md#cr-rework-005) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REWORK-006](../operations/11-qolip.md#cr-rework-006) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REWORK-007](../operations/11-qolip.md#cr-rework-007) | Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REWORK-008](../operations/11-qolip.md#cr-rework-008) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REWORK-009](../operations/11-qolip.md#cr-rework-009) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REWORK-010](../operations/11-qolip.md#cr-rework-010) | Q1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REWORK-011](../operations/11-qolip.md#cr-rework-011) | Q1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REWORK-012](../operations/11-qolip.md#cr-rework-012) | Q1 → Q2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REWORK-013](../operations/11-qolip.md#cr-rework-013) | Q1 → A1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REWORK-014](../operations/11-qolip.md#cr-rework-014) | Q1 → A1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-REWORK-001

**qolipchi#1 → qolipchi#1** · P0 · COVERED

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Ikki koddan bittasi qaytdi. Bir xil so‘rov takrorlandi.

**When** qolipchi#1 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Birinchi kodda bitta sikl. Ikkinchisi hali tashqarida. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/reworks/return`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rework).

Aniq dalil — [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-REWORK-002

**qolipchi#1 → qolipchi#1** · P0 · COVERED

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Yangi tashrif boshlangan, eski return ID.

**When** qolipchi#1 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Metrajni nolga tushirmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/reworks/return`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rework).

Aniq dalil — [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:138](../../../src/core/qolip/rework_tests.rs#L138). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-REWORK-003

**qolipchi#1 → qolipchi#1** · P0 · COVERED

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuborishdan keyin ombor ruxsati olib qo‘yildi.

**When** qolipchi#1 eski send ni qayta yuboradi.

**Then** Retry ham ruxsatni tekshiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/reworks/send`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rework).

Aniq dalil — [`rework_batch_validation_is_atomic_and_retries_recheck_warehouse_scope` · rework_tests.rs:303](../../../src/core/qolip/rework_tests.rs#L303). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-REWORK-004

**qolipchi#1 → qolipchi#1** · P0 · COVERED

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Bir vaqtda ikki send.

**When** qolipchi#1 ayni kodni parallel yuboradi.

**Then** Bitta ochiq tashrif, ikkinchi so‘rov rad. Qoldiq nusxalanmaydi. Faol tashrif qaytguncha foydalanish to‘xtaydi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/reworks/send`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rework).

Aniq dalil — [`rework_concurrent_send_only_opens_one_visit` · rework_tests.rs:330](../../../src/core/qolip/rework_tests.rs#L330). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-REWORK-005

**qolipchi#1 → qolipchi#2** · P0 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** qolipchi#2 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/reworks/return`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90).

#### CR-REWORK-006

**admin#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** qolipchi#1 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/reworks/return`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90).

#### CR-REWORK-007

**qolipchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** admin#1 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/reworks/return`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90).

#### CR-REWORK-008

**admin#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** admin#1 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/reworks/return`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90).

#### CR-REWORK-009

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 ga ma’lum qolip to‘plami mavjud. Oldingi yuboruvchi yoki yangi mas’ul.

**When** admin#2 qayta ishlashdan tanlangan kodlarni qaytaradi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Qaytishda joriy ombor, ochiq tashrif va kodlar mosligi zarur. Faqat qaytgan qolipning sikli yangilanadi. Barcha kerakli qoliplar qaytmaguncha mahsulot uchun Start blokda qoladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/reworks/return`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90).

#### CR-REWORK-010

**qolipchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Bitta kod tashqarida, mahsulot umumiy setga ulangan. Q1 umumiy Q-A qolipini reworkga yuborgan. Tanlangan mahsulot ITEM-A. ALT-A boshqa to‘liq to‘plamda bor.

**When** A1 ITEM-A uchun yangi bosma Startni so‘raydi.

**Then** QolipInRework sabab Start rad. Ish, checkout va metraj yaratilmaydi. Ikkala mahsulot uchun umumiy qolip talabi saqlanadi. Q-A ni qaytarib, har ikkala mahsulot bo‘yicha tayyorlikni qayta o‘qing.

**Amal ijrochisi** A1 · **Avval** Q-A reworkda · **Keyin** qolip hali reworkda.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_shared_mold_blocks_both_products_despite_an_intact_alternate_set` · rework_tests.rs:164](../../../src/core/qolip/rework_tests.rs#L164) · [`qolip_automatic_start_rework_blocks_every_alternative_until_all_molds_return` · qolip_automatic_start.rs:404](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L404).

#### CR-REWORK-011

**qolipchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Bitta kod tashqarida, mahsulot umumiy setga ulangan. Q1 umumiy Q-A qolipini reworkga yuborgan. Tanlangan mahsulot ITEM-B. ALT-A boshqa to‘liq to‘plamda bor.

**When** A2 ITEM-B uchun yangi bosma Startni so‘raydi.

**Then** QolipInRework sabab Start rad. Ish, checkout va metraj yaratilmaydi. Ikkala mahsulot uchun umumiy qolip talabi saqlanadi. Q-A ni qaytarib, har ikkala mahsulot bo‘yicha tayyorlikni qayta o‘qing.

**Amal ijrochisi** A2 · **Avval** Q-A reworkda · **Keyin** qolip hali reworkda.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_shared_mold_blocks_both_products_despite_an_intact_alternate_set` · rework_tests.rs:164](../../../src/core/qolip/rework_tests.rs#L164) · [`qolip_automatic_start_rework_blocks_every_alternative_until_all_molds_return` · qolip_automatic_start.rs:404](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L404).

#### CR-REWORK-012

**qolipchi#1 → qolipchi#2 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Bitta kod tashqarida, mahsulot umumiy setga ulangan.

**When** aparatchi#1 mahsulotda Start qilmoqchi.

**Then** Butun muqobil to‘plam ham qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_shared_mold_blocks_both_products_despite_an_intact_alternate_set` · rework_tests.rs:164](../../../src/core/qolip/rework_tests.rs#L164) · [`qolip_automatic_start_rework_blocks_every_alternative_until_all_molds_return` · qolip_automatic_start.rs:404](../../../src/http/admin_route_tests/qolip_automatic_start.rs#L404).

#### CR-REWORK-013

**qolipchi#1 → aparatchi#1 → qolipchi#1** · P0 · NOT_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Barchasi qaytdi. A1 bosma batch chiqardi.

**When** qolipchi#1 yangi metrajni o‘qiydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Faqat birinchi haqiqiy ishlab chiqarish hissasi. O‘quv, takror va keyingi WIP harakati yangi hissa bermaydi. batch va code bilan yagona hissa. Keyingi meter tuzatishi tegishli siklga farq bo‘yicha yoziladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/mileage`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REWORK-014

**qolipchi#1 → aparatchi#1 → qolipchi#2** · P0 · NOT_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 ga ma’lum qolip to‘plami mavjud. Barchasi qaytdi. A1 bosma batch chiqardi.

**When** qolipchi#2 yangi metrajni o‘qiydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Faqat birinchi haqiqiy ishlab chiqarish hissasi. O‘quv, takror va keyingi WIP harakati yangi hissa bermaydi. batch va code bilan yagona hissa. Keyingi meter tuzatishi tegishli siklga farq bo‘yicha yoziladi. Q metrajni ko‘radi. Ishlab chiqarish va tuzatish ayni sikl hissasiga yoziladi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/mileage`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rework).

Yaqin test — [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## TOOLSTORE

### Qolip paddoni, arxiv va ma’lumot

**Flutter va state** · [`_act` · qolip_storage_detail.dart:172](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_detail.dart#L172) · [`_restore` · qolip_storage_detail.dart:578](../../../../accord_mobile_v2/lib/src/features/qolip/presentation/qolip_storage_detail.dart#L578) · [`qolipPaddonAction` · mobile_api_qolip_storage.dart:269](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L269) · [`qolipArchiveAction` · mobile_api_qolip_storage.dart:410](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage.dart#L410) · [`qolipSaveInformation` · mobile_api_qolip_product_information.dart:83](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_product_information.dart#L83) · [`_waitQolipStorageRevision` · mobile_api_qolip_storage_watch.dart:112](../../../../accord_mobile_v2/lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart#L112)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/qolip/paddons` · `GET /v1/mobile/qolip/paddons/detail` · `GET /v1/mobile/qolip/paddons/molds` · `GET /v1/mobile/qolip/storage/revision` · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/paddons/qr/print` · `GET /v1/mobile/qolip/archive` · `POST /v1/mobile/qolip/archive/action` · `GET /v1/mobile/qolip/products/information` · `PUT /v1/mobile/qolip/products/information` · `GET /v1/mobile/qolip/products/information/attachment` · `GET /v1/mobile/qolip/paddons/information` · `PUT /v1/mobile/qolip/paddons/information` · `GET /v1/mobile/qolip/paddons/information/attachment` · `GET /v1/mobile/qolip/archive/paddons/information` · `PUT /v1/mobile/qolip/archive/paddons/information` · `GET /v1/mobile/qolip/archive/paddons/information/attachment`

**Router** · [`routes` · core.rs:302](../../../src/http/router/mobile/core.rs#L302) · [`routes` · core.rs:323](../../../src/http/router/mobile/core.rs#L323) · [`routes` · core.rs:324](../../../src/http/router/mobile/core.rs#L324) · [`routes` · core.rs:328](../../../src/http/router/mobile/core.rs#L328) · [`routes` · core.rs:325](../../../src/http/router/mobile/core.rs#L325) · [`routes` · core.rs:326](../../../src/http/router/mobile/core.rs#L326) · [`routes` · core.rs:327](../../../src/http/router/mobile/core.rs#L327) · [`routes` · core.rs:329](../../../src/http/router/mobile/core.rs#L329) · [`routes` · core.rs:290](../../../src/http/router/mobile/core.rs#L290) · [`routes` · core.rs:296](../../../src/http/router/mobile/core.rs#L296) · [`routes` · core.rs:304](../../../src/http/router/mobile/core.rs#L304) · [`routes` · core.rs:310](../../../src/http/router/mobile/core.rs#L310) · [`routes` · core.rs:314](../../../src/http/router/mobile/core.rs#L314) · [`routes` · core.rs:320](../../../src/http/router/mobile/core.rs#L320)

**Ruxsat** · Q uchun qolip.manage va amaldagi blok/ombor. D admin workspace. G umumiy /qolip ichida GET/HEAD bilan cheklangan.  Barcha qatnashgan omborlar va owner qayta tekshiriladi. Qolip paddoni ishlab chiqarish WIP paddonidan mustaqil.

**ERP, domen va saqlash** · [`ensure_qolip_access` · support.rs:271](../../../src/http/handlers/qolip/support.rs#L271) · [`accessible_qolip_block` · support.rs:13](../../../src/http/handlers/qolip/support.rs#L13) · [`ensure_qolip_owner_access` · support.rs:71](../../../src/http/handlers/qolip/support.rs#L71) · [`allows` · brigader.rs:157](../../../src/http/router/mobile/brigader.rs#L157) · [`check_available` · actions.rs:15](../../../src/db/postgres_qolip/paddons/actions.rs#L15) · [`action` · paddons.rs:122](../../../src/http/handlers/qolip/paddons.rs#L122) · [`storage_revision` · paddons.rs:10](../../../src/http/handlers/qolip/paddons.rs#L10) · [`action` · paddons.rs:99](../../../src/http/handlers/qolip/paddons.rs#L99) · [`paddon_qr_print` · paddons.rs:146](../../../src/http/handlers/qolip/paddons.rs#L146) · [`authorize_product` · product_information.rs:41](../../../src/http/handlers/qolip/product_information.rs#L41) · [`authorize_paddon` · product_information.rs:98](../../../src/http/handlers/qolip/product_information.rs#L98) · [`parse_edit` · product_information.rs:247](../../../src/http/handlers/qolip/product_information.rs#L247) · [`product_information` · product_information.rs:9](../../../src/core/qolip/product_information.rs#L9) · [`action` · actions.rs:42](../../../src/db/postgres_qolip/paddons/actions.rs#L42) · [`paddon_action` · actions.rs:116](../../../src/db/postgres_qolip/paddons/actions.rs#L116) · [`paddon_action` · actions.rs:200](../../../src/db/postgres_qolip/paddons/actions.rs#L200) · [`archive_action` · archive.rs:16](../../../src/db/postgres_qolip/paddons/archive.rs#L16) · [`save` · product_information.rs:99](../../../src/db/postgres_qolip/product_information.rs#L99)

**Yaqin testlar** · [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135) · [`postgres_standalone_archive_is_atomic_and_reversible` · tests.rs:305](../../../src/db/postgres_qolip/paddons/tests.rs#L305) · [`postgres_concurrent_paddon_membership_and_idempotent_creation` · tests.rs:386](../../../src/db/postgres_qolip/paddons/tests.rs#L386) · [`postgres_delete_only_empty_paddons_and_preserve_history` · tests.rs:455](../../../src/db/postgres_qolip/paddons/tests.rs#L455) · [`test · archived locked pallet restores without unlocking or editing` · qolip_storage_test.dart:548](../../../../accord_mobile_v2/test/qolip_storage_test.dart#L548) · [`test · old pallet archive visit cannot restore a newer visit` · qolip_storage_test.dart:597](../../../../accord_mobile_v2/test/qolip_storage_test.dart#L597) · [`test · printing uses scoped mold pallet endpoint without lifecycle writes` · qolip_paddon_print_api_test.dart:194](../../../../accord_mobile_v2/test/qolip_paddon_print_api_test.dart#L194) · [`qolip_catalog_postgres_pages_match_visible_inventory_and_details_are_unbounded` · qolip_catalog.rs:333](../../../tests/qolip_catalog.rs#L333) · [`test · qolipchi attaches a file to an unavailable product and reopens it` · qolip_product_information_test.dart:79](../../../../accord_mobile_v2/test/qolip_product_information_test.dart#L79) · [`test · a locked paddon can save and reopen its own information` · qolip_storage_test.dart:106](../../../../accord_mobile_v2/test/qolip_storage_test.dart#L106)

**Yozma asos** · [`qolip-paddons-and-archive` · qolip-paddons-and-archive.md:3](../../../docs/qolip-paddons-and-archive.md#L3)

**Obyektlar** · fizik qolip, warehouse, worker, checkout, komplekt va metraj.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TOOLSTORE-001](../operations/11-qolip.md#cr-toolstore-001) | Q1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-002](../operations/11-qolip.md#cr-toolstore-002) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-003](../operations/11-qolip.md#cr-toolstore-003) | Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-004](../operations/11-qolip.md#cr-toolstore-004) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-005](../operations/11-qolip.md#cr-toolstore-005) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-006](../operations/11-qolip.md#cr-toolstore-006) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-007](../operations/11-qolip.md#cr-toolstore-007) | A1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-008](../operations/11-qolip.md#cr-toolstore-008) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-009](../operations/11-qolip.md#cr-toolstore-009) | Q1 → Q2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-010](../operations/11-qolip.md#cr-toolstore-010) | Q1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTORE-011](../operations/11-qolip.md#cr-toolstore-011) | Q1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TOOLSTORE-012](../operations/11-qolip.md#cr-toolstore-012) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTORE-013](../operations/11-qolip.md#cr-toolstore-013) | Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TOOLSTORE-014](../operations/11-qolip.md#cr-toolstore-014) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-TOOLSTORE-001

**qolipchi#1 → qolipchi#1** · P1 · NOT_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** qolipchi#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-002

**qolipchi#1 → qolipchi#2** · P1 · NOT_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** qolipchi#2 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-003

**qolipchi#1 → admin#1** · P1 · NOT_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** admin#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-004

**admin#1 → qolipchi#1** · P1 · NOT_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** qolipchi#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-005

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** admin#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-006

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 saqlash katalogida fizik qolip yaratgan. Mavjud qoldiq va barcha manzillarga ruxsat, dolzarb versiya.

**When** admin#2 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Oldingi xodimning request_id qiymati joriy xodim ruxsati o‘rnini bosmaydi. Bitta tranzaksiyada saqlash holati, tarix va revision yangilanadi. Qayta yuborish ikkinchi ko‘chirish yaratmaydi. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-007

**aparatchi#1 → qolipchi#1** · P1 · NOT_COVERED

**Given** aparatchi#1 saqlash katalogida fizik qolip yaratgan. Qolip foydalanishda, tashqi qayta ishlashda yoki custody mos emas.

**When** qolipchi#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Band vositani yana bir paddonga chiqarish taqiqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-008

**aparatchi#1 → admin#1** · P1 · NOT_COVERED

**Given** aparatchi#1 saqlash katalogida fizik qolip yaratgan. Qolip foydalanishda, tashqi qayta ishlashda yoki custody mos emas.

**When** admin#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Band vositani yana bir paddonga chiqarish taqiqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-009

**qolipchi#1 → qolipchi#2** · P1 · NOT_COVERED

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Qolip foydalanishda, tashqi qayta ishlashda yoki custody mos emas.

**When** qolipchi#2 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Band vositani yana bir paddonga chiqarish taqiqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-010

**qolipchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. A arxivdan restore POST qilmoqda.

**When** aparatchi#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** Yot rolga 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29).

#### CR-TOOLSTORE-011

**qolipchi#1 → brigader#1** · P1 · NOT_COVERED

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. G arxivni POST bilan o‘zgartirmoqda.

**When** brigader#1 arxivlash, tiklash yoki paddonga biriktirishni so‘raydi.

**Then** O‘qish huquqi bilan yozolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/qolip/paddons/action` · `POST /v1/mobile/qolip/archive/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_paddon_and_archive_routes_deny_unrelated_roles` · qolip_paddon_access.rs:29](../../../src/http/admin_route_tests/qolip_paddon_access.rs#L29) · [`postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots` · tests.rs:135](../../../src/db/postgres_qolip/paddons/tests.rs#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TOOLSTORE-012

**qolipchi#1 → qolipchi#2** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Katalogdagi ma’lumot yoki biriktirilgan fayl.

**When** qolipchi#2 ma’lumotni o‘qiydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Mahsulot, paddon yoki arxivdagi egaga kirish talab qilinadi. Ma’lumot tegishli obyektda. Qoldiq hamda sessionga ta’sir yo‘q. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/products/information` · `PUT /v1/mobile/qolip/products/information` · `GET /v1/mobile/qolip/paddons/information` · `PUT /v1/mobile/qolip/paddons/information` · `GET /v1/mobile/qolip/archive/paddons/information` · `PUT /v1/mobile/qolip/archive/paddons/information`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_catalog_postgres_pages_match_visible_inventory_and_details_are_unbounded` · qolip_catalog.rs:333](../../../tests/qolip_catalog.rs#L333).

#### CR-TOOLSTORE-013

**qolipchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** qolipchi#1 saqlash katalogida fizik qolip yaratgan. Katalogdagi ma’lumot yoki biriktirilgan fayl.

**When** admin#1 ma’lumotni o‘qiydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Mahsulot, paddon yoki arxivdagi egaga kirish talab qilinadi. Ma’lumot tegishli obyektda. Qoldiq hamda sessionga ta’sir yo‘q. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/products/information` · `PUT /v1/mobile/qolip/products/information` · `GET /v1/mobile/qolip/paddons/information` · `PUT /v1/mobile/qolip/paddons/information` · `GET /v1/mobile/qolip/archive/paddons/information` · `PUT /v1/mobile/qolip/archive/paddons/information`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_catalog_postgres_pages_match_visible_inventory_and_details_are_unbounded` · qolip_catalog.rs:333](../../../tests/qolip_catalog.rs#L333).

#### CR-TOOLSTORE-014

**admin#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q48](../open-questions/README.md#q48)

**Given** admin#1 saqlash katalogida fizik qolip yaratgan. Katalogdagi ma’lumot yoki biriktirilgan fayl.

**When** qolipchi#1 ma’lumotni o‘qiydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q48). Tekshiriladigan kod natijasi — Mahsulot, paddon yoki arxivdagi egaga kirish talab qilinadi. Ma’lumot tegishli obyektda. Qoldiq hamda sessionga ta’sir yo‘q. Q yoki D katalogni yangilaydi. Arxivlangan vosita Start tanloviga kirmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/qolip/products/information` · `PUT /v1/mobile/qolip/products/information` · `GET /v1/mobile/qolip/paddons/information` · `PUT /v1/mobile/qolip/paddons/information` · `GET /v1/mobile/qolip/archive/paddons/information` · `PUT /v1/mobile/qolip/archive/paddons/information`

**Talab asosi** · Ochiq qaror Q48. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#toolstore).

Yaqin test — [`qolip_catalog_postgres_pages_match_visible_inventory_and_details_are_unbounded` · qolip_catalog.rs:333](../../../tests/qolip_catalog.rs#L333).
