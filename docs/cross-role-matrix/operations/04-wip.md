# Wip

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [QR orqali order kontekstini tayyorlash](../operations/04-wip.md#boot) | 13 | 0 | 1 | 12 | 0 | 0 | 0 |
| [Bosqichlar orasida WIP va QR da’vosi](../operations/04-wip.md#wip) | 22 | 3 | 3 | 16 | 0 | 0 | 3 |
| [Opening WIP va birinchi qabul](../operations/04-wip.md#opening) | 14 | 1 | 2 | 11 | 0 | 0 | 1 |
| [Opening WIP bekor qilish](../operations/04-wip.md#void) | 19 | 1 | 6 | 12 | 0 | 0 | 1 |
| [Ikki kirimni birlashtirish](../operations/04-wip.md#merge) | 19 | 5 | 0 | 14 | 0 | 0 | 5 |
| [Oxirgi ulanmani qaytarish va qayta o‘rnatish](../operations/04-wip.md#spliceback) | 6 | 0 | 1 | 5 | 0 | 0 | 0 |
| [Laminatsiya qoldig‘i, yangi QR va qayta skan](../operations/04-wip.md#remainder) | 14 | 0 | 2 | 12 | 0 | 0 | 0 |
| [QR pasporti va avlodlar tarixi](../operations/04-wip.md#passport) | 20 | 0 | 0 | 20 | 0 | 0 | 0 |
| [O‘lchov tuzatish](../operations/04-wip.md#correct) | 21 | 3 | 0 | 18 | 0 | 0 | 3 |
| [Boshqa xodimning WIP QRini qayta chop etish](../operations/04-wip.md#reprint) | 13 | 0 | 0 | 13 | 0 | 0 | 0 |
| [Kunlik ish, master jamoasi va oldingi smena tarixi](../operations/04-wip.md#daily) | 11 | 4 | 0 | 7 | 0 | 0 | 4 |
| [Ishlab chiqarish statistikasi va qatnashchilar](../operations/04-wip.md#output) | 24 | 0 | 6 | 18 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## BOOT

### QR orqali order kontekstini tayyorlash

**Flutter va state** · [`_liveAllowsScanControl` · scan_bootstrap.dart:12](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/scan_bootstrap.dart#L12) · [`adminOrderScanBootstrap` · mobile_api_admin_order_scan_bootstrap.dart:364](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_scan_bootstrap.dart#L364)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Router** · [`production_routes` · production.rs:130](../../../src/http/router/mobile/admin_route_parts/production.rs#L130)

**Ruxsat** · Admin/map read yoki mos vakolat va biriktirilgan canonical apparat. Auth scope tarkibi actor, IDlar va capabilitylarga bog‘liq.

**ERP, domen va saqlash** · [`authorization_scope` · order_scan_bootstrap.rs:387](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L387) · [`authorization_scope` · order_scan_bootstrap.rs:404](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L404) · [`order_scan_bootstrap` · order_scan_bootstrap.rs:13](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L13) · [`production_map_order_scan_bootstrap` · order_scan_bootstrap.rs:48](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L48) · [`production_map_queue_action` · queue_actions.rs:171](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L171) · [`apparatus_queue_states` · maps.rs:313](../../../src/db/postgres_production_map_parts/maps.rs#L313) · [`progress_batch_by_qr` · queue_action_logs_for_orders.rs:124](../../../src/db/postgres_production_map_parts/queue_action_logs_for_orders.rs#L124)

**Yaqin testlar** · [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640) · [`prepare_qr_domain_denials_match_existing_lookup_and_return_no_partial_context` · order_scan_bootstrap.rs:1688](../../../tests/order_scan_bootstrap.rs#L1688) · [`bootstrap_matches_three_legacy_requests_and_reports_cold_warm_bytes_without_writes` · order_scan_bootstrap.rs:604](../../../tests/order_scan_bootstrap.rs#L604) · [`oversized_section_is_bounded_and_preserves_the_control_and_other_section` · order_scan_bootstrap.rs:1302](../../../tests/order_scan_bootstrap.rs#L1302) · [`prepare_extra_sections_run_in_parallel_and_reauthenticate_after_reads` · order_scan_bootstrap.rs:1975](../../../tests/order_scan_bootstrap.rs#L1975)

**Yozma asos** · [`order-scan-bootstrap` · order-scan-bootstrap.md:1](../../../docs/order-scan-bootstrap.md#L1)

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-BOOT-001](../operations/04-wip.md#cr-boot-001) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-002](../operations/04-wip.md#cr-boot-002) | A1 → A2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-003](../operations/04-wip.md#cr-boot-003) | A1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-004](../operations/04-wip.md#cr-boot-004) | R1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-005](../operations/04-wip.md#cr-boot-005) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-006](../operations/04-wip.md#cr-boot-006) | R1 → R2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-007](../operations/04-wip.md#cr-boot-007) | D1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-008](../operations/04-wip.md#cr-boot-008) | D1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-009](../operations/04-wip.md#cr-boot-009) | G1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-010](../operations/04-wip.md#cr-boot-010) | G1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-011](../operations/04-wip.md#cr-boot-011) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BOOT-012](../operations/04-wip.md#cr-boot-012) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOOT-013](../operations/04-wip.md#cr-boot-013) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-BOOT-001

**aparatchi#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** aparatchi#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-002

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED

**Given** aparatchi#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#2 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-003

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** aparatchi#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-004

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** rezka_master#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-005

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** rezka_master#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-006

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED

**Given** rezka_master#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#2 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-007

**admin#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** admin#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-008

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-009

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** brigader#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-010

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** brigader#1 ning orderi va fizik QR bor. Map va rolga mos bo‘limlar so‘raladi.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Boshqa bosqich haqida o‘qish barcha bo‘limlarga ruxsat bermaydi. Control va ruxsat berilgan qismlar qaytadi. O‘qish Start qilmaydi va WIP ni band qilmaydi. Ishchi order, apparat va aktual scope bo‘yicha tasdiqlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-011

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ning orderi va fizik QR bor. So‘rov davomida sessiya yoki apparat vakolati bekor qilindi.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** To‘plam discard qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911).

#### CR-BOOT-012

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** rezka_master#1 ning orderi va fizik QR bor. Operator uskunasi doirasida bo‘lmagan order yoki so‘ralgan apparat doiradan tashqari.

**When** aparatchi#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Aniq sabab — so‘ralgan uskunaga biriktirish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOOT-013

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** aparatchi#1 ning orderi va fizik QR bor. Operator uskunasi doirasida bo‘lmagan order yoki so‘ralgan apparat doiradan tashqari.

**When** rezka_master#1 skanerda tayyorlash so‘rovini yuboradi.

**Then** Aniq sabab — so‘ralgan uskunaga biriktirish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. order-scan-bootstrap. [Yo‘l va funksiyalar](#boot).

Yaqin test — [`session_assignment_and_capability_revocation_during_reads_discard_the_bundle` · order_scan_bootstrap.rs:911](../../../tests/order_scan_bootstrap.rs#L911) · [`prepare_progress_matches_scoped_active_lookup_without_starting_or_consuming` · order_scan_bootstrap.rs:1640](../../../tests/order_scan_bootstrap.rs#L1640). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## WIP

### Bosqichlar orasida WIP va QR da’vosi

**Flutter va state** · [`_checkWorkerWipScan` · wip_scan.dart:570](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_scan.dart#L570) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminProgressQrLookup` · mobile_api_admin_progress_qr_declarations_part_04.dart:69](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L69)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:218](../../../src/http/router/mobile/admin_route_parts/production.rs#L218) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · Lookup uchun scopeda canonical apparat, R uchun order scope. Band qilish queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`production_map_progress_qr_lookup` · progress_qr.rs:102](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L102) · [`build_started_progress` · build_started_progress.rs:73](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L73) · [`resolve_wip_input_route_projected` · wip_route.rs:192](../../../src/core/production_map/wip_route.rs#L192) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`resolve_wip_input_route_projected` · wip_route.rs:80](../../../src/core/production_map/wip_route.rs#L80) · [`resolve_wip_input_route_projected` · wip_route.rs:245](../../../src/core/production_map/wip_route.rs#L245) · [`validate_map_wip_routes` · wip_route.rs:304](../../../src/core/production_map/wip_route.rs#L304) · [`production_map_progress_qr_lookup` · progress_qr.rs:24](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L24) · [`production_map_progress_qr_lookup` · progress_qr.rs:137](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L137) · [`progress_batch_for_qr` · service_progress.rs:68](../../../src/core/production_map/progress_session/service_progress.rs#L68) · [`validate_wip_route_claim_tx` · validate_wip_route_claim_tx.rs:1](../../../src/db/postgres_production_map/stage_execution_parts/validate_wip_route_claim_tx.rs#L1) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204) · [`downstream_start_requires_qr_payload_not_only_progress_batch_id` · service_flow.rs:5289](../../../src/core/production_map/tests/service_flow.rs#L5289) · [`old_destination_two_alternative_workers_cannot_claim_the_same_roll` · service_flow_wip_route_continuity.rs:711](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L711) · [`repeated_canonical_destination_cannot_choose_an_occurrence` · wip_route_tests.rs:110](../../../src/core/production_map/wip_route_tests.rs#L110) · [`claimed_route_pin_is_not_replaced_by_a_later_equivalent_machine` · wip_route_tests.rs:187](../../../src/core/production_map/wip_route_tests.rs#L187) · [`route_save_guard_allows_safe_conversion_and_rejects_orphaning` · wip_route_tests.rs:154](../../../src/core/production_map/wip_route_tests.rs#L154) · [`worker_progress_qr_checks_global_freeze_before_downstream_route` · progress_qr_order_control.rs:13](../../../src/http/admin_route_tests/progress_qr_order_control.rs#L13)

**Yozma asos** · [`wip-route-continuity` · wip-route-continuity.md:1](../../../docs/wip-route-continuity.md#L1)

**Bog‘liq qadam** · [QR orqali order kontekstini tayyorlash](../operations/04-wip.md#boot)

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-WIP-001](../operations/04-wip.md#cr-wip-001) | A1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WIP-002](../operations/04-wip.md#cr-wip-002) | A1 → A2 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WIP-003](../operations/04-wip.md#cr-wip-003) | A1 → R1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WIP-004](../operations/04-wip.md#cr-wip-004) | R1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-005](../operations/04-wip.md#cr-wip-005) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-006](../operations/04-wip.md#cr-wip-006) | R1 → R2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-007](../operations/04-wip.md#cr-wip-007) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-WIP-008](../operations/04-wip.md#cr-wip-008) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-WIP-009](../operations/04-wip.md#cr-wip-009) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-010](../operations/04-wip.md#cr-wip-010) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-011](../operations/04-wip.md#cr-wip-011) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-012](../operations/04-wip.md#cr-wip-012) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-013](../operations/04-wip.md#cr-wip-013) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-014](../operations/04-wip.md#cr-wip-014) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-015](../operations/04-wip.md#cr-wip-015) | A1 → A2 | CONDITIONAL | CONDITIONAL | CONDITIONAL | CONDITIONAL | COVERED |
| [CR-WIP-016](../operations/04-wip.md#cr-wip-016) | A1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-017](../operations/04-wip.md#cr-wip-017) | R1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-018](../operations/04-wip.md#cr-wip-018) | R1 → R2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-019](../operations/04-wip.md#cr-wip-019) | A1 → R1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-020](../operations/04-wip.md#cr-wip-020) | A1 → R1 → A2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-021](../operations/04-wip.md#cr-wip-021) | A1 → A2 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WIP-022](../operations/04-wip.md#cr-wip-022) | R1 → A1 → R2 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-WIP-001

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Bir shaxs ikkala uskunaga biriktirilgan.

**When** aparatchi#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Ikkala bosqich actor bir xil bo‘lsa ham manba ajraladi. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda aparatchi#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899).

#### CR-WIP-002

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Bosma yoki laminatsiyadan Cut ga yaroqli yo‘nalish.

**When** aparatchi#2 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Berilgan shartlarda ruxsat. Ishlab chiqaruvchi va qabul qiluvchi teng bo‘lishi shart emas. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda aparatchi#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`fixture_with_store` · rezka_wip_completion_waste.rs:144](../../../tests/rezka_wip_completion_waste.rs#L144) · [`repeated_cut_apparatus_old_qr_starts_only_at_the_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:458](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L458).

#### CR-WIP-003

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Bosma yoki laminatsiyadan Cut ga yaroqli yo‘nalish.

**When** rezka_master#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Berilgan shartlarda ruxsat. Ishlab chiqaruvchi va qabul qiluvchi teng bo‘lishi shart emas. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda aparatchi#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`fixture_with_store` · rezka_wip_completion_waste.rs:144](../../../tests/rezka_wip_completion_waste.rs#L144) · [`repeated_cut_apparatus_old_qr_starts_only_at_the_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:458](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L458).

#### CR-WIP-004

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Rezka oraliq bosqich bo‘lsa va keyingi bosqich mos bo‘lsa. R qabul qilganda keyingi bosqich ham Cut.

**When** aparatchi#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Final mahsulotda bu o‘tish yo‘q. Takror apparatda stage_node_id muhim. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda rezka_master#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-005

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Rezka oraliq bosqich bo‘lsa va keyingi bosqich mos bo‘lsa. R qabul qilganda keyingi bosqich ham Cut.

**When** rezka_master#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Final mahsulotda bu o‘tish yo‘q. Takror apparatda stage_node_id muhim. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda rezka_master#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Rezka oraliq bosqich bo‘lsa va keyingi bosqich mos bo‘lsa. R qabul qilganda keyingi bosqich ham Cut.

**When** rezka_master#2 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Final mahsulotda bu o‘tish yo‘q. Takror apparatda stage_node_id muhim. Lookup faqat o‘qiydi. Start inputni InUse qiladi, used_by_session_id, apparat va yo‘l bosqichi saqlanadi. Producer tarixda rezka_master#1. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-007

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Jo‘natilgan progress_batch_id boshqa QRga tegishli.

**When** aparatchi#1 nomos batch va QR bilan Start qiladi.

**Then** Aralash identifikatorlar qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#wip).

Aniq dalil — [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-WIP-008

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. QR yo‘q, faqat batch_id.

**When** aparatchi#1 faqat batch_id bilan downstream Start qiladi.

**Then** Fizik dalil talab qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#wip).

Aniq dalil — [`downstream_start_requires_qr_payload_not_only_progress_batch_id` · service_flow.rs:5289](../../../src/core/production_map/tests/service_flow.rs#L5289). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-WIP-009

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** aparatchi#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-010

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** aparatchi#2 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-011

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** rezka_master#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-012

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** aparatchi#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-013

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** rezka_master#1 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-014

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Kirimni boshqa sessiya bandlagan yoki ishlatgan. Eski yo‘l yana taklif qilingan.

**When** rezka_master#2 avval scoped lookup, so‘ng original QR bilan Start qiladi.

**Then** Amaldagi owner va revision tekshiriladi. Yo‘lni tahrirlash eski sarfni ochmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-015

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Bu qatorda ikkala xodim ham bitta kirish ruloniga da’vogar. Ikki boshqa muqobil uskuna va bir QR.

**When** A1 va A2 bir vaqtning o‘zida ikkita Cut apparatida bitta QRni band qiladi.

**Then** Bitta Start yutadi. Bitta InUse, faqat yutgan stage_node_id saqlanadi. QR saqlanadi, ikkinchi yozuv yo‘q. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A1+A2 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#wip).

Aniq dalil — [`old_destination_two_alternative_workers_cannot_claim_the_same_roll` · service_flow_wip_route_continuity.rs:711](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L711). Ikkita muqobil apparat, bitta QR. [Bajarildi · E01](../test-coverage/runs.md).

#### CR-WIP-016

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Ikkita mos muqobil Cut va bitta QR. Ikkala shaxs raqobatchi.

**When** aparatchi#1 va rezka_master#1 ayni rulonni parallel Start qiladi.

**Then** Rolga qarab navbatni yutish kafolati yo‘q. Faqat bitta commit va bitta claim. Ikkinchisi qayta o‘qiydi. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A1+R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-017

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Ikkita mos muqobil Cut va bitta QR. Ikkala shaxs raqobatchi.

**When** rezka_master#1 va aparatchi#1 ayni rulonni parallel Start qiladi.

**Then** Rolga qarab navbatni yutish kafolati yo‘q. Faqat bitta commit va bitta claim. Ikkinchisi qayta o‘qiydi. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1+A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-018

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Ikkita mos muqobil Cut va bitta QR. Ikkala shaxs raqobatchi.

**When** rezka_master#1 va rezka_master#2 ayni rulonni parallel Start qiladi.

**Then** Rolga qarab navbatni yutish kafolati yo‘q. Faqat bitta commit va bitta claim. Ikkinchisi qayta o‘qiydi. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1+R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899) · [`downstream_start_rejects_mismatched_progress_batch_id_and_qr` · service_flow.rs:5204](../../../src/core/production_map/tests/service_flow.rs#L5204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-019

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Uchta qonuniy, ketma-ket bosqich. Cut faqat mos joyda.

**When** rezka_master#1 kirimni qayta ishlab yangi WIP chiqaradi. aparatchi#1 aynan yangi QR asosida Start qiladi.

**Then** Har keyingi actor oldingi output QRini ishlatadi. Ildiz va yangi IDlar lineage orqali bog‘liq. Birinchi QR qayta sarflanmaydi. Yakuniy mahsulot bo‘lsa yangi claim rad. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-020

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Uchta qonuniy, ketma-ket bosqich. Cut faqat mos joyda.

**When** rezka_master#1 kirimni qayta ishlab yangi WIP chiqaradi. aparatchi#2 aynan yangi QR asosida Start qiladi.

**Then** Har keyingi actor oldingi output QRini ishlatadi. Ildiz va yangi IDlar lineage orqali bog‘liq. Birinchi QR qayta sarflanmaydi. Yakuniy mahsulot bo‘lsa yangi claim rad. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-021

**aparatchi#1 → aparatchi#2 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Uchta qonuniy, ketma-ket bosqich. Cut faqat mos joyda.

**When** aparatchi#2 kirimni qayta ishlab yangi WIP chiqaradi. rezka_master#1 aynan yangi QR asosida Start qiladi.

**Then** Har keyingi actor oldingi output QRini ishlatadi. Ildiz va yangi IDlar lineage orqali bog‘liq. Birinchi QR qayta sarflanmaydi. Yakuniy mahsulot bo‘lsa yangi claim rad. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WIP-022

**rezka_master#1 → aparatchi#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ning oldingi bosqichdan Waiting ruloni bor. Qabul uchun keyingi qonuniy apparatga biriktirish talab qilinadi. Uchta qonuniy, ketma-ket bosqich. Cut faqat mos joyda.

**When** aparatchi#1 kirimni qayta ishlab yangi WIP chiqaradi. rezka_master#2 aynan yangi QR asosida Start qiladi.

**Then** Har keyingi actor oldingi output QRini ishlatadi. Ildiz va yangi IDlar lineage orqali bog‘liq. Birinchi QR qayta sarflanmaydi. Yakuniy mahsulot bo‘lsa yangi claim rad. Complete bosqichida asl kirim Processed, yangi WIP manba bilan bog‘lanadi. Bir QR ni qayta bandlab bo‘lmaydi.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. wip-route-continuity. [Yo‘l va funksiyalar](#wip).

Yaqin test — [`downstream_output_processes_input_batch_and_links_new_wip_batch` · service_flow.rs:4899](../../../src/core/production_map/tests/service_flow.rs#L4899). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## OPENING

### Opening WIP va birinchi qabul

**Flutter va state** · [`_loadInputProgressBatches` · read_only_sheet.dart:3641](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3641) · [`_loadInputProgressBatches` · read_only_sheet.dart:3659](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3659) · [`_identifyWorkerWip` · wip_scan.dart:40](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_scan.dart#L40) · [`adminOpeningWipCandidates` · mobile_api_admin_opening_wip_declarations_part_02.dart:233](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L233) · [`_submit` · opening_wip_wizard.dart:662](../../../../accord_mobile_v2/lib/src/features/production/presentation/opening_wip/opening_wip_wizard.dart#L662) · [`_checkWorkerWipScan` · wip_scan.dart:575](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_scan.dart#L575) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminCreateOpeningWip` · mobile_api_admin_opening_wip_declarations_part_02.dart:14](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L14) · [`adminLookupOpeningWip` · mobile_api_admin_opening_wip_declarations_part_02.dart:184](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L184) · [`adminOpeningWipRecords` · mobile_api_admin_opening_wip_declarations_part_02.dart:63](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L63)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/opening-wip` · `GET /v1/mobile/admin/production-maps/opening-wip` · `POST /v1/mobile/admin/production-maps/opening-wip/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:62](../../../src/http/router/mobile/admin_route_parts/production.rs#L62) · [`production_routes` · production.rs:70](../../../src/http/router/mobile/admin_route_parts/production.rs#L70) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · AdminAccess yoki ProductionMapManage. Standart D va G. S xaritani ko‘rishi bilan boshqaruvni olmaydi. Yaratish D/G. GET uchun order scope. Maxsus POST lookup R allowlistida yo‘q.

**ERP, domen va saqlash** · [`production_map_opening_wip_lookup` · opening_wip.rs:247](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L247) · [`allows` · rezka_master.rs:86](../../../src/http/router/mobile/rezka_master.rs#L86) · [`build_started_progress` · build_started_progress.rs:78](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L78) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`production_map_opening_wip` · opening_wip.rs:69](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L69) · [`create_opening_wip` · service_opening_wip.rs:10](../../../src/core/production_map/service_opening_wip.rs#L10) · [`create_opening_wip` · service_opening_wip.rs:96](../../../src/core/production_map/service_opening_wip.rs#L96) · [`normalize_opening_wip_input` · service_opening_wip.rs:278](../../../src/core/production_map/service_opening_wip.rs#L278) · [`production_map_opening_wip_print` · opening_wip.rs:161](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L161) · [`production_map_opening_wip_lookup` · opening_wip.rs:282](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L282) · [`production_map_opening_wip_qr_report` · opening_wip.rs:368](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L368) · [`allows` · rezka_master.rs:28](../../../src/http/router/mobile/rezka_master.rs#L28) · [`opening_wip_target_stage` · service_opening_wip.rs:245](../../../src/core/production_map/service_opening_wip.rs#L245) · [`insert_opening_wip_batch_tx` · opening_wip_helpers.rs:428](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L428) · [`SQL · 0079_opening_wip` · 0079_opening_wip.sql:1](../../../migrations/postgres/0079_opening_wip.sql#L1) · [`load_opening_wip_batch_tx` · opening_wip_helpers.rs:153](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L153) · [`snapshot_order_action_control` · snapshot_order_action_control.rs:103](../../../src/core/production_map/queue/service_parts/snapshot_order_action_control.rs#L103) · [`allows` · rezka_master.rs:109](../../../src/http/router/mobile/rezka_master.rs#L109) · [`production_map_opening_wip_lookup` · opening_wip.rs:271](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L271) · [`create_opening_wip` · service_opening_wip.rs:95](../../../src/core/production_map/service_opening_wip.rs#L95) · [`opening_wip_fingerprint` · service_opening_wip.rs:360](../../../src/core/production_map/service_opening_wip.rs#L360) · [`routes` · mobile.rs:27](../../../src/http/router/mobile.rs#L27) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`enforce_scope` · brigader.rs:43](../../../src/http/router/mobile/brigader.rs#L43)

**Yaqin testlar** · [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464) · [`opening_wip_source_allows_each_legal_next_stage_alternative` · opening_wip.rs:620](../../../src/core/production_map/tests/opening_wip.rs#L620) · [`strict_queue_rejects_opening_wip_outside_sequence_head` · opening_wip.rs:126](../../../src/core/production_map/tests/opening_wip.rs#L126) · [`opening_wip_requires_roll_passport_metrics_for_entry_operation` · opening_wip.rs:262](../../../src/core/production_map/tests/opening_wip.rs#L262) · [`opening_wip_rejects_non_entry_apparatus_and_started_order` · opening_wip.rs:404](../../../src/core/production_map/tests/opening_wip.rs#L404) · [`opening_wip_idempotency_conflict_fails_closed` · opening_wip.rs:439](../../../src/core/production_map/tests/opening_wip.rs#L439) · [`test · serializes the complete Opening WIP roll passport` · admin_opening_wip_api_test.dart:29](../../../../accord_mobile_v2/test/admin_opening_wip_api_test.dart#L29) · [`mixed_opening_and_production_wip_accept_either_without_consuming_the_other` · opening_wip.rs:941](../../../src/core/production_map/tests/opening_wip.rs#L941) · [`mixed_opening_and_production_wip_accept_either_without_consuming_the_other` · opening_wip.rs:978](../../../src/core/production_map/tests/opening_wip.rs#L978)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [QR orqali order kontekstini tayyorlash](../operations/04-wip.md#boot)

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-OPENING-001](../operations/04-wip.md#cr-opening-001) | D1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-002](../operations/04-wip.md#cr-opening-002) | G1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-003](../operations/04-wip.md#cr-opening-003) | D1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-OPENING-004](../operations/04-wip.md#cr-opening-004) | G1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-OPENING-005](../operations/04-wip.md#cr-opening-005) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-006](../operations/04-wip.md#cr-opening-006) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-007](../operations/04-wip.md#cr-opening-007) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-008](../operations/04-wip.md#cr-opening-008) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-009](../operations/04-wip.md#cr-opening-009) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-OPENING-010](../operations/04-wip.md#cr-opening-010) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-011](../operations/04-wip.md#cr-opening-011) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-012](../operations/04-wip.md#cr-opening-012) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-013](../operations/04-wip.md#cr-opening-013) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OPENING-014](../operations/04-wip.md#cr-opening-014) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-OPENING-001

**admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Faqat ruxsat etilgan keyingi bosqich, navbat kelgan.

**When** aparatchi#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Entry va source opening yo‘llari farqlanadi. Yaroqli kirim session bilan bog‘lanadi. Eski ishlab chiqaruvchi sifatida soxta ish va chiqish yaratilmaydi. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-002

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Faqat ruxsat etilgan keyingi bosqich, navbat kelgan.

**When** aparatchi#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Entry va source opening yo‘llari farqlanadi. Yaroqli kirim session bilan bog‘lanadi. Eski ishlab chiqaruvchi sifatida soxta ish va chiqish yaratilmaydi. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-003

**admin#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [F9](../inconsistencies/README.md#f9) · [Q11](../open-questions/README.md#q11)

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. R uchun mos Cut. Aynan alohida POST opening-wip/lookup yo‘li.

**When** rezka_master#1 mos Cut kartasida Opening WIP nomzodlarini so‘raydi. Tekshiriladigan qadam POST lookup.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — GET ro‘yxati bilan POST lookupni aralashtirmaslik kerak. Middleware ushbu POSTni qabul qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip/lookup`

**Talab asosi** · Ochiq qaror Q11. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`mixed_opening_and_production_wip_accept_either_without_consuming_the_other` · opening_wip.rs:978](../../../src/core/production_map/tests/opening_wip.rs#L978).

#### CR-OPENING-004

**brigader#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [F9](../inconsistencies/README.md#f9) · [Q11](../open-questions/README.md#q11)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. R uchun mos Cut. Aynan alohida POST opening-wip/lookup yo‘li.

**When** rezka_master#1 mos Cut kartasida Opening WIP nomzodlarini so‘raydi. Tekshiriladigan qadam POST lookup.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — GET ro‘yxati bilan POST lookupni aralashtirmaslik kerak. Middleware ushbu POSTni qabul qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip/lookup`

**Talab asosi** · Ochiq qaror Q11. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`mixed_opening_and_production_wip_accept_either_without_consuming_the_other` · opening_wip.rs:978](../../../src/core/production_map/tests/opening_wip.rs#L978).

#### CR-OPENING-005

**admin#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Noto‘g‘ri bosqich yoki strict tartib buzilgan.

**When** aparatchi#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Ishga kirish ruxsat etilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-006

**admin#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Noto‘g‘ri bosqich yoki strict tartib buzilgan.

**When** rezka_master#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Ishga kirish ruxsat etilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-007

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Noto‘g‘ri bosqich yoki strict tartib buzilgan.

**When** aparatchi#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Ishga kirish ruxsat etilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-008

**brigader#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Noto‘g‘ri bosqich yoki strict tartib buzilgan.

**When** rezka_master#1 Opening QR ni lookup qiladi va yaroqli boshlang‘ich yo‘lda Start qiladi.

**Then** Ishga kirish ruxsat etilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip/lookup` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-009

**admin#1 → admin#1** · P0 · COVERED

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Orderda ish boshlanmagan. Bir xil idempotency va kirim.

**When** admin#1 intake yaratish so‘rovini qaytaradi.

**Then** Takror yaratilmaydi. Bir xil saqlangan partiyalar, noyob batchlar. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#opening).

Aniq dalil — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-OPENING-010

**admin#1 → admin#2** · P0 · NOT_COVERED · [Q11](../open-questions/README.md#q11)

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** admin#2 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q11. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-011

**admin#1 → brigader#1** · P0 · NOT_COVERED · [Q11](../open-questions/README.md#q11)

**Given** admin#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** brigader#1 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q11. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-012

**brigader#1 → admin#1** · P0 · NOT_COVERED · [Q11](../open-questions/README.md#q11)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** admin#1 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q11. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-013

**brigader#1 → brigader#1** · P0 · NOT_COVERED · [Q11](../open-questions/README.md#q11)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** brigader#1 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q11. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OPENING-014

**brigader#1 → brigader#2** · P0 · NOT_COVERED · [Q11](../open-questions/README.md#q11)

**Given** brigader#1 boshlang‘ich WIP ni yaratgan. Yozuvda real bosqich, passport, turgan joy, takrorlanmas kalit bor. Bir xil idempotency_key va normallashtirilgan payload. Yaratish uchun vakolat o‘z kuchida.

**When** brigader#2 avvalgi intake yaratishni o‘sha so‘rov bilan takrorlaydi.

**Then** Biznes qarori ochiq (Q11). Tekshiriladigan kod natijasi — Fingerprint OpeningWipCreateInput dan olinadi. Yaratgan actor alohida parametr. Yaroqli va mos bo‘lsa eski intake egasi bilan qaytadi. Payload farq qilsa conflict. Takroriy QR yoki ikkinchi batch yo‘q. Kirim ishlatilgach void bloklanadi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q11. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#opening).

Yaqin test — [`opening_wip_creates_unique_batches_and_replays_idempotently` · opening_wip.rs:210](../../../src/core/production_map/tests/opening_wip.rs#L210) · [`opening_wip_from_source_stage_is_scannable_only_at_the_next_stage` · opening_wip.rs:464](../../../src/core/production_map/tests/opening_wip.rs#L464). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## VOID

### Opening WIP bekor qilish

**Flutter va state** · [`_confirmDelete` · batch_list.dart:241](../../../../accord_mobile_v2/lib/src/features/production/presentation/opening_wip/batch_list.dart#L241) · [`adminDeleteOpeningWipBatch` · mobile_api_admin_opening_wip_declarations_part_02.dart:155](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L155) · [`adminCreateOpeningWip` · mobile_api_admin_opening_wip_declarations_part_02.dart:14](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L14) · [`adminOpeningWipRecords` · mobile_api_admin_opening_wip_declarations_part_02.dart:63](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart#L63)

**Amal va bog‘liq API yo‘llari** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Router** · [`production_routes` · production.rs:62](../../../src/http/router/mobile/admin_route_parts/production.rs#L62)

**Ruxsat** · Admin workspace va domen bo‘yicha faqat D yoki G.

**ERP, domen va saqlash** · [`production_map_opening_wip` · opening_wip.rs:124](../../../src/http/handlers/admin/production_maps/opening_wip.rs#L124) · [`delete_opening_wip_batch` · service_opening_wip.rs:227](../../../src/core/production_map/service_opening_wip.rs#L227) · [`delete_opening_wip_batch` · service_opening_wip.rs:218](../../../src/core/production_map/service_opening_wip.rs#L218) · [`SQL · 0079_opening_wip` · 0079_opening_wip.sql:33](../../../migrations/postgres/0079_opening_wip.sql#L33)

**Yaqin testlar** · [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-VOID-001](../operations/04-wip.md#cr-void-001) | D1 → G1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-VOID-002](../operations/04-wip.md#cr-void-002) | D1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-003](../operations/04-wip.md#cr-void-003) | D1 → D2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-004](../operations/04-wip.md#cr-void-004) | G1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-005](../operations/04-wip.md#cr-void-005) | G1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-006](../operations/04-wip.md#cr-void-006) | G1 → G2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-007](../operations/04-wip.md#cr-void-007) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-008](../operations/04-wip.md#cr-void-008) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-009](../operations/04-wip.md#cr-void-009) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-010](../operations/04-wip.md#cr-void-010) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-011](../operations/04-wip.md#cr-void-011) | D1 → A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-VOID-012](../operations/04-wip.md#cr-void-012) | D1 → A1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-VOID-013](../operations/04-wip.md#cr-void-013) | D1 → A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-VOID-014](../operations/04-wip.md#cr-void-014) | G1 → A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-VOID-015](../operations/04-wip.md#cr-void-015) | G1 → A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-VOID-016](../operations/04-wip.md#cr-void-016) | G1 → A1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-VOID-017](../operations/04-wip.md#cr-void-017) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-018](../operations/04-wip.md#cr-void-018) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-VOID-019](../operations/04-wip.md#cr-void-019) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-VOID-001

**admin#1 → brigader#1** · P1 · COVERED

**Given** admin#1 yaratgan opening batch bor. Birinchi ishlatilmagan WIP.

**When** brigader#1 batch_id bilan DELETE qiladi.

**Then** Boshqa boshqaruvchi void qila oladi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#void).

Aniq dalil — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-VOID-002

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** admin#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** admin#1 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-003

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** admin#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** admin#2 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-004

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** admin#1 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-005

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** brigader#1 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-006

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 yaratgan opening batch bor. Unused, yetarli workspace huquqi.

**When** brigader#2 batch_id bilan DELETE qiladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Creator ref tengligi talab qilinmaydi. Faqat unused partiya void. So‘nggi yaroqli partiya tugagach intake bekor qilinadi, tarix saqlanadi. Eski QR yangi Startga ishlamasligi kerak.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-007

**admin#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** admin#1 yaratgan opening batch bor. Operator o‘zi kirimni o‘chirmoqchi.

**When** aparatchi#1 batch_id bilan DELETE qiladi.

**Then** Operator Startni qaytarishi mumkinligi intake DELETE huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-008

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 yaratgan opening batch bor. Operator o‘zi kirimni o‘chirmoqchi.

**When** rezka_master#1 batch_id bilan DELETE qiladi.

**Then** Operator Startni qaytarishi mumkinligi intake DELETE huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-009

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** brigader#1 yaratgan opening batch bor. Operator o‘zi kirimni o‘chirmoqchi.

**When** aparatchi#1 batch_id bilan DELETE qiladi.

**Then** Operator Startni qaytarishi mumkinligi intake DELETE huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-010

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** brigader#1 yaratgan opening batch bor. Operator o‘zi kirimni o‘chirmoqchi.

**When** rezka_master#1 batch_id bilan DELETE qiladi.

**Then** Operator Startni qaytarishi mumkinligi intake DELETE huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-011

**admin#1 → aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** admin#1 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868).

#### CR-VOID-012

**admin#1 → aparatchi#1 → admin#2** · P1 · PARTIALLY_COVERED

**Given** admin#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** admin#2 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868).

#### CR-VOID-013

**admin#1 → aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** brigader#1 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868).

#### CR-VOID-014

**brigader#1 → aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** admin#1 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868).

#### CR-VOID-015

**brigader#1 → aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** brigader#1 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868).

#### CR-VOID-016

**brigader#1 → aparatchi#1 → brigader#2** · P1 · PARTIALLY_COVERED

**Given** brigader#1 yaratgan opening batch bor. O‘rtada A1 batchni InUse qilgan.

**When** brigader#2 batch_id bilan DELETE qiladi.

**Then** Birinchi va boshqa boshqaruvchi uchun ham band kirim himoyalanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868).

#### CR-VOID-017

**aparatchi#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** aparatchi#1 yaratgan opening batch bor. Operator yaratmagan boshlang‘ich WIPni ko‘rgan.

**When** aparatchi#1 batch_id bilan DELETE qiladi.

**Then** Ko‘rish void vakolati bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-018

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED

**Given** aparatchi#1 yaratgan opening batch bor. Operator yaratmagan boshlang‘ich WIPni ko‘rgan.

**When** aparatchi#2 batch_id bilan DELETE qiladi.

**Then** Ko‘rish void vakolati bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-VOID-019

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** aparatchi#1 yaratgan opening batch bor. Operator yaratmagan boshlang‘ich WIPni ko‘rgan.

**When** rezka_master#1 batch_id bilan DELETE qiladi.

**Then** Ko‘rish void vakolati bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/production-maps/opening-wip`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#void).

Yaqin test — [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829) · [`opening_wip_delete_rejects_non_admin_and_used_batch` · opening_wip.rs:868](../../../src/core/production_map/tests/opening_wip.rs#L868). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## MERGE

### Ikki kirimni birlashtirish

**Flutter va state** · [`_checkWorkerWipScan` · wip_scan.dart:563](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_scan.dart#L563) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminProgressQrLookup` · mobile_api_admin_progress_qr_declarations_part_04.dart:69](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L69)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`build_merged_progress` · merge_input_record.rs:224](../../../src/core/production_map/progress_session/service_progress_parts/merge_input_record.rs#L224) · [`build_merged_progress` · merge_input_record.rs:381](../../../src/core/production_map/progress_session/service_progress_parts/merge_input_record.rs#L381) · [`consumption` · scanned_wip.rs:286](../../../src/db/postgres_production_map/scanned_wip.rs#L286) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`allowed_actions_for_control` · policy.rs:68](../../../src/core/production_map/queue/policy.rs#L68) · [`build_merged_progress` · merge_input_record.rs:140](../../../src/core/production_map/progress_session/service_progress_parts/merge_input_record.rs#L140) · [`build_merged_progress` · merge_input_record.rs:298](../../../src/core/production_map/progress_session/service_progress_parts/merge_input_record.rs#L298) · [`resolve_wip_input_route_projected` · wip_route.rs:80](../../../src/core/production_map/wip_route.rs#L80) · [`resolve_wip_input_route_projected` · wip_route.rs:192](../../../src/core/production_map/wip_route.rs#L192) · [`resolve_wip_input_route_projected` · wip_route.rs:245](../../../src/core/production_map/wip_route.rs#L245) · [`validate_map_wip_routes` · wip_route.rs:304](../../../src/core/production_map/wip_route.rs#L304) · [`validate_merge_session_transition_tx` · helpers.rs:143](../../../src/db/postgres_production_map/queue/helpers.rs#L143) · [`SQL · 0085_rezka_merge_lineage` · 0085_rezka_merge_lineage.sql:70](../../../migrations/postgres/0085_rezka_merge_lineage.sql#L70) · [`validate_wip_route_claim_tx` · validate_wip_route_claim_tx.rs:1](../../../src/db/postgres_production_map/stage_execution_parts/validate_wip_route_claim_tx.rs#L1) · [`before_claim_tx` · scanned_wip.rs:66](../../../src/db/postgres_production_map/scanned_wip.rs#L66) · [`history_tx` · scanned_wip.rs:175](../../../src/db/postgres_production_map/scanned_wip.rs#L175) · [`project` · scanned_wip.rs:436](../../../src/db/postgres_production_map/scanned_wip.rs#L436) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:367](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L367) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:368](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L368)

**Yaqin testlar** · [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184) · [`laminatsiya_merge_splices_same_order_wips_and_rejects_another_order` · laminatsiya.rs:1375](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1375) · [`laminatsiya_merge_requires_matching_complete_kadr_metadata` · laminatsiya_merge_tests.rs:4](../../../src/core/production_map/progress_session/laminatsiya_merge_tests.rs#L4) · [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`repeated_canonical_destination_cannot_choose_an_occurrence` · wip_route_tests.rs:110](../../../src/core/production_map/wip_route_tests.rs#L110) · [`claimed_route_pin_is_not_replaced_by_a_later_equivalent_machine` · wip_route_tests.rs:187](../../../src/core/production_map/wip_route_tests.rs#L187) · [`route_save_guard_allows_safe_conversion_and_rejects_orphaning` · wip_route_tests.rs:154](../../../src/core/production_map/wip_route_tests.rs#L154) · [`cold_glue_merge_splices_same_order_wips_and_rejects_another_order` · laminatsiya.rs:1380](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1380)

**Yozma asos** · [`scanned-wip-inputs` · scanned-wip-inputs.md:16](../../../docs/scanned-wip-inputs.md#L16) · [`wip-route-continuity` · wip-route-continuity.md:1](../../../docs/wip-route-continuity.md#L1) · [`scanned-wip-inputs` · scanned-wip-inputs.md:3](../../../docs/scanned-wip-inputs.md#L3)

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-MERGE-001](../operations/04-wip.md#cr-merge-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-MERGE-002](../operations/04-wip.md#cr-merge-002) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-003](../operations/04-wip.md#cr-merge-003) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-004](../operations/04-wip.md#cr-merge-004) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-005](../operations/04-wip.md#cr-merge-005) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-006](../operations/04-wip.md#cr-merge-006) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-007](../operations/04-wip.md#cr-merge-007) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-008](../operations/04-wip.md#cr-merge-008) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-009](../operations/04-wip.md#cr-merge-009) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-010](../operations/04-wip.md#cr-merge-010) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-011](../operations/04-wip.md#cr-merge-011) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-012](../operations/04-wip.md#cr-merge-012) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-013](../operations/04-wip.md#cr-merge-013) | A1 → R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-014](../operations/04-wip.md#cr-merge-014) | A1 → A2 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-015](../operations/04-wip.md#cr-merge-015) | A1 → R1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MERGE-016](../operations/04-wip.md#cr-merge-016) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-MERGE-017](../operations/04-wip.md#cr-merge-017) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-MERGE-018](../operations/04-wip.md#cr-merge-018) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-MERGE-019](../operations/04-wip.md#cr-merge-019) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |

#### CR-MERGE-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Bir uskunaning ikkinchi occurrence’i aniq, ikkinchi WIP oldingi yo‘l QRi bilan.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Saqlangan pin va yangi manba saqlanadi. Sessiya va bosqich saqlanadi, yangi operator aparatchi#1. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1, birinchi claim A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#merge).

Aniq dalil — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-MERGE-002

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [F2](../inconsistencies/README.md#f2)

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut’da eligible, sog‘lom kadr va mos order.

**When** rezka_master#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Claim va lineage alohida PG kvitansiyasidan farq qiladi. Sessiya va bosqich saqlanadi, yangi operator rezka_master#1. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa sessiya R1, birinchi claim R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-003

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut, boshqa operator da’vo qilmoqda.

**When** aparatchi#2 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Domen session workerini actor bilan quradi. A1 da qolgan avvalgi claimni kim qaytarishi masalasi ochiq. Sessiya va bosqich saqlanadi, yangi operator aparatchi#2. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** shart bajarilsa sessiya A2, birinchi claim A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-004

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut, boshqa operator da’vo qilmoqda.

**When** rezka_master#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Domen session workerini actor bilan quradi. A1 da qolgan avvalgi claimni kim qaytarishi masalasi ochiq. Sessiya va bosqich saqlanadi, yangi operator rezka_master#1. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** shart bajarilsa sessiya R1, birinchi claim A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-005

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut, boshqa operator da’vo qilmoqda.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Domen session workerini actor bilan quradi. A1 da qolgan avvalgi claimni kim qaytarishi masalasi ochiq. Sessiya va bosqich saqlanadi, yangi operator aparatchi#1. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa sessiya A1, birinchi claim R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Cut, boshqa operator da’vo qilmoqda.

**When** rezka_master#2 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Domen session workerini actor bilan quradi. A1 da qolgan avvalgi claimni kim qaytarishi masalasi ochiq. Sessiya va bosqich saqlanadi, yangi operator rezka_master#2. Eski input Processed belgili, yangi input InUse. Ikkala parent lineage’da. Processed yakka o‘zi sarf dalili emas. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** shart bajarilsa sessiya R2, birinchi claim R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-007

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-008

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** aparatchi#2 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-009

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** rezka_master#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-010

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-011

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** rezka_master#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-012

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Boshqa order, nomos bosqich yoki boshqa sessiyada band QR.

**When** rezka_master#2 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge mavjud zanjirni o‘zgartirmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-013

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Ikkinchi operator yangi Merge qilgan. Oldingi birinchi kvitansiya A1, sessiya rezka_master#1 da.

**When** aparatchi#1 birinchi kirimni qaytarishga urinadi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — aparatchi#1 session hamda avvalgi claimni birgalikda egallamagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-014

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Ikkinchi operator yangi Merge qilgan. Oldingi birinchi kvitansiya A1, sessiya aparatchi#2 da.

**When** aparatchi#1 birinchi kirimni qaytarishga urinadi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — aparatchi#1 session hamda avvalgi claimni birgalikda egallamagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-015

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Ikkinchi operator yangi Merge qilgan. Oldingi birinchi kvitansiya A1, sessiya rezka_master#1 da.

**When** aparatchi#2 birinchi kirimni qaytarishga urinadi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — aparatchi#2 session hamda avvalgi claimni birgalikda egallamagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#merge).

Yaqin test — [`repeated_cut_apparatus_old_qr_merges_into_the_pinned_later_alternative_occurrence` · service_flow_wip_route_continuity.rs:519](../../../src/core/production_map/tests/service_flow_wip_route_continuity.rs#L519) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MERGE-016

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Laminatsiya. Ikkinchi WIP aynan shu orderda, ikki QR mos.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge hodisasida chiqindi 0.15. Birinchi kirim processed, yangi kirim in_use. Ikkalasi input_lineage ichida. Yangi yakuniy mahsulot yo‘q. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1, birinchi claim A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#merge).

Aniq dalil — [`laminatsiya_merge_splices_same_order_wips_and_rejects_another_order` · laminatsiya.rs:1375](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1375) · [`assert_lamination_workflow_merge` · laminatsiya.rs:1736](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1736). [Bajarildi · E17](../test-coverage/runs.md).

#### CR-MERGE-017

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Laminatsiya. Ikkinchi QR boshqa orderga tegishli.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** 400 merge_input_not_accepted. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#merge).

Aniq dalil — [`laminatsiya_merge_splices_same_order_wips_and_rejects_another_order` · laminatsiya.rs:1375](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1375) · [`assert_lamination_workflow_merge` · laminatsiya.rs:1707](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1707). [Bajarildi · E17](../test-coverage/runs.md).

#### CR-MERGE-018

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Sovuq yelim. Ikkinchi WIP aynan shu orderda, ikki QR mos.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** Merge hodisasida chiqindi 0.15. Birinchi kirim processed, yangi kirim in_use. Ikkalasi input_lineage ichida. Yangi yakuniy mahsulot yo‘q. Unused bo‘lsa bitta inputni qaytarish, aks holda output yoki keyingi Merge.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1, birinchi claim A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#merge).

Aniq dalil — [`cold_glue_merge_splices_same_order_wips_and_rejects_another_order` · laminatsiya.rs:1380](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1380) · [`assert_lamination_workflow_merge` · laminatsiya.rs:1736](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1736). [Bajarildi · E17](../test-coverage/runs.md).

#### CR-MERGE-019

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 aktiv laminatsiya yoki Cut sessiyasida birinchi rulonni olgan, ikkinchi asl QR mavjud. Sovuq yelim. Ikkinchi QR boshqa orderga tegishli.

**When** aparatchi#1 shu orderga ikkinchi mos rulonni Merge qiladi.

**Then** 400 merge_input_not_accepted. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#merge).

Aniq dalil — [`cold_glue_merge_splices_same_order_wips_and_rejects_another_order` · laminatsiya.rs:1380](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1380) · [`assert_lamination_workflow_merge` · laminatsiya.rs:1707](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L1707). [Bajarildi · E17](../test-coverage/runs.md).


## SPLICEBACK

### Oxirgi ulanmani qaytarish va qayta o‘rnatish

**Flutter va state** · [`_returnWip` · scanned_wip.dart:167](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/scanned_wip.dart#L167) · [`_returnWip` · scanned_wip.dart:146](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/scanned_wip.dart#L146) · [`adminReturnScannedWip` · mobile_api_scanned_wip.dart:112](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_scanned_wip.dart#L112) · [`adminReturnScannedWip` · mobile_api_scanned_wip.dart:142](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_scanned_wip.dart#L142)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Router** · [`production_routes` · production.rs:15](../../../src/http/router/mobile/admin_route_parts/production.rs#L15)

**Ruxsat** · Faol A yoki R, apparatus.queue.manage, shu uskuna doirasi. R uchun faol Cut. Training bu yo‘ldan o‘tmaydi.

**ERP, domen va saqlash** · [`promote_input_tx` · operations.rs:171](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L171) · [`remount_progress_input` · scanned_wip.rs:204](../../../src/core/production_map/scanned_wip.rs#L204) · [`production_map_return_scanned_wip` · scanned_wip.rs:41](../../../src/http/handlers/admin/production_maps/scanned_wip.rs#L41) · [`detach_scanned_input` · scanned_wip.rs:142](../../../src/core/production_map/scanned_wip.rs#L142) · [`source_evidence` · scanned_wip.rs:251](../../../src/db/postgres_production_map/scanned_wip.rs#L251) · [`consumption` · scanned_wip.rs:286](../../../src/db/postgres_production_map/scanned_wip.rs#L286) · [`execute` · operations.rs:20](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L20) · [`execute` · operations.rs:108](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L108) · [`SQL · 0184_scanned_wip_inputs` · 0184_scanned_wip_inputs.sql:3](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L3) · [`can_finish_scanned_session_tx` · cancel_start.rs:126](../../../src/db/postgres_production_map/cancel_start.rs#L126) · [`finish_scanned_session_tx` · cancel_start.rs:154](../../../src/db/postgres_production_map/cancel_start.rs#L154) · [`project` · scanned_wip.rs:458](../../../src/db/postgres_production_map/scanned_wip.rs#L458) · [`before_claim_tx` · scanned_wip.rs:66](../../../src/db/postgres_production_map/scanned_wip.rs#L66) · [`history_tx` · scanned_wip.rs:175](../../../src/db/postgres_production_map/scanned_wip.rs#L175) · [`project` · scanned_wip.rs:436](../../../src/db/postgres_production_map/scanned_wip.rs#L436) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:367](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L367) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:368](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L368)

**Yaqin testlar** · [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184) · [`scanned_wip_output_blocks_both_history_action_and_stale_return_without_partial_changes` · scanned_wip.rs:268](../../../tests/cancel_start/scanned_wip.rs#L268) · [`scanned_wip_can_return_new_unused_input_after_an_earlier_input_produced_output` · scanned_wip.rs:316](../../../tests/cancel_start/scanned_wip.rs#L316)

**Yozma asos** · [`scanned-wip-inputs` · scanned-wip-inputs.md:24](../../../docs/scanned-wip-inputs.md#L24) · [`scanned-wip-inputs` · scanned-wip-inputs.md:3](../../../docs/scanned-wip-inputs.md#L3)

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-SPLICEBACK-001](../operations/04-wip.md#cr-spliceback-001) | A1 → A1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SPLICEBACK-002](../operations/04-wip.md#cr-spliceback-002) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SPLICEBACK-003](../operations/04-wip.md#cr-spliceback-003) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SPLICEBACK-004](../operations/04-wip.md#cr-spliceback-004) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SPLICEBACK-005](../operations/04-wip.md#cr-spliceback-005) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SPLICEBACK-006](../operations/04-wip.md#cr-spliceback-006) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-SPLICEBACK-001

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. Keyin qo‘shilgan rulonga output yozilmagan.

**When** aparatchi#1 eng so‘nggi inputni qaytaradi.

**Then** Berilgan shartlarda ruxsat. Oldingi ishning chiqishi yangi rulonning fizik sarfi hisoblanmaydi. So‘nggi inputning before holati qaytadi. Oldingi link yana InUse bo‘ladi. Session tarkibi, audit va skan tarixi yangilanadi. Yangi QR orqali Merge yoki normal ishlab chiqarish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** avvalgi kirim va sessiya daliliga bog‘liq.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#spliceback).

Yaqin test — [`scanned_wip_can_return_new_unused_input_after_an_earlier_input_produced_output` · scanned_wip.rs:316](../../../tests/cancel_start/scanned_wip.rs#L316).

#### CR-SPLICEBACK-002

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. So‘rovchi boshqa egadir.

**When** aparatchi#2 eng so‘nggi inputni qaytaradi.

**Then** Begona sessiyani o‘zgartira olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#spliceback).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SPLICEBACK-003

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. So‘rovchi boshqa egadir.

**When** rezka_master#1 eng so‘nggi inputni qaytaradi.

**Then** Begona sessiyani o‘zgartira olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#spliceback).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SPLICEBACK-004

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. So‘rovchi boshqa egadir.

**When** aparatchi#1 eng so‘nggi inputni qaytaradi.

**Then** Begona sessiyani o‘zgartira olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#spliceback).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SPLICEBACK-005

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. So‘rovchi boshqa egadir.

**When** rezka_master#2 eng so‘nggi inputni qaytaradi.

**Then** Begona sessiyani o‘zgartira olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#spliceback).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SPLICEBACK-006

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 qo‘shgan ikkita kirim mavjud. Oxirgi QR unused, oldingisini joyiga qo‘yish uchun manba ishonchli. Master keyingi rulonni olib, o‘sha rulonni qaytarmoqchi.

**When** rezka_master#1 eng so‘nggi inputni qaytaradi.

**Then** Biznes qarori ochiq (Q3). Tekshiriladigan kod natijasi — Kvitansiya olinmagan. Oldingi inputni tiklashga dalil yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/scanned-wips/return`

**Talab asosi** · Ochiq qaror Q3. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#spliceback).

Yaqin test — [`scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor` · scanned_wip.rs:54](../../../tests/cancel_start/scanned_wip.rs#L54) · [`scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input` · scanned_wip.rs:184](../../../tests/cancel_start/scanned_wip.rs#L184). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## REMAINDER

### Laminatsiya qoldig‘i, yangi QR va qayta skan

**Flutter va state** · [`_runIntegratedLaminationAstatka` · layer_remainders.dart:252](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/layer_remainders.dart#L252) · [`_layerRemainderPost` · mobile_api_admin_layer_remainders.dart:531](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L531) · [`adminLayerRemainders` · mobile_api_admin_layer_remainders.dart:456](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L456)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/layer-remainders` · `POST /v1/mobile/admin/production-maps/layer-remainders` · `POST /v1/mobile/admin/production-maps/layer-remainders/reprint`

**Router** · [`production_routes` · production.rs:198](../../../src/http/router/mobile/admin_route_parts/production.rs#L198) · [`production_routes` · production.rs:202](../../../src/http/router/mobile/admin_route_parts/production.rs#L202)

**Ruxsat** · Laminatsiya apparati, assignment yoki D/G. Aniq source_kind, source_id, session_id, expected_revision va request_id.

**ERP, domen va saqlash** · [`layer_remainder_scope` · layer_remainders.rs:158](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L158) · [`eligible_session` · layer_remainder.rs:62](../../../src/db/postgres_production_map/layer_remainder.rs#L62) · [`validate_removed_wip_source_tx` · layer_remainder.rs:98](../../../src/db/postgres_production_map/layer_remainder.rs#L98) · [`record_layer_remainder` · layer_remainder.rs:411](../../../src/core/production_map/layer_remainder.rs#L411) · [`production_map_layer_remainder_reprint` · layer_remainders.rs:139](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L139) · [`validate_layer_print` · layer_remainders.rs:186](../../../src/http/handlers/admin/production_maps/layer_remainders.rs#L186) · [`record_layer_remainder_tx` · raw_event.rs:84](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L84) · [`record_layer_remainder_tx` · raw_event.rs:205](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L205)

**Yaqin testlar** · [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320) · [`paused_session_rescans_returned_input_without_reclaiming_original` · layer_remainder_wip.rs:347](../../../tests/layer_remainder_wip.rs#L347) · [`offline_raw_reprint_preserves_original_producer_tare_and_dimensions` · layer_remainder_http.rs:145](../../../tests/layer_remainder_http.rs#L145) · [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56)

**Yozma asos** · [`lamination-remainder-labels` · lamination-remainder-labels.md:1](../../../docs/lamination-remainder-labels.md#L1) · [`lamination-remainder-labels` · lamination-remainder-labels.md:3](../../../docs/lamination-remainder-labels.md#L3)

**Bog‘liq qadam** · [Boshqa xodimning WIP QRini qayta chop etish](../operations/04-wip.md#reprint)

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REMAINDER-001](../operations/04-wip.md#cr-remainder-001) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REMAINDER-002](../operations/04-wip.md#cr-remainder-002) | A1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-003](../operations/04-wip.md#cr-remainder-003) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-004](../operations/04-wip.md#cr-remainder-004) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-005](../operations/04-wip.md#cr-remainder-005) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-006](../operations/04-wip.md#cr-remainder-006) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-007](../operations/04-wip.md#cr-remainder-007) | A1 → A2 → A3 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-008](../operations/04-wip.md#cr-remainder-008) | A1 → A2 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-009](../operations/04-wip.md#cr-remainder-009) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-010](../operations/04-wip.md#cr-remainder-010) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REMAINDER-011](../operations/04-wip.md#cr-remainder-011) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-012](../operations/04-wip.md#cr-remainder-012) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-013](../operations/04-wip.md#cr-remainder-013) | R1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REMAINDER-014](../operations/04-wip.md#cr-remainder-014) | R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-REMAINDER-001

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Bosma ishlab chiqaruvchi A1, laminatsiya ijrochisi A2.

**When** aparatchi#2 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rulon qoldig‘ida lineage manbaga qaytadi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`paused_session_rescans_returned_input_without_reclaiming_original` · layer_remainder_wip.rs:347](../../../tests/layer_remainder_wip.rs#L347).

#### CR-REMAINDER-002

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Ikkala apparat biriktirilgan, yagona shaxs.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Revision, qolgan miqdor va apparat bo‘yicha tekshirish kerak. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-003

**material_taminotchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** material_taminotchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Boshqa xodim kirim yoki opening WIP yaratgan, A1 laminatsiyada ishlagan.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Manba turi, joylashuv va saqlangan session witness hal qiladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish P1 · **Keyin** shart bajarilsa asl partiya yoki ish P1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-004

**tayyorlov_masteri#1 → aparatchi#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** tayyorlov_masteri#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Boshqa xodim kirim yoki opening WIP yaratgan, A1 laminatsiyada ishlagan.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Manba turi, joylashuv va saqlangan session witness hal qiladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish T1 · **Keyin** shart bajarilsa asl partiya yoki ish T1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-005

**admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** admin#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Boshqa xodim kirim yoki opening WIP yaratgan, A1 laminatsiyada ishlagan.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Manba turi, joylashuv va saqlangan session witness hal qiladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish D1 · **Keyin** shart bajarilsa asl partiya yoki ish D1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-006

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** brigader#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Boshqa xodim kirim yoki opening WIP yaratgan, A1 laminatsiyada ishlagan.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Manba turi, joylashuv va saqlangan session witness hal qiladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish G1 · **Keyin** shart bajarilsa asl partiya yoki ish G1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-007

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Ishlab chiqaruvchi A1, laminator A2, yana bir vakolatli xodim qoldiqni rasmiylashtirmoqchi.

**When** aparatchi#3 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Manba egaligi va apparat tekshiruvi bor. Boshqa smena xodimi rasmiylashtirishi biznesda aniqlashtiriladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A3 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-008

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Ishlab chiqaruvchi A1, laminator A2, yana bir vakolatli xodim qoldiqni rasmiylashtirmoqchi.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Manba egaligi va apparat tekshiruvi bor. Boshqa smena xodimi rasmiylashtirishi biznesda aniqlashtiriladi. Manba holati va voris yozuvi bog‘lanadi. Qoldiq boshqa ishlab chiqarilgan asosiy rulon sifatida sanalmaydi. Xomashyo bo‘lsa stock va event birga tekshiriladi. Original inputni qaytadan bandlamasdan yangi qoldiqni skanlash. Reprintda tarixiy tara va o‘lcham.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q4. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-009

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. R laminatsiyadagi qoldiqni boshqaradi.

**When** rezka_master#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Apparat va endpoint doirasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-010

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. A2 originalni avval qoldiq sifatida chiqargan.

**When** aparatchi#2 original ota rulonni qayta band qiladi.

**Then** Eski QR yangi qoldiqning o‘rnini bosa olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`paused_session_rescans_returned_input_without_reclaiming_original` · layer_remainder_wip.rs:347](../../../tests/layer_remainder_wip.rs#L347).

#### CR-REMAINDER-011

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Tanlangan apparat Cut.

**When** rezka_master#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Bu yo‘l laminatsiya qoldig‘i uchun. Cut qoldig‘i va bosqich yakuni alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-012

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Tanlangan apparat Cut.

**When** rezka_master#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Bu yo‘l laminatsiya qoldig‘i uchun. Cut qoldig‘i va bosqich yakuni alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-013

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Tanlangan apparat Cut.

**When** rezka_master#2 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Bu yo‘l laminatsiya qoldig‘i uchun. Cut qoldig‘i va bosqich yakuni alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REMAINDER-014

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 ning progress_batch, opening_wip yoki raw_material kirimi bor. Tanlangan apparat Cut.

**When** aparatchi#1 qoldiqni netto bilan qaytaradi, keyin fizik qoldiq QRini o‘qiydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Bu yo‘l laminatsiya qoldig‘i uchun. Cut qoldig‘i va bosqich yakuni alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#remainder).

Yaqin test — [`remainder_keeps_lamination_open_without_counting_another_printed_roll` · layer_remainder_wip.rs:148](../../../tests/layer_remainder_wip.rs#L148) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PASSPORT

### QR pasporti va avlodlar tarixi

**Flutter va state** · [`_identifyWorkerWip` · wip_scan.dart:33](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_scan.dart#L33) · [`_showRezkaPeremotkaQueue` · production_orders_state.dart:1020](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L1020) · [`adminProgressQrLookup` · mobile_api_admin_progress_qr_declarations_part_04.dart:69](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L69) · [`adminProgressQrReport` · mobile_api_admin_progress_qr_declarations_part_04.dart:542](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L542) · [`passport_builder` · passport_builder.dart:1](../../../../accord_mobile_v2/lib/src/features/production/logic/progress_qr/passport_builder.dart#L1) · [`adminWipBatches` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:84](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L84)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Router** · [`production_routes` · production.rs:218](../../../src/http/router/mobile/admin_route_parts/production.rs#L218) · [`production_routes` · production.rs:230](../../../src/http/router/mobile/admin_route_parts/production.rs#L230) · [`production_routes` · production.rs:287](../../../src/http/router/mobile/admin_route_parts/production.rs#L287)

**Ruxsat** · Order va apparat doirasi. R uchun haqiqiy skan orderi bo‘yicha require_order_scope. WIP GET da assigned current/next yoki order scope.

**ERP, domen va saqlash** · [`require_wip_order_read_scope` · wip.rs:7](../../../src/http/handlers/admin/production_maps/wip.rs#L7) · [`production_map_wip_batches` · wip.rs:132](../../../src/http/handlers/admin/production_maps/wip.rs#L132) · [`production_map_progress_qr_report` · progress_qr.rs:275](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L275) · [`production_map_progress_qr_lookup` · progress_qr.rs:24](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L24) · [`production_map_progress_qr_lookup` · progress_qr.rs:102](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L102) · [`production_map_progress_qr_lookup` · progress_qr.rs:137](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L137) · [`progress_batch_for_qr` · service_progress.rs:68](../../../src/core/production_map/progress_session/service_progress.rs#L68) · [`production_map_progress_qr_report` · progress_qr.rs:219](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L219) · [`batch_lineage` · qr_lineage.rs:51](../../../src/core/production_map/wip/qr_lineage.rs#L51) · [`production_map_wip_batches` · wip.rs:93](../../../src/http/handlers/admin/production_maps/wip.rs#L93) · [`production_map_wip_batches` · wip.rs:176](../../../src/http/handlers/admin/production_maps/wip.rs#L176) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) · [`SQL · 0085_rezka_merge_lineage` · 0085_rezka_merge_lineage.sql:70](../../../migrations/postgres/0085_rezka_merge_lineage.sql#L70)

**Yaqin testlar** · [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116) · [`worker_progress_qr_checks_global_freeze_before_downstream_route` · progress_qr_order_control.rs:13](../../../src/http/admin_route_tests/progress_qr_order_control.rs#L13) · [`progress_qr_report_excludes_split_siblings_and_same_order_histories` · progress_qr_lineage.rs:88](../../../src/core/production_map/tests/progress_qr_lineage.rs#L88) · [`progress_qr_report_never_infers_legacy_merge_outputs_from_shared_session` · progress_qr_lineage.rs:219](../../../src/core/production_map/tests/progress_qr_lineage.rs#L219) · [`progress_qr_report_accepts_single_session_input_evidence_and_flags_cycles` · progress_qr_lineage.rs:278](../../../src/core/production_map/tests/progress_qr_lineage.rs#L278) · [`qr_resources_follow_exact_merge_sessions_without_other_outputs_or_live_assignments` · progress_qr_lineage.rs:320](../../../src/core/production_map/tests/progress_qr_lineage.rs#L320) · [`postgres_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:122](../../../tests/wip_producer_history.rs#L122)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PASSPORT-001](../operations/04-wip.md#cr-passport-001) | A1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-002](../operations/04-wip.md#cr-passport-002) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-003](../operations/04-wip.md#cr-passport-003) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-004](../operations/04-wip.md#cr-passport-004) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-005](../operations/04-wip.md#cr-passport-005) | R1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-006](../operations/04-wip.md#cr-passport-006) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-007](../operations/04-wip.md#cr-passport-007) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-008](../operations/04-wip.md#cr-passport-008) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-009](../operations/04-wip.md#cr-passport-009) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-010](../operations/04-wip.md#cr-passport-010) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-011](../operations/04-wip.md#cr-passport-011) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-012](../operations/04-wip.md#cr-passport-012) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-013](../operations/04-wip.md#cr-passport-013) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-014](../operations/04-wip.md#cr-passport-014) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-015](../operations/04-wip.md#cr-passport-015) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-016](../operations/04-wip.md#cr-passport-016) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-017](../operations/04-wip.md#cr-passport-017) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-018](../operations/04-wip.md#cr-passport-018) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-019](../operations/04-wip.md#cr-passport-019) | A1 → A2 → A3 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PASSPORT-020](../operations/04-wip.md#cr-passport-020) | A1 → A2 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PASSPORT-001

**aparatchi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** aparatchi#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-002

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** aparatchi#2 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-003

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** rezka_master#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-004

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** aparatchi#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-005

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** rezka_master#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-006

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** rezka_master#2 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-007

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** admin#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-008

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** brigader#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-009

**rezka_master#1 → admin#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** admin#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-010

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Order ko‘rinadi. Eski QR bir nechta avlodga ega bo‘lishi mumkin.

**When** brigader#1 asl QR orqali pasport yoki scoped WIP ro‘yxatini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarixni ko‘rish boshqa xodimning WIPini egallash ruxsati emas. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-011

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Kiritilgan order boshqa, skan qilingan batch R uchun yopiq orderda.

**When** rezka_master#1 scoped progress-qr/lookup qiladi.

**Then** Target Cut berilgani o‘zga order scope bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-012

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. Kiritilgan order boshqa, skan qilingan batch R uchun yopiq orderda.

**When** rezka_master#2 scoped progress-qr/lookup qiladi.

**Then** Target Cut berilgani o‘zga order scope bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-013

**aparatchi#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** aparatchi#1 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-014

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** aparatchi#2 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-015

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** rezka_master#1 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-016

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** aparatchi#1 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-017

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** rezka_master#1 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-018

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED

**Given** rezka_master#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. current/next biriktirilmagan va order berilmagan.

**When** rezka_master#2 GET wip-batches qiladi.

**Then** Bo‘sh order cheklanmagan ro‘yxat ochmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-019

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. A2 Merge qilgan.

**When** aparatchi#3 birinchi QR orqali history so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Parent bir nechta bo‘lsa ham haqiqiy avlodlar va barcha saqlangan bog‘lanishlar ajratiladi. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A3 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PASSPORT-020

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 batch chiqargan, u boshqa apparatga o‘tgan bo‘lishi mumkin. A2 Merge qilgan.

**When** aparatchi#1 birinchi QR orqali history so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Parent bir nechta bo‘lsa ham haqiqiy avlodlar va barcha saqlangan bog‘lanishlar ajratiladi. Scanned batch, current batchlar, lineage, stale sababi va history scope o‘qiladi. GET va report claim yaratmaydi. Aniq bir joriy, bo‘sh avlodni tanlab alohida lookup yoki Start.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · `POST /v1/mobile/admin/production-maps/progress-qr/report` · `GET /v1/mobile/admin/production-maps/wip-batches`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#passport).

Yaqin test — [`progress_qr_report_includes_real_merge_contributors_without_their_other_outputs` · progress_qr_lineage.rs:184](../../../src/core/production_map/tests/progress_qr_lineage.rs#L184) · [`memory_producer_history_filters_before_limit_and_pages_to_old_free_output` · wip_producer_history.rs:116](../../../tests/wip_producer_history.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## CORRECT

### O‘lchov tuzatish

**Flutter va state** · [`_canCorrectWip` · worker_daily_work_screen_details.dart:134](../../../../accord_mobile_v2/lib/src/features/shared/presentation/worker_daily_work_screen_details.dart#L134) · [`_editWip` · worker_daily_work_screen_state.dart:371](../../../../accord_mobile_v2/lib/src/features/shared/presentation/worker_daily_work_screen_state.dart#L371) · [`adminProgressBatchCorrect` · mobile_api_admin_progress_qr_declarations_part_04.dart:372](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L372)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Router** · [`production_routes` · production.rs:226](../../../src/http/router/mobile/admin_route_parts/production.rs#L226)

**Ruxsat** · admin.access, map.manage yoki queue.read/manage dan biri. Egalik worker_ref yoki worker tarixidagi ayni batch orqali.

**ERP, domen va saqlash** · [`production_map_progress_batch_correct` · progress_qr.rs:405](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L405) · [`correct_progress_batch` · service_progress_correction.rs:141](../../../src/core/production_map/progress_session/service_progress_correction.rs#L141) · [`correct_progress_batch` · service_progress_correction.rs:124](../../../src/core/production_map/progress_session/service_progress_correction.rs#L124) · [`validate_progress_batch_correction_input` · service_progress_correction.rs:187](../../../src/core/production_map/progress_session/service_progress_correction.rs#L187) · [`correct_recorded_rezka_frame` · service_progress_correction.rs:40](../../../src/core/production_map/progress_session/service_progress_correction.rs#L40) · [`SQL · 0047_progress_batch_corrections` · 0047_progress_batch_corrections.sql:18](../../../migrations/postgres/0047_progress_batch_corrections.sql#L18)

**Yaqin testlar** · [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897) · [`remainder_correction_is_locked_and_qr_lineage_points_to_physical_source` · layer_remainder_wip.rs:320](../../../tests/layer_remainder_wip.rs#L320) · [`correction_refreshes_rezka_measurements_without_replacing_slot_identity_or_waste` · service_progress_correction.rs:257](../../../src/core/production_map/progress_session/service_progress_correction.rs#L257) · [`correction_rejects_negative_nonfinite_and_nonpositive_physical_measurements` · service_progress_correction.rs:345](../../../src/core/production_map/progress_session/service_progress_correction.rs#L345) · [`final_frame_keeps_its_measured_tare` · correction_integrity.rs:240](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L240) · [`recorded_rezka_correction_updates_batch_and_reference_in_isolated_postgres` · correction_tests.rs:10](../../../src/db/postgres_production_map/progress/correction_tests.rs#L10)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CORRECT-001](../operations/04-wip.md#cr-correct-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-CORRECT-002](../operations/04-wip.md#cr-correct-002) | R1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-003](../operations/04-wip.md#cr-correct-003) | A1 → A2 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-CORRECT-004](../operations/04-wip.md#cr-correct-004) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-005](../operations/04-wip.md#cr-correct-005) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-006](../operations/04-wip.md#cr-correct-006) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-007](../operations/04-wip.md#cr-correct-007) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-008](../operations/04-wip.md#cr-correct-008) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-009](../operations/04-wip.md#cr-correct-009) | R1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-010](../operations/04-wip.md#cr-correct-010) | R1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-011](../operations/04-wip.md#cr-correct-011) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-CORRECT-012](../operations/04-wip.md#cr-correct-012) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-013](../operations/04-wip.md#cr-correct-013) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-014](../operations/04-wip.md#cr-correct-014) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-015](../operations/04-wip.md#cr-correct-015) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-016](../operations/04-wip.md#cr-correct-016) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-017](../operations/04-wip.md#cr-correct-017) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-018](../operations/04-wip.md#cr-correct-018) | A1 → A2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-019](../operations/04-wip.md#cr-correct-019) | A1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-020](../operations/04-wip.md#cr-correct-020) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CORRECT-021](../operations/04-wip.md#cr-correct-021) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-CORRECT-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oddiy Waiting.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Ega va versiya mos. Mos revision oshadi, yangi o‘lchov va tuzatish tarixi saqlanadi. Eski sikl, original muallif va issue slotlari saqlanadi. Oldingi revision bilan keyingi tahrir rad. O‘zgargan kirimga tayanadigan rollback qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#correct).

Aniq dalil — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-CORRECT-002

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. O‘z Cut outputi.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — O‘ziniki bo‘lgan Waiting batch uchun UI va core mos. Mos revision oshadi, yangi o‘lchov va tuzatish tarixi saqlanadi. Eski sikl, original muallif va issue slotlari saqlanadi. Oldingi revision bilan keyingi tahrir rad. O‘zgargan kirimga tayanadigan rollback qayta tekshiriladi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-003

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona batch. Uni so‘rovchining shaxsiy tarixi ham tasdiqlamaydi.

**When** aparatchi#2 kunlik ish orqali batchni tahrirlaydi.

**Then** Tuzatish vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#correct).

Aniq dalil — [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-CORRECT-004

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-005

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** rezka_master#2 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-007

**aparatchi#1 → admin#1** · P0 · NOT_COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** admin#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-008

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** brigader#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-009

**rezka_master#1 → admin#1** · P0 · NOT_COVERED

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** admin#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-010

**rezka_master#1 → brigader#1** · P0 · NOT_COVERED

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Begona worker_ref va personal historyda ham batch yo‘q.

**When** brigader#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Jamoa yoki admin ko‘rinishi o‘zlashtirish huquqi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-011

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. O‘z ruloni InUse.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Revision to‘g‘ri bo‘lsa ham ishlatilayotgan batch yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#correct).

Aniq dalil — [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-CORRECT-012

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-013

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** aparatchi#2 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-014

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-015

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-016

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-017

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Oldingi revision, keyingi saqlash allaqachon bajarilgan.

**When** rezka_master#2 kunlik ish orqali batchni tahrirlaydi.

**Then** Stale correction yoki ownership bloklaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-018

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. A1 Waiting chiqargan. aparatchi#2 o‘sha inputni skanerlab band qilgan.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** History egasi ham InUse batchni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-019

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. A1 Waiting chiqargan. rezka_master#1 o‘sha inputni skanerlab band qilgan.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** History egasi ham InUse batchni o‘zgartirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-020

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q12](../open-questions/README.md#q12)

**Given** rezka_master#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Ikki xil role bir xil refga ega sinov profili.

**When** aparatchi#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Biznes qarori ochiq (Q12). Tekshiriladigan kod natijasi — V2 R uchun ref, ERP ham ref va worker tarixi orqali baholaydi. Real katalogda IDlar kesishishi tasdiqlanmadi. Mos revision oshadi, yangi o‘lchov va tuzatish tarixi saqlanadi. Eski sikl, original muallif va issue slotlari saqlanadi. Oldingi revision bilan keyingi tahrir rad. O‘zgargan kirimga tayanadigan rollback qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Ochiq qaror Q12. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CORRECT-021

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q12](../open-questions/README.md#q12)

**Given** aparatchi#1 saqlagan Waiting WIP, to‘g‘ri revision va yaroqli o‘lchov bor. Ikki xil role bir xil refga ega sinov profili.

**When** rezka_master#1 kunlik ish orqali batchni tahrirlaydi.

**Then** Biznes qarori ochiq (Q12). Tekshiriladigan kod natijasi — V2 R uchun ref, ERP ham ref va worker tarixi orqali baholaydi. Real katalogda IDlar kesishishi tasdiqlanmadi. Mos revision oshadi, yangi o‘lchov va tuzatish tarixi saqlanadi. Eski sikl, original muallif va issue slotlari saqlanadi. Oldingi revision bilan keyingi tahrir rad. O‘zgargan kirimga tayanadigan rollback qayta tekshiriladi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/correct`

**Talab asosi** · Ochiq qaror Q12. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#correct).

Yaqin test — [`progress_batch_correction_updates_owned_waiting_batch_with_revision` · service_flow.rs:5807](../../../src/core/production_map/tests/service_flow.rs#L5807) · [`progress_batch_correction_rejects_in_use_or_other_workers_batch` · service_flow.rs:5897](../../../src/core/production_map/tests/service_flow.rs#L5897). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## REPRINT

### Boshqa xodimning WIP QRini qayta chop etish

**Flutter va state** · [`_load` · wip_history_sheet.dart:230](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/wip_history_sheet.dart#L230) · [`reprintWipQr` · wip_qr_reprint.dart:5](../../../../accord_mobile_v2/lib/src/features/production/data/wip_qr_reprint.dart#L5) · [`adminProgressQrReprint` · mobile_api_admin_progress_qr_declarations_part_04.dart:469](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L469)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Router** · [`production_routes` · production.rs:234](../../../src/http/router/mobile/admin_route_parts/production.rs#L234)

**Ruxsat** · A uchun umumiy reprint, R uchun batch.apparatus faol Cut doirasida. D/G yoki W ham maxsus tekshiruvdan o‘tadi.

**ERP, domen va saqlash** · [`production_map_progress_qr_reprint` · production_map_progress_qr_reprint.rs:40](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L40) · [`principal_can_reprint_progress_batch` · production_map_progress_qr_reprint.rs:135](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L135) · [`production_map_progress_qr_reprint` · production_map_progress_qr_reprint.rs:1](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L1) · [`progress_batch_by_qr` · queue_action_logs_for_orders.rs:124](../../../src/db/postgres_production_map_parts/queue_action_logs_for_orders.rs#L124)

**Yaqin testlar** · [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73) · [`test · a network reprint submits one copy with the original QR and batch` · wip_qr_reprint_test.dart:49](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L49)

**Yozma asos** · [`wip-route-continuity` · wip-route-continuity.md:3](../../../docs/wip-route-continuity.md#L3)

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REPRINT-001](../operations/04-wip.md#cr-reprint-001) | A1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-002](../operations/04-wip.md#cr-reprint-002) | R1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-003](../operations/04-wip.md#cr-reprint-003) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-004](../operations/04-wip.md#cr-reprint-004) | R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-005](../operations/04-wip.md#cr-reprint-005) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-006](../operations/04-wip.md#cr-reprint-006) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-007](../operations/04-wip.md#cr-reprint-007) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-008](../operations/04-wip.md#cr-reprint-008) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-009](../operations/04-wip.md#cr-reprint-009) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-010](../operations/04-wip.md#cr-reprint-010) | A1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-011](../operations/04-wip.md#cr-reprint-011) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-012](../operations/04-wip.md#cr-reprint-012) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPRINT-013](../operations/04-wip.md#cr-reprint-013) | R1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-REPRINT-001

**aparatchi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Printer opsiyalari va batch yaroqli.

**When** aparatchi#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarmoqqa uzatish hamda jismoniy chopni ajratish kerak. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-002

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Printer opsiyalari va batch yaroqli.

**When** rezka_master#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Tarmoqqa uzatish hamda jismoniy chopni ajratish kerak. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-003

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Non-training, ikkinchi aparatchiga tegishli boshqa apparat.

**When** aparatchi#2 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — principal_can_reprint_progress_batch A uchun ref yoki assignment bilan cheklanmagan. Correct alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-004

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Non-training, ikkinchi aparatchiga tegishli boshqa apparat.

**When** aparatchi#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — principal_can_reprint_progress_batch A uchun ref yoki assignment bilan cheklanmagan. Correct alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-005

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Master jamoa batchini tanlaydi.

**When** rezka_master#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Tekshiruv ishlab chiqargan apparatga bog‘liq, hozir turgan joyga emas. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-006

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Master jamoa batchini tanlaydi.

**When** rezka_master#2 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Tekshiruv ishlab chiqargan apparatga bog‘liq, hozir turgan joyga emas. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-007

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Bosmada yaratilgan, hozir Cut da turgan WIP.

**When** rezka_master#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Master uchun batch.apparatus Cut emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-008

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** admin#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-009

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** brigader#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-010

**aparatchi#1 → werka#1** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** aparatchi#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** werka#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** W1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-011

**rezka_master#1 → admin#1** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** admin#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-012

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** brigader#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPRINT-013

**rezka_master#1 → werka#1** · P1 · NOT_COVERED · [Q13](../open-questions/README.md#q13)

**Given** rezka_master#1 ning haqiqiy batchi va to‘g‘ri identifikatorlar. Vakolatli boshqa profil va mavjud QR.

**When** werka#1 QRni qayta chop etishni so‘raydi.

**Then** Biznes qarori ochiq (Q13). Tekshiriladigan kod natijasi — Handler boshqa muallifning QRini ham qabul qilishi mumkin. Print natijasi alohida. Mavjud batch bo‘yicha yorliq qayta tayyorlanadi. Ish egasi va chiqarilgan miqdor o‘zgarmaydi. Fizik chop javobi alohida tekshiriladi. Operator ayni QRni ishlatadi. Reprint yangi WIP yaratmaydi.

**Amal ijrochisi** W1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/progress-qr/reprint`

**Talab asosi** · Ochiq qaror Q13. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#reprint).

Yaqin test — [`test · missing printer fails before requesting a print` · wip_qr_reprint_test.dart:42](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) · [`test · server failures keep their status and local printing requires a job` · wip_qr_reprint_test.dart:73](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## DAILY

### Kunlik ish, master jamoasi va oldingi smena tarixi

**Flutter va state** · [`_loadHistory` · worker_daily_work_screen_state.dart:130](../../../../accord_mobile_v2/lib/src/features/shared/presentation/worker_daily_work_screen_state.dart#L130) · [`adminProgressQrHistory` · mobile_api_admin_progress_qr_declarations_part_04.dart:238](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart#L238)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Router** · [`production_routes` · production.rs:222](../../../src/http/router/mobile/admin_route_parts/production.rs#L222)

**Ruxsat** · Kunlik rejimda personal A yoki rezka_team bilan R. Oddiy worker_ref so‘rovida D/G uchun explicit ref.

**ERP, domen va saqlash** · [`progress_daily_history` · progress_qr.rs:358](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L358) · [`progress_daily_history` · progress_qr.rs:378](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L378) · [`progress_history_scope` · production_map_progress_qr_reprint.rs:109](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L109) · [`production_map_completed_orders` · send_production_map_live_message.rs:46](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L46) · [`read_detail` · worker_snapshot.rs:260](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L260) · [`production_map_progress_qr_history` · progress_qr.rs:315](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L315) · [`progress_daily_history` · progress_qr.rs:352](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L352) · [`progress_daily_history` · progress_qr.rs:377](../../../src/http/handlers/admin/production_maps/progress_qr.rs#L377) · [`progress_history_scope` · production_map_progress_qr_reprint.rs:113](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L113) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374)

**Yaqin testlar** · [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14) · [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315) · [`wip_production_times_survive_session_updates_and_all_history_reads` · resume_re_pause.rs:209](../../../tests/resume_re_pause.rs#L209) · [`test · Rezka master loads and pages team output for the selected day` · aparatchi_daily_work_test.dart:54](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart#L54) · [`test · personal daily history reads every page within the Tashkent day` · aparatchi_daily_work_test.dart:153](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart#L153) · [`test · overnight WIPs include midnight in Tashkent, excluding next day` · aparatchi_daily_work_test.dart:204](../../../../accord_mobile_v2/test/aparatchi_daily_work_test.dart#L204)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-DAILY-001](../operations/04-wip.md#cr-daily-001) | A1 → R1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-DAILY-002](../operations/04-wip.md#cr-daily-002) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-DAILY-003](../operations/04-wip.md#cr-daily-003) | A1 → A2 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-DAILY-004](../operations/04-wip.md#cr-daily-004) | R1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILY-005](../operations/04-wip.md#cr-daily-005) | R1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILY-006](../operations/04-wip.md#cr-daily-006) | R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILY-007](../operations/04-wip.md#cr-daily-007) | A1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILY-008](../operations/04-wip.md#cr-daily-008) | A1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILY-009](../operations/04-wip.md#cr-daily-009) | R1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILY-010](../operations/04-wip.md#cr-daily-010) | R1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILY-011](../operations/04-wip.md#cr-daily-011) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |

#### CR-DAILY-001

**aparatchi#1 → rezka_master#1** · P1 · COVERED

**Given** aparatchi#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Ikki ishlab chiqaruvchi, Cut chiqishi ko‘chgan, bir sahifada bittadan.

**When** rezka_master#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Master ikki sahifada jamoani ko‘radi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#daily).

Aniq dalil — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-DAILY-002

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Personal kunlik ish.

**When** aparatchi#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** So‘rovdagi boshqa ref personal doirani o‘zgartirmaydi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#daily).

Aniq dalil — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-DAILY-003

**aparatchi#1 → aparatchi#2** · P1 · COVERED

**Given** aparatchi#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. A2 rezka_team=true orqali jamoa tarixini so‘raydi.

**When** aparatchi#2 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#daily).

Aniq dalil — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-DAILY-004

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Producer Cut va kun oralig‘i mos.

**When** rezka_master#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — R tarixida ishlab chiqaruvchi apparat bo‘yicha filtr qo‘llanadi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#daily).

Yaqin test — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14) · [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILY-005

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Producer Cut va kun oralig‘i mos.

**When** rezka_master#2 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — R tarixida ishlab chiqaruvchi apparat bo‘yicha filtr qo‘llanadi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#daily).

Yaqin test — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14) · [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILY-006

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. A1 master yoki jamoa kunlik hisobotini so‘raydi.

**When** aparatchi#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Shaxsiy kunni team endpoint parametri bilan jamoaga o‘zgartirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#daily).

Yaqin test — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14) · [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILY-007

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Kunlik mode emas. Maqsadli ref bilan oddiy tarix.

**When** admin#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rahbarning so‘roviga kerakli worker_ref beriladi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#daily).

Yaqin test — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14) · [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILY-008

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Kunlik mode emas. Maqsadli ref bilan oddiy tarix.

**When** brigader#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rahbarning so‘roviga kerakli worker_ref beriladi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#daily).

Yaqin test — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14) · [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILY-009

**rezka_master#1 → admin#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Kunlik mode emas. Maqsadli ref bilan oddiy tarix.

**When** admin#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rahbarning so‘roviga kerakli worker_ref beriladi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#daily).

Yaqin test — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14) · [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILY-010

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. Kunlik mode emas. Maqsadli ref bilan oddiy tarix.

**When** brigader#1 kerakli kun, cursor va profil bilan tarixni yangilaydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Rahbarning so‘roviga kerakli worker_ref beriladi. Personal tarixda principal ref, Rezka jamoasida producer apparati bo‘yicha saralanadi. Yangi joy tarixiy egani almashtirmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#daily).

Yaqin test — [`rezka_master_daily_history_is_scoped_by_producer_date_and_cursor` · rezka_master.rs:14](../../../src/http/admin_route_tests/rezka_master.rs#L14) · [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILY-011

**aparatchi#1 → aparatchi#2** · P1 · COVERED

**Given** aparatchi#1 WIP chiqargan. Keyin rulon boshqa uskunaga ko‘chgan. A1 ning oldingi smenadagi tarixiy eventi A2 ga biriktirilgan Cut da bor.

**When** A2 GET sequence detail bilan avvalgi smena ishini ochadi.

**Then** Boshqa apparatdagi A2 ning o‘z tarixi avval yetarli bo‘lmagan. Bitta canonical order 200. Scope’da bo‘lmagan tarix yolg‘iz o‘zi detailni ochmaydi. Keyingi cursor orqali qolgan tarix. Reprint va correction alohida ruxsatda.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/progress-qr/history`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#daily).

Aniq dalil — [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315). [Bajarildi · E02](../test-coverage/runs.md).


## OUTPUT

### Ishlab chiqarish statistikasi va qatnashchilar

**Flutter va state** · [`_load` · stage_participants.dart:34](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/stage_participants.dart#L34) · [`adminStageParticipants` · mobile_api_admin_stage_participants.dart:49](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_stage_participants.dart#L49) · [`adminProductionMapAudit` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart:88](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L88) · [`adminWipBatches` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:319](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L319)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants` · `GET /v1/mobile/admin/production-maps/audit` · `GET /v1/mobile/admin/production-maps/closed-orders`

**Router** · [`production_routes` · production.rs:4](../../../src/http/router/mobile/admin_route_parts/production.rs#L4) · [`production_routes` · production.rs:6](../../../src/http/router/mobile/admin_route_parts/production.rs#L6) · [`production_routes` · production.rs:34](../../../src/http/router/mobile/admin_route_parts/production.rs#L34) · [`production_routes` · production.rs:174](../../../src/http/router/mobile/admin_route_parts/production.rs#L174)

**Ruxsat** · Output uchun D/G keng yoki assignment scope. Stage-participants aniq AdminAccess. Audit alohida read huquqi bilan.

**ERP, domen va saqlash** · [`production_map_stage_participants` · participants.rs:15](../../../src/http/handlers/admin/production_maps/participants.rs#L15) · [`project_participants` · participants.rs:76](../../../src/core/production_map/participants.rs#L76) · [`project_participants` · participants.rs:120](../../../src/core/production_map/participants.rs#L120) · [`production_map_output_stats` · output_stats.rs:35](../../../src/http/handlers/admin/production_maps/output_stats.rs#L35) · [`production_map_output_stats` · output_stats.rs:7](../../../src/http/handlers/admin/production_maps/output_stats.rs#L7) · [`try_from` · output_stats.rs:74](../../../src/core/production_map/output_stats.rs#L74) · [`boundaries` · output_stats.rs:125](../../../src/core/production_map/output_stats.rs#L125) · [`production_map_stage_participants` · participants.rs:10](../../../src/http/handlers/admin/production_maps/participants.rs#L10) · [`stage_participants` · participants.rs:22](../../../src/core/production_map/participants.rs#L22) · [`production_map_audit` · part_01.rs:1](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L1) · [`audit_production_workflow` · service_audit.rs:10](../../../src/core/production_map/service_audit.rs#L10) · [`audit_duplicate_qr_groups` · audit_qr.rs:20](../../../src/core/production_map/audit_qr.rs#L20) · [`production_map_closed_orders` · send_production_map_live_message.rs:191](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L191) · [`SQL · output_stats` · output_stats.sql:3](../../../src/db/postgres_production_map/output_stats.sql#L3) · [`SQL · output_stats` · output_stats.sql:41](../../../src/db/postgres_production_map/output_stats.sql#L41) · [`SQL · output_stats` · output_stats.sql:93](../../../src/db/postgres_production_map/output_stats.sql#L93) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:322](../../../migrations/postgres/0001_mini_erp_foundation.sql#L322) · [`SQL · 0223_read_time_qr_audit` · 0223_read_time_qr_audit.sql:1](../../../migrations/postgres/0223_read_time_qr_audit.sql#L1)

**Yaqin testlar** · [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252) · [`production_workflow_audit_reports_duplicate_qr_and_unknown_order_batch` · audit.rs:13](../../../src/core/production_map/tests/audit.rs#L13) · [`output_stats_authentication_and_scope_are_isolated_per_request` · output_stats.rs:116](../../../src/http/admin_route_tests/output_stats.rs#L116) · [`output_stats_rejects_bad_queries_and_mutating_methods_before_store_access` · output_stats.rs:162](../../../src/http/admin_route_tests/output_stats.rs#L162) · [`local_midnight_and_monday_boundaries_are_exclusive` · tests.rs:21](../../../src/core/production_map/output_stats/tests.rs#L21) · [`spring_gap_and_fall_repetition_preserve_real_hour_offsets` · tests.rs:46](../../../src/core/production_map/output_stats/tests.rs#L46) · [`output_stats_postgres_contracts` · tests.rs:170](../../../src/db/postgres_production_map/output_stats/tests.rs#L170) · [`closed_order_logs_include_freeze_lifecycle_events` · order_control.rs:892](../../../src/core/production_map/tests/order_control.rs#L892)

**Yozma asos** · [`production-output-stats` · production-output-stats.md:3](../../../docs/production-output-stats.md#L3)

**Obyektlar** · asl QR, batch_id, WIP status, parent lineage, producer, bandlik va miqdor.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-OUTPUT-001](../operations/04-wip.md#cr-output-001) | A1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-OUTPUT-002](../operations/04-wip.md#cr-output-002) | R1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-OUTPUT-003](../operations/04-wip.md#cr-output-003) | A1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-004](../operations/04-wip.md#cr-output-004) | A1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-005](../operations/04-wip.md#cr-output-005) | A1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-006](../operations/04-wip.md#cr-output-006) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-007](../operations/04-wip.md#cr-output-007) | R1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-008](../operations/04-wip.md#cr-output-008) | R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-009](../operations/04-wip.md#cr-output-009) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-010](../operations/04-wip.md#cr-output-010) | R1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-011](../operations/04-wip.md#cr-output-011) | A1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-012](../operations/04-wip.md#cr-output-012) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-013](../operations/04-wip.md#cr-output-013) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-014](../operations/04-wip.md#cr-output-014) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-015](../operations/04-wip.md#cr-output-015) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-016](../operations/04-wip.md#cr-output-016) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-017](../operations/04-wip.md#cr-output-017) | R1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-018](../operations/04-wip.md#cr-output-018) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-019](../operations/04-wip.md#cr-output-019) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-020](../operations/04-wip.md#cr-output-020) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-OUTPUT-021](../operations/04-wip.md#cr-output-021) | A1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-OUTPUT-022](../operations/04-wip.md#cr-output-022) | A1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-OUTPUT-023](../operations/04-wip.md#cr-output-023) | R1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-OUTPUT-024](../operations/04-wip.md#cr-output-024) | R1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-OUTPUT-001

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. To‘g‘ri stage_node_id va apparatus.

**When** D1 stage-participants oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Role va ref bo‘yicha shaxslar ajratiladi. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217).

#### CR-OUTPUT-002

**rezka_master#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. To‘g‘ri stage_node_id va apparatus.

**When** D1 stage-participants oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Role va ref bo‘yicha shaxslar ajratiladi. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217).

#### CR-OUTPUT-003

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** brigader#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-004

**aparatchi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** aparatchi#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-005

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** aparatchi#2 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-006

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** rezka_master#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-007

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** brigader#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-008

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** aparatchi#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-009

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** rezka_master#1 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-010

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Standart profil uchun aynan stage-participants.

**When** rezka_master#2 admin stage-participants ni so‘raydi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — G ham AdminAccess olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-011

**aparatchi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** aparatchi#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-012

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** aparatchi#2 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** A2 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-013

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** rezka_master#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-014

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** admin#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-015

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** brigader#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** shart bajarilsa asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-016

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** aparatchi#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** A1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-017

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** rezka_master#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** R1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-018

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** rezka_master#2 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** R2 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-019

**rezka_master#1 → admin#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** admin#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-020

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Output stats.

**When** brigader#1 output-stats oladi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — Operator uchun assigned apparatlar va ko‘rsatilgan ID qayta tekshiriladi. D/G umumiy kesim olishi mumkin. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** shart bajarilsa asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/output-stats` · `GET /v1/mobile/admin/production-maps/stage-participants`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`stage_participants_distinguishes_starter_handoff_and_current_work` · participants.rs:217](../../../src/core/production_map/participants.rs#L217) · [`stage_participants_only_include_legacy_records_when_machine_is_unambiguous` · participants.rs:252](../../../src/core/production_map/participants.rs#L252). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-OUTPUT-021

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Yopilgan order tarixi, avvalgi freeze yoki ish hodisalari bor.

**When** admin#1 audit va closed-orders tarixini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — History actor joriy ijrochi bilan almashtirilmasligi kerak. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/audit` · `GET /v1/mobile/admin/production-maps/closed-orders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`closed_order_logs_include_freeze_lifecycle_events` · order_control.rs:892](../../../src/core/production_map/tests/order_control.rs#L892).

#### CR-OUTPUT-022

**aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q41](../open-questions/README.md#q41)

**Given** aparatchi#1 bir yoki bir necha bosqichda ish qilgan. Yopilgan order tarixi, avvalgi freeze yoki ish hodisalari bor.

**When** brigader#1 audit va closed-orders tarixini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — History actor joriy ijrochi bilan almashtirilmasligi kerak. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish A1 · **Keyin** asl partiya yoki ish A1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/audit` · `GET /v1/mobile/admin/production-maps/closed-orders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`closed_order_logs_include_freeze_lifecycle_events` · order_control.rs:892](../../../src/core/production_map/tests/order_control.rs#L892).

#### CR-OUTPUT-023

**rezka_master#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Yopilgan order tarixi, avvalgi freeze yoki ish hodisalari bor.

**When** admin#1 audit va closed-orders tarixini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — History actor joriy ijrochi bilan almashtirilmasligi kerak. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** D1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/audit` · `GET /v1/mobile/admin/production-maps/closed-orders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`closed_order_logs_include_freeze_lifecycle_events` · order_control.rs:892](../../../src/core/production_map/tests/order_control.rs#L892).

#### CR-OUTPUT-024

**rezka_master#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q41](../open-questions/README.md#q41)

**Given** rezka_master#1 bir yoki bir necha bosqichda ish qilgan. Yopilgan order tarixi, avvalgi freeze yoki ish hodisalari bor.

**When** brigader#1 audit va closed-orders tarixini ochadi.

**Then** Biznes qarori ochiq (Q41). Tekshiriladigan kod natijasi — History actor joriy ijrochi bilan almashtirilmasligi kerak. Aggregate yoki aniq scope ichidagi shaxslar qaytadi. Snapshot va eventlar o‘zgarmaydi. Rahbar parallel ishtirokchilar, output va sabablarni tarixdan tekshiradi.

**Amal ijrochisi** G1 · **Avval** asl partiya yoki ish R1 · **Keyin** asl partiya yoki ish R1 saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/audit` · `GET /v1/mobile/admin/production-maps/closed-orders`

**Talab asosi** · Ochiq qaror Q41. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#output).

Yaqin test — [`closed_order_logs_include_freeze_lifecycle_events` · order_control.rs:892](../../../src/core/production_map/tests/order_control.rs#L892).
