# Hisobot

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Bosma astatka, qaytim va interval](../operations/13-hisobot.md#bosreport) | 15 | 4 | 0 | 11 | 0 | 0 | 4 |
| [Laminatsiya, sovuq yelim va lak bo‘yicha oddiy hisobot](../operations/13-hisobot.md#lamreport) | 8 | 2 | 0 | 6 | 0 | 0 | 2 |
| [Qatlamlar bilan smenani topshirish va to‘liq yopish](../operations/13-hisobot.md#lamshift) | 14 | 0 | 7 | 7 | 0 | 0 | 0 |
| [Laminatsiya qoldig‘i yorliq siyosati](../operations/13-hisobot.md#labelset) | 9 | 2 | 7 | 0 | 0 | 0 | 2 |
| [Bajarilgan ish, to‘liq yopilgan order va qayta ko‘rish](../operations/13-hisobot.md#archive) | 26 | 5 | 11 | 10 | 0 | 0 | 5 |
| [Ishlab chiqarish kartasidagi order fotosi](../operations/13-hisobot.md#image) | 24 | 0 | 0 | 24 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## BOSREPORT

### Bosma astatka, qaytim va interval

**Flutter va state** · [`_runAstatkaReport` · read_only_sheet.dart:2850](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L2850) · [`adminBosmaAstatkaReport` · mobile_api_admin_bosma_astatka.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_bosma_astatka.dart#L85) · [`adminRecloseReactivatedWork` · mobile_api_reactivation_reclose.dart:66](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_reactivation_reclose.dart#L66)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Router** · [`production_routes` · production.rs:186](../../../src/http/router/mobile/admin_route_parts/production.rs#L186) · [`production_routes` · production.rs:10](../../../src/http/router/mobile/admin_route_parts/production.rs#L10)

**Ruxsat** · Admin workspace yoki kerakli queue huquqi va tegishli canonical uskuna. Begona uskuna yoki boshqa turdagi bosqich yetarli emas. A1 bilan report yozuvchining ref tengligi bu yo‘lda alohida tekshirilmaydi. Qaytim ma’lumoti va rasm egasi tekshiriladi.

**ERP, domen va saqlash** · [`production_map_bosma_astatka` · astatka.rs:55](../../../src/http/handlers/admin/production_maps/astatka.rs#L55) · [`record_bosma_astatka` · bosma.rs:88](../../../src/core/production_map/astatka/bosma.rs#L88) · [`commit_report_tx` · stage_execution.rs:153](../../../src/db/postgres_production_map/stage_execution.rs#L153) · [`commit_report_tx` · stage_execution.rs:194](../../../src/db/postgres_production_map/stage_execution.rs#L194) · [`commit_report_tx` · stage_execution.rs:200](../../../src/db/postgres_production_map/stage_execution.rs#L200) · [`commit_report_tx` · stage_execution.rs:213](../../../src/db/postgres_production_map/stage_execution.rs#L213) · [`production_map_bosma_astatka` · astatka.rs:29](../../../src/http/handlers/admin/production_maps/astatka.rs#L29) · [`production_map_bosma_astatka` · astatka.rs:93](../../../src/http/handlers/admin/production_maps/astatka.rs#L93) · [`record_bosma_astatka` · bosma.rs:27](../../../src/core/production_map/astatka/bosma.rs#L27) · [`record_bosma_astatka` · bosma.rs:57](../../../src/core/production_map/astatka/bosma.rs#L57) · [`commit_report_tx` · stage_execution.rs:207](../../../src/db/postgres_production_map/stage_execution.rs#L207)

**Yaqin testlar** · [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:16](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L16) · [`bosma_astatka_postgres_roundtrip_without_production_output` · bosma_astatka.rs:6](../../../src/db/tests/bosma_astatka.rs#L6) · [`test · Bosma astatka keeps one request key across an uncertain retry` · waste_bins_test.dart:480](../../../../accord_mobile_v2/test/waste_bins_test.dart#L480)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Ish boshlanmasdan Reclose](../operations/01-sessiya.md#reclose)

**Obyektlar** · order, apparatus, davr, report muallifi, miqdor va tarix.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-BOSREPORT-001](../operations/13-hisobot.md#cr-bosreport-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-BOSREPORT-002](../operations/13-hisobot.md#cr-bosreport-002) | D1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-BOSREPORT-003](../operations/13-hisobot.md#cr-bosreport-003) | D1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-BOSREPORT-004](../operations/13-hisobot.md#cr-bosreport-004) | D1 → D1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-BOSREPORT-005](../operations/13-hisobot.md#cr-bosreport-005) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-006](../operations/13-hisobot.md#cr-bosreport-006) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-007](../operations/13-hisobot.md#cr-bosreport-007) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-008](../operations/13-hisobot.md#cr-bosreport-008) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-009](../operations/13-hisobot.md#cr-bosreport-009) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-010](../operations/13-hisobot.md#cr-bosreport-010) | A1 → A2 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-011](../operations/13-hisobot.md#cr-bosreport-011) | A1 → D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-012](../operations/13-hisobot.md#cr-bosreport-012) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-013](../operations/13-hisobot.md#cr-bosreport-013) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-014](../operations/13-hisobot.md#cr-bosreport-014) | D1 → D2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BOSREPORT-015](../operations/13-hisobot.md#cr-bosreport-015) | R1 → D1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-BOSREPORT-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning bosma orderi bor. Running, Paused va Completed holatlarida bir xil requestni takrorlash.

**When** aparatchi#1 hisobot yuboradi.

**Then** Report bir xil. Queue, sequence, session, WIP, loglar, controls va chop soni testda o‘zgarmagan. Report va tegishli waste yozuvi, qaytim ma’lumoti sender bilan. Saqlangan oxirgi to_at yoki birinchi Start interval boshi. Yangi WIP, chiqish yoki to‘g‘ridan-to‘g‘ri stock sarfi yo‘q. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bosreport).

Aniq dalil — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:161](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L161). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-BOSREPORT-002

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 ning bosma orderi bor. Pending xarita hali boshlanmagan.

**When** aparatchi#1 hisobot yuboradi.

**Then** 409. Hisobot yaratilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bosreport).

Aniq dalil — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:71](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L71). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-BOSREPORT-003

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 ning bosma orderi bor. A1 uskunaga biriktirilmagan.

**When** aparatchi#1 hisobot yuboradi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bosreport).

Aniq dalil — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:81](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L81). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-BOSREPORT-004

**admin#1 → admin#1** · P0 · COVERED

**Given** admin#1 ning bosma orderi bor. Admin boshqa operation uchun Bosma yuboradi.

**When** admin#1 hisobot yuboradi.

**Then** Apparat turi majburiy. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bosreport).

Aniq dalil — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:85](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L85). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-BOSREPORT-005

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 ning bosma orderi bor. Shu apparatda boshqa ruxsatli xodim yoki boshqaruvchi.

**When** aparatchi#2 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Report muallifi yangi actor. Session worker bo‘yicha tenglik bu yo‘lda topilmadi. Report va tegishli waste yozuvi, qaytim ma’lumoti sender bilan. Saqlangan oxirgi to_at yoki birinchi Start interval boshi. Yangi WIP, chiqish yoki to‘g‘ridan-to‘g‘ri stock sarfi yo‘q. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Ochiq qaror Q30. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:161](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L161). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-006

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 ning bosma orderi bor. Shu apparatda boshqa ruxsatli xodim yoki boshqaruvchi.

**When** brigader#1 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Report muallifi yangi actor. Session worker bo‘yicha tenglik bu yo‘lda topilmadi. Report va tegishli waste yozuvi, qaytim ma’lumoti sender bilan. Saqlangan oxirgi to_at yoki birinchi Start interval boshi. Yangi WIP, chiqish yoki to‘g‘ridan-to‘g‘ri stock sarfi yo‘q. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot G1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Ochiq qaror Q30. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:161](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L161). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-007

**aparatchi#1 → admin#1** · P0 · NOT_COVERED · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 ning bosma orderi bor. Shu apparatda boshqa ruxsatli xodim yoki boshqaruvchi.

**When** admin#1 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Report muallifi yangi actor. Session worker bo‘yicha tenglik bu yo‘lda topilmadi. Report va tegishli waste yozuvi, qaytim ma’lumoti sender bilan. Saqlangan oxirgi to_at yoki birinchi Start interval boshi. Yangi WIP, chiqish yoki to‘g‘ridan-to‘g‘ri stock sarfi yo‘q. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot D1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Ochiq qaror Q30. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:161](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L161). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-008

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ning bosma orderi bor. R bosma hisobotini yuboradi.

**When** rezka_master#1 hisobot yuboradi.

**Then** R yo‘li va Cut doirasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:16](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L16) · [`bosma_astatka_postgres_roundtrip_without_production_output` · bosma_astatka.rs:6](../../../src/db/tests/bosma_astatka.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-009

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ning bosma orderi bor. R bosma hisobotini yuboradi.

**When** rezka_master#1 hisobot yuboradi.

**Then** R yo‘li va Cut doirasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:16](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L16) · [`bosma_astatka_postgres_roundtrip_without_production_output` · bosma_astatka.rs:6](../../../src/db/tests/bosma_astatka.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-010

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 ning bosma orderi bor. Reopen qilingan paused orderda o‘rtadagi shaxs astatka topshirdi.

**When** aparatchi#1 Reclose qiladi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Faqat waste va bo‘yoq qoldig‘i bilan legacy output o‘lchovini ajratish shart. PG da meter, kg yoki bobina bor hisobot reclose markerini olib tashlaydi. Faqat izoh yoki qaytimning o‘zi uni sarflamaydi. Boshqa Reclose shartlari qoladi. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:161](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L161). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-011

**aparatchi#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 ning bosma orderi bor. Reopen qilingan paused orderda o‘rtadagi shaxs astatka topshirdi.

**When** aparatchi#1 Reclose qiladi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Faqat waste va bo‘yoq qoldig‘i bilan legacy output o‘lchovini ajratish shart. PG da meter, kg yoki bobina bor hisobot reclose markerini olib tashlaydi. Faqat izoh yoki qaytimning o‘zi uni sarflamaydi. Boshqa Reclose shartlari qoladi. Keyingi hisobot intervalni davom ettiradi. Completed bo‘lsa bosqichga hisobot belgisi tushishi mumkin.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:161](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L161). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-012

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ning bosma orderi bor. R Bosma bo‘yicha hisobot bermoqchi.

**When** rezka_master#2 hisobot yuboradi.

**Then** Cut vakolati Bosma operatori vakolati emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:16](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L16) · [`bosma_astatka_postgres_roundtrip_without_production_output` · bosma_astatka.rs:6](../../../src/db/tests/bosma_astatka.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-013

**admin#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** admin#1 ning bosma orderi bor. R Bosma bo‘yicha hisobot bermoqchi.

**When** rezka_master#1 hisobot yuboradi.

**Then** Cut vakolati Bosma operatori vakolati emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:16](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L16) · [`bosma_astatka_postgres_roundtrip_without_production_output` · bosma_astatka.rs:6](../../../src/db/tests/bosma_astatka.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-014

**admin#1 → admin#2** · P0 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 ning bosma orderi bor. Tanlangan uskuna Cut.

**When** admin#2 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Boshqaruv roli noto‘g‘ri texnologiyadan Bosma hisoboti yarata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** oldingi ish yoki hisobot D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:16](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L16) · [`bosma_astatka_postgres_roundtrip_without_production_output` · bosma_astatka.rs:6](../../../src/db/tests/bosma_astatka.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BOSREPORT-015

**rezka_master#1 → admin#1** · P0 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 ning bosma orderi bor. Tanlangan uskuna Cut.

**When** admin#1 hisobot yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Boshqaruv roli noto‘g‘ri texnologiyadan Bosma hisoboti yarata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/reactivation/reclose`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bosreport).

Yaqin test — [`bosma_astatka_http_reports_without_changing_running_paused_or_completed_work` · bosma_astatka.rs:16](../../../src/http/admin_route_tests/queue_progress/bosma_astatka.rs#L16) · [`bosma_astatka_postgres_roundtrip_without_production_output` · bosma_astatka.rs:6](../../../src/db/tests/bosma_astatka.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## LAMREPORT

### Laminatsiya, sovuq yelim va lak bo‘yicha oddiy hisobot

**Flutter va state** · [`_runAstatkaReport` · read_only_sheet.dart:2864](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L2864) · [`adminLaminationAstatkaSnapshot` · mobile_api_admin_layer_remainders.dart:396](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L396) · [`adminLaminatsiyaAstatkaReport` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:420](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L420) · [`adminLaminationAstatkaSnapshot` · mobile_api_admin_layer_remainders.dart:404](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L404)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/laminatsiya-astatka` · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Router** · [`production_routes` · production.rs:190](../../../src/http/router/mobile/admin_route_parts/production.rs#L190)

**Ruxsat** · Admin workspace yoki kerakli queue huquqi va tegishli canonical uskuna. Begona uskuna yoki boshqa turdagi bosqich yetarli emas.  Oddiy reportda layer_remainders va layer_remainder_weights berilmaydi.

**ERP, domen va saqlash** · [`production_map_laminatsiya_astatka` · astatka.rs:232](../../../src/http/handlers/admin/production_maps/astatka.rs#L232) · [`record_laminatsiya_astatka` · service.rs:38](../../../src/core/production_map/astatka/service.rs#L38) · [`record_laminatsiya_astatka` · service.rs:68](../../../src/core/production_map/astatka/service.rs#L68) · [`commit_report_tx` · stage_execution.rs:153](../../../src/db/postgres_production_map/stage_execution.rs#L153) · [`commit_report_tx` · stage_execution.rs:194](../../../src/db/postgres_production_map/stage_execution.rs#L194) · [`commit_report_tx` · stage_execution.rs:200](../../../src/db/postgres_production_map/stage_execution.rs#L200) · [`commit_report_tx` · stage_execution.rs:213](../../../src/db/postgres_production_map/stage_execution.rs#L213) · [`production_map_laminatsiya_astatka` · astatka.rs:193](../../../src/http/handlers/admin/production_maps/astatka.rs#L193) · [`production_map_laminatsiya_astatka` · astatka.rs:310](../../../src/http/handlers/admin/production_maps/astatka.rs#L310) · [`record_laminatsiya_astatka` · service.rs:11](../../../src/core/production_map/astatka/service.rs#L11) · [`put_laminatsiya_astatka_report_tx` · helpers.rs:112](../../../src/db/postgres_production_map/astatka/helpers.rs#L112)

**Yaqin testlar** · [`laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor` · service_flow.rs:4112](../../../src/core/production_map/tests/service_flow.rs#L4112) · [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96) · [`test · laminatsiya astatka preserves apparatus $apparatus and sends remainders and waste $quantity` · laminatsiya_astatka_api_test.dart:28](../../../../accord_mobile_v2/test/laminatsiya_astatka_api_test.dart#L28)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order, apparatus, davr, report muallifi, miqdor va tarix.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-LAMREPORT-001](../operations/13-hisobot.md#cr-lamreport-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-LAMREPORT-002](../operations/13-hisobot.md#cr-lamreport-002) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-LAMREPORT-003](../operations/13-hisobot.md#cr-lamreport-003) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMREPORT-004](../operations/13-hisobot.md#cr-lamreport-004) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMREPORT-005](../operations/13-hisobot.md#cr-lamreport-005) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMREPORT-006](../operations/13-hisobot.md#cr-lamreport-006) | A1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMREPORT-007](../operations/13-hisobot.md#cr-lamreport-007) | A1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMREPORT-008](../operations/13-hisobot.md#cr-lamreport-008) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-LAMREPORT-001

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 tegishli apparatda ish bajargan. Aktiv laminatsiya, keyin yana hisobot.

**When** aparatchi#1 oddiy astatka yuboradi.

**Then** Ruxsatli nol va oldingi vaqt chegarasi. Avvalgi intervalning oxiri yoki birinchi bajarilishdan hisoblanadi. Report worker, tara, chiqindi va qoldiq miqdorlarini saqlaydi. Tarkibli smena topshirish alohida. Faqat hisobot orqali yangi qoldiq QR yaratilmaydi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#lamreport).

Aniq dalil — [`laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor` · service_flow.rs:4112](../../../src/core/production_map/tests/service_flow.rs#L4112). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-LAMREPORT-002

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 tegishli apparatda ish bajargan. Cold Glue uchun mos canonical ID.

**When** aparatchi#1 oddiy astatka yuboradi.

**Then** Laminatsiya bilan bir xil hisobot qoidasi, o‘z apparat tarixi. Avvalgi intervalning oxiri yoki birinchi bajarilishdan hisoblanadi. Report worker, tara, chiqindi va qoldiq miqdorlarini saqlaydi. Tarkibli smena topshirish alohida. Faqat hisobot orqali yangi qoldiq QR yaratilmaydi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#lamreport).

Aniq dalil — [`cold_glue_astatka_uses_order_timeline_and_own_apparatus_identity` · service_flow.rs:4117](../../../src/core/production_map/tests/service_flow.rs#L4117). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-LAMREPORT-003

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Ayni apparat scope da boshqa shaxs.

**When** aparatchi#2 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Actor reportga yoziladi, ishning avvalgi egasi almashmaydi. Avvalgi intervalning oxiri yoki birinchi bajarilishdan hisoblanadi. Report worker, tara, chiqindi va qoldiq miqdorlarini saqlaydi. Tarkibli smena topshirish alohida. Faqat hisobot orqali yangi qoldiq QR yaratilmaydi.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q30. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamreport).

Yaqin test — [`laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor` · service_flow.rs:4112](../../../src/core/production_map/tests/service_flow.rs#L4112). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMREPORT-004

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Ayni apparat scope da boshqa shaxs.

**When** brigader#1 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Actor reportga yoziladi, ishning avvalgi egasi almashmaydi. Avvalgi intervalning oxiri yoki birinchi bajarilishdan hisoblanadi. Report worker, tara, chiqindi va qoldiq miqdorlarini saqlaydi. Tarkibli smena topshirish alohida. Faqat hisobot orqali yangi qoldiq QR yaratilmaydi.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot G1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q30. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamreport).

Yaqin test — [`laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor` · service_flow.rs:4112](../../../src/core/production_map/tests/service_flow.rs#L4112). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMREPORT-005

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Ayni apparat scope da boshqa shaxs.

**When** admin#1 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Actor reportga yoziladi, ishning avvalgi egasi almashmaydi. Avvalgi intervalning oxiri yoki birinchi bajarilishdan hisoblanadi. Report worker, tara, chiqindi va qoldiq miqdorlarini saqlaydi. Tarkibli smena topshirish alohida. Faqat hisobot orqali yangi qoldiq QR yaratilmaydi.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot D1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q30. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamreport).

Yaqin test — [`laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor` · service_flow.rs:4112](../../../src/core/production_map/tests/service_flow.rs#L4112). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMREPORT-006

**aparatchi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Lak yo‘lida plyonka qoldig‘i noldan farqli.

**When** aparatchi#1 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Bu bosqich uchun plyonka miqdori mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamreport).

Yaqin test — [`laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor` · service_flow.rs:4112](../../../src/core/production_map/tests/service_flow.rs#L4112) · [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMREPORT-007

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Lak yo‘lida plyonka qoldig‘i noldan farqli.

**When** aparatchi#2 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Bu bosqich uchun plyonka miqdori mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamreport).

Yaqin test — [`laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor` · service_flow.rs:4112](../../../src/core/production_map/tests/service_flow.rs#L4112) · [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMREPORT-008

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 tegishli apparatda ish bajargan. Laminatsiya apparatidagi master so‘rovi.

**When** rezka_master#1 oddiy astatka yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — R Cut bilan chegaralangan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamreport).

Yaqin test — [`laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor` · service_flow.rs:4112](../../../src/core/production_map/tests/service_flow.rs#L4112) · [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## LAMSHIFT

### Qatlamlar bilan smenani topshirish va to‘liq yopish

**Flutter va state** · [`_runIntegratedLaminationAstatka` · layer_remainders.dart:35](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/layer_remainders.dart#L35) · [`_runIntegratedLaminationAstatka` · layer_remainders.dart:179](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/layer_remainders.dart#L179) · [`adminSubmitLaminationAstatka` · mobile_api_admin_layer_remainders.dart:422](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L422) · [`adminLaminatsiyaAstatkaReport` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:420](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L420) · [`adminLaminationAstatkaSnapshot` · mobile_api_admin_layer_remainders.dart:404](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L404)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/laminatsiya-astatka` · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Router** · [`production_routes` · production.rs:190](../../../src/http/router/mobile/admin_route_parts/production.rs#L190)

**Ruxsat** · Admin workspace yoki kerakli queue huquqi va tegishli canonical uskuna. Begona uskuna yoki boshqa turdagi bosqich yetarli emas.  Actor/ref va request_id, session ID, aniq source to‘plami, har birining revisioni va netto. Active yoki Complete so‘rovida worker_ref tengligi shart.

**ERP, domen va saqlash** · [`record_laminatsiya_astatka_shift` · lamination_shift.rs:229](../../../src/core/production_map/astatka/lamination_shift.rs#L229) · [`record_laminatsiya_astatka_shift` · lamination_shift.rs:327](../../../src/core/production_map/astatka/lamination_shift.rs#L327) · [`commit_laminatsiya_astatka` · lamination_astatka.rs:121](../../../src/db/postgres_production_map/lamination_astatka.rs#L121) · [`commit_laminatsiya_astatka` · lamination_astatka.rs:169](../../../src/db/postgres_production_map/lamination_astatka.rs#L169) · [`commit_laminatsiya_astatka` · lamination_astatka.rs:202](../../../src/db/postgres_production_map/lamination_astatka.rs#L202) · [`production_map_laminatsiya_astatka` · astatka.rs:264](../../../src/http/handlers/admin/production_maps/astatka.rs#L264) · [`record_laminatsiya_astatka_shift` · lamination_shift.rs:147](../../../src/core/production_map/astatka/lamination_shift.rs#L147) · [`record_laminatsiya_astatka_shift` · lamination_shift.rs:248](../../../src/core/production_map/astatka/lamination_shift.rs#L248) · [`record_laminatsiya_astatka_shift` · lamination_shift.rs:295](../../../src/core/production_map/astatka/lamination_shift.rs#L295) · [`commit_laminatsiya_astatka` · lamination_astatka.rs:42](../../../src/db/postgres_production_map/lamination_astatka.rs#L42) · [`commit_laminatsiya_astatka` · lamination_astatka.rs:139](../../../src/db/postgres_production_map/lamination_astatka.rs#L139) · [`commit_laminatsiya_astatka` · lamination_astatka.rs:315](../../../src/db/postgres_production_map/lamination_astatka.rs#L315)

**Yaqin testlar** · [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56) · [`opening_remainders_keep_their_passport_and_scan_as_opening_wip` · lamination_opening_wip_remainder.rs:25](../../../tests/lamination_opening_wip_remainder.rs#L25) · [`two_kg_fields_commit_pause_and_complete_with_original_wip_and_stable_retry` · lamination_labels.rs:5](../../../tests/work_reactivation/lamination_labels.rs#L5) · [`test · two kg fields submit source revisions and the same persisted request` · lamination_layer_remainder_api_test.dart:219](../../../../accord_mobile_v2/test/lamination_layer_remainder_api_test.dart#L219)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Smena topshirish va jismoniy rulonni yechish](../operations/01-sessiya.md#shift)

**Obyektlar** · order, apparatus, davr, report muallifi, miqdor va tarix.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-LAMSHIFT-001](../operations/13-hisobot.md#cr-lamshift-001) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAMSHIFT-002](../operations/13-hisobot.md#cr-lamshift-002) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAMSHIFT-003](../operations/13-hisobot.md#cr-lamshift-003) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAMSHIFT-004](../operations/13-hisobot.md#cr-lamshift-004) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAMSHIFT-005](../operations/13-hisobot.md#cr-lamshift-005) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMSHIFT-006](../operations/13-hisobot.md#cr-lamshift-006) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMSHIFT-007](../operations/13-hisobot.md#cr-lamshift-007) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMSHIFT-008](../operations/13-hisobot.md#cr-lamshift-008) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAMSHIFT-009](../operations/13-hisobot.md#cr-lamshift-009) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAMSHIFT-010](../operations/13-hisobot.md#cr-lamshift-010) | A1 → G1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMSHIFT-011](../operations/13-hisobot.md#cr-lamshift-011) | A1 → D1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMSHIFT-012](../operations/13-hisobot.md#cr-lamshift-012) | A1 → A2 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMSHIFT-013](../operations/13-hisobot.md#cr-lamshift-013) | A1 → A2 → A3 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAMSHIFT-014](../operations/13-hisobot.md#cr-lamshift-014) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-LAMSHIFT-001

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Faol ish, barcha layer bo‘yicha javob va joriy snapshot.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Zero output topshirish va to‘liq Finish talablari boshqa. Barcha manbalar bo‘yicha nollar ham aniq beriladi. Hisobot, qaytarilgan WIP yoki stock, marker va kerakli queue o‘zgarishi bir commitda. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56).

#### CR-LAMSHIFT-002

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Faol ish yoki closing action, worker_ref boshqa.

**When** aparatchi#2 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qoldiqni hisoblab ko‘rishdan keyin ham queue_write dan oldin egalik sharti bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56).

#### CR-LAMSHIFT-003

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Faol ish yoki closing action, worker_ref boshqa.

**When** admin#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qoldiqni hisoblab ko‘rishdan keyin ham queue_write dan oldin egalik sharti bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56).

#### CR-LAMSHIFT-004

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Faol ish yoki closing action, worker_ref boshqa.

**When** brigader#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qoldiqni hisoblab ko‘rishdan keyin ham queue_write dan oldin egalik sharti bor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56).

#### CR-LAMSHIFT-005

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Paused, Detached yoki Completed, Complete action emas, hali shift_closed yo‘q.

**When** aparatchi#2 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Faqat hisobot yo‘lida faol writer tengligi qo‘llanmaydi. DB o‘sha session va barcha source larni qayta tekshiradi. Barcha manbalar bo‘yicha nollar ham aniq beriladi. Hisobot, qaytarilgan WIP yoki stock, marker va kerakli queue o‘zgarishi bir commitda. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q30. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMSHIFT-006

**aparatchi#1 → admin#1** · P0 · NOT_COVERED · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Paused, Detached yoki Completed, Complete action emas, hali shift_closed yo‘q.

**When** admin#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Faqat hisobot yo‘lida faol writer tengligi qo‘llanmaydi. DB o‘sha session va barcha source larni qayta tekshiradi. Barcha manbalar bo‘yicha nollar ham aniq beriladi. Hisobot, qaytarilgan WIP yoki stock, marker va kerakli queue o‘zgarishi bir commitda. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot D1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q30. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMSHIFT-007

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED · [Q30](../open-questions/README.md#q30)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Paused, Detached yoki Completed, Complete action emas, hali shift_closed yo‘q.

**When** brigader#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q30). Tekshiriladigan kod natijasi — Faqat hisobot yo‘lida faol writer tengligi qo‘llanmaydi. DB o‘sha session va barcha source larni qayta tekshiradi. Barcha manbalar bo‘yicha nollar ham aniq beriladi. Hisobot, qaytarilgan WIP yoki stock, marker va kerakli queue o‘zgarishi bir commitda. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot G1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q30. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMSHIFT-008

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Qatlamlardan bittasi javobsiz yoki snapshot eskirgan.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qisman receipt, QR, pending waste yoki session o‘zgarishi bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56).

#### CR-LAMSHIFT-009

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Qatlamlardan bittasi javobsiz yoki snapshot eskirgan.

**When** aparatchi#2 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Qisman receipt, QR, pending waste yoki session o‘zgarishi bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56).

#### CR-LAMSHIFT-010

**aparatchi#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Rahbar muzlatishni boshlab bo‘ldi, yangi request.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — FreezeRequested yoki Frozen. Eski commitni o‘qish bundan alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMSHIFT-011

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Rahbar muzlatishni boshlab bo‘ldi, yangi request.

**When** aparatchi#2 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — FreezeRequested yoki Frozen. Eski commitni o‘qish bundan alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMSHIFT-012

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. O‘rtadagi xodim smenani qonuniy yopdi. Yangi request_id bilan o‘sha sessionga ikkinchi hisobot.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — lamination_astatka_shift_closed tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`opening_remainders_keep_their_passport_and_scan_as_opening_wip` · lamination_opening_wip_remainder.rs:25](../../../tests/lamination_opening_wip_remainder.rs#L25). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMSHIFT-013

**aparatchi#1 → aparatchi#2 → aparatchi#3** · P0 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. O‘rtadagi xodim smenani qonuniy yopdi. Yangi request_id bilan o‘sha sessionga ikkinchi hisobot.

**When** aparatchi#3 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — lamination_astatka_shift_closed tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A3 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`opening_remainders_keep_their_passport_and_scan_as_opening_wip` · lamination_opening_wip_remainder.rs:25](../../../tests/lamination_opening_wip_remainder.rs#L25). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAMSHIFT-014

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 laminatsiya sessiyasida ishlagan. Saqlangan request_id va ayni actor. Javob tarmoqda yo‘qolgan.

**When** aparatchi#1 smenani qatlam javoblari bilan rasmiylashtiradi.

**Then** Oldingi so‘rov tarkibi tengligi zarur. Mos bo‘lsa avvalgi receipt, boshqacha bo‘lsa rad. Takroriy material chiqarilmaydi. Qabul qiluvchi qoldiq yoki yangi QR orqali ishlaydi. Oldingi sessiyani yana topshirish yangi balans bermaydi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#lamshift).

Yaqin test — [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56).


## LABELSET

### Laminatsiya qoldig‘i yorliq siyosati

**Flutter va state** · [`build` · admin_lamination_settings_card.dart:27](../../../../accord_mobile_v2/lib/src/features/admin/presentation/widgets/admin_lamination_settings_card.dart#L27) · [`laminationLabelSettings` · mobile_api_admin_layer_remainders.dart:340](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L340) · [`setLaminationLabelSettings` · mobile_api_admin_layer_remainders.dart:355](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L355)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/lamination-settings` · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Router** · [`production_routes` · production.rs:194](../../../src/http/router/mobile/admin_route_parts/production.rs#L194)

**Ruxsat** · GET va PUT alohida. PUT uchun AdminAccess bilan admin workspace manager roli ham bo‘lishi kerak.

**ERP, domen va saqlash** · [`production_map_lamination_settings` · lamination_settings.rs:34](../../../src/http/handlers/admin/production_maps/lamination_settings.rs#L34) · [`production_map_lamination_settings` · lamination_settings.rs:11](../../../src/http/handlers/admin/production_maps/lamination_settings.rs#L11) · [`update_lamination_label_settings` · layer_remainder.rs:347](../../../src/core/production_map/layer_remainder.rs#L347) · [`update` · lamination_settings.rs:26](../../../src/db/postgres_production_map/lamination_settings.rs#L26)

**Yaqin testlar** · [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96) · [`test · two-field protocol support and independent label settings are explicit` · lamination_layer_remainder_api_test.dart:125](../../../../accord_mobile_v2/test/lamination_layer_remainder_api_test.dart#L125)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order, apparatus, davr, report muallifi, miqdor va tarix.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-LABELSET-001](../operations/13-hisobot.md#cr-labelset-001) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-LABELSET-002](../operations/13-hisobot.md#cr-labelset-002) | D1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-LABELSET-003](../operations/13-hisobot.md#cr-labelset-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LABELSET-004](../operations/13-hisobot.md#cr-labelset-004) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LABELSET-005](../operations/13-hisobot.md#cr-labelset-005) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LABELSET-006](../operations/13-hisobot.md#cr-labelset-006) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LABELSET-007](../operations/13-hisobot.md#cr-labelset-007) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LABELSET-008](../operations/13-hisobot.md#cr-labelset-008) | A1 → D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LABELSET-009](../operations/13-hisobot.md#cr-labelset-009) | A1 → G1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-LABELSET-001

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 ishlatgan laminatsiya siyosati saqlangan. WIP on, film off.

**When** admin#1 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Maydonlar mustaqil. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#labelset).

Aniq dalil — [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:188](../../../tests/lamination_settings.rs#L188). [Bajarildi · E14](../test-coverage/runs.md).

#### CR-LABELSET-002

**admin#1 → aparatchi#1** · P1 · COVERED

**Given** admin#1 ishlatgan laminatsiya siyosati saqlangan. A ga qo‘shimcha admin capability berilgan.

**When** aparatchi#1 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Profil baribir manager emas. Settings o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#labelset).

Aniq dalil — [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:149](../../../tests/lamination_settings.rs#L149). [Bajarildi · E14](../test-coverage/runs.md).

#### CR-LABELSET-003

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** brigader#1 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#labelset).

Yaqin test — [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96).

#### CR-LABELSET-004

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** admin#1 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#labelset).

Yaqin test — [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96).

#### CR-LABELSET-005

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** brigader#1 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#labelset).

Yaqin test — [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96).

#### CR-LABELSET-006

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** brigader#2 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#labelset).

Yaqin test — [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96).

#### CR-LABELSET-007

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 ishlatgan laminatsiya siyosati saqlangan. Ruxsatli workspace va payload.

**When** admin#2 WIP yoki film yorlig‘i rejimini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Global o‘zgarish keyingi operator chopiga ta’sir qiladi. Tanlangan bayroq yangilanadi. Legacy flag ikkisini birga o‘zgartiradi. Yangi va eski maydonlarni aralashtirish rad. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#labelset).

Yaqin test — [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:96](../../../tests/lamination_settings.rs#L96).

#### CR-LABELSET-008

**aparatchi#1 → admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 ishlatgan laminatsiya siyosati saqlangan. Hisobot jarayonida WIP yoki plyonka yorlig‘i siyosati o‘zgardi.

**When** aparatchi#1 tegishli hisobotni yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Joriy bayroq bo‘yicha chop va mustaqil hisobot tekshiriladi. Hisobot saqlanadi. O‘chirilgan turdagi yorliq talab etilmaydi. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#labelset).

Yaqin test — [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:217](../../../tests/lamination_settings.rs#L217).

#### CR-LABELSET-009

**aparatchi#1 → brigader#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 ishlatgan laminatsiya siyosati saqlangan. Hisobot jarayonida WIP yoki plyonka yorlig‘i siyosati o‘zgardi.

**When** aparatchi#2 tegishli hisobotni yuboradi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Joriy bayroq bo‘yicha chop va mustaqil hisobot tekshiriladi. Hisobot saqlanadi. O‘chirilgan turdagi yorliq talab etilmaydi. A hisobot bera oladi. Yorliq chop qilinmasligi qoldiq hisobini o‘zidan bekor qilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/lamination-settings`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#labelset).

Yaqin test — [`only_managers_change_independent_labels_while_reporting_stays_available` · lamination_settings.rs:217](../../../tests/lamination_settings.rs#L217).


## ARCHIVE

### Bajarilgan ish, to‘liq yopilgan order va qayta ko‘rish

**Flutter va state** · [`loadCompletedProductionOrders` · production_orders_repository.dart:17](../../../../accord_mobile_v2/lib/src/features/production/data/production_orders_repository.dart#L17) · [`adminWipBatches` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:157](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L157) · [`adminClosedProductionOrderDetail` · mobile_api_admin_order_page.dart:790](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_page.dart#L790) · [`adminProductionMapOrderSummary` · mobile_api_admin_order_summary.dart:21](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_summary.dart#L21) · [`adminWipBatches` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:319](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L319)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/completed-orders` · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order` · `GET /v1/mobile/admin/production-maps/order-summary`

**Router** · [`production_routes` · production.rs:158](../../../src/http/router/mobile/admin_route_parts/production.rs#L158) · [`production_routes` · production.rs:174](../../../src/http/router/mobile/admin_route_parts/production.rs#L174) · [`production_routes` · production.rs:7](../../../src/http/router/mobile/admin_route_parts/production.rs#L7) · [`production_routes` · production.rs:23](../../../src/http/router/mobile/admin_route_parts/production.rs#L23)

**Ruxsat** · completed-orders operator uchun assigned apparatlar, qolganlar uchun actor ref. closed-orders da queue.read ham bor. R router faqat completed-orders ni o‘tkazadi.

**ERP, domen va saqlash** · [`production_map_completed_orders` · send_production_map_live_message.rs:46](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L46) · [`production_map_closed_orders` · send_production_map_live_message.rs:191](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L191) · [`allows` · rezka_master.rs:94](../../../src/http/router/mobile/rezka_master.rs#L94) · [`production_map_order_summary` · production_maps_order_edit.rs:70](../../../src/http/handlers/admin/production_maps_order_edit.rs#L70) · [`production_map_completed_orders` · send_production_map_live_message.rs:27](../../../src/http/handlers/admin/production_maps/completion_parts/send_production_map_live_message.rs#L27) · [`production_map_closed_order_detail` · read_detail.rs:107](../../../src/http/handlers/admin/production_maps/order_page_parts/read_detail.rs#L107) · [`closed_order_detail` · next_order_number.rs:42](../../../src/core/production_map/catalog/service_parts/next_order_number.rs#L42) · [`maps_by_lifecycle_statuses` · maps.rs:6](../../../src/db/postgres_production_map_parts/maps.rs#L6) · [`queue_action_logs_for_orders` · queue_action_logs_for_orders.rs:1](../../../src/db/postgres_production_map_parts/queue_action_logs_for_orders.rs#L1)

**Yaqin testlar** · [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54) · [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250) · [`order_summary_reads_saved_calculation_when_editing_is_blocked` · order_edit.rs:68](../../../src/http/admin_route_tests/order_edit.rs#L68)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order, apparatus, davr, report muallifi, miqdor va tarix.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-ARCHIVE-001](../operations/13-hisobot.md#cr-archive-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ARCHIVE-002](../operations/13-hisobot.md#cr-archive-002) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ARCHIVE-003](../operations/13-hisobot.md#cr-archive-003) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ARCHIVE-004](../operations/13-hisobot.md#cr-archive-004) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-005](../operations/13-hisobot.md#cr-archive-005) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-006](../operations/13-hisobot.md#cr-archive-006) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-007](../operations/13-hisobot.md#cr-archive-007) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-008](../operations/13-hisobot.md#cr-archive-008) | A1 → A2 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ARCHIVE-009](../operations/13-hisobot.md#cr-archive-009) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ARCHIVE-010](../operations/13-hisobot.md#cr-archive-010) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-011](../operations/13-hisobot.md#cr-archive-011) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-012](../operations/13-hisobot.md#cr-archive-012) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-013](../operations/13-hisobot.md#cr-archive-013) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-014](../operations/13-hisobot.md#cr-archive-014) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-015](../operations/13-hisobot.md#cr-archive-015) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-016](../operations/13-hisobot.md#cr-archive-016) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ARCHIVE-017](../operations/13-hisobot.md#cr-archive-017) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ARCHIVE-018](../operations/13-hisobot.md#cr-archive-018) | R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ARCHIVE-019](../operations/13-hisobot.md#cr-archive-019) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ARCHIVE-020](../operations/13-hisobot.md#cr-archive-020) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ARCHIVE-021](../operations/13-hisobot.md#cr-archive-021) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ARCHIVE-022](../operations/13-hisobot.md#cr-archive-022) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ARCHIVE-023](../operations/13-hisobot.md#cr-archive-023) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ARCHIVE-024](../operations/13-hisobot.md#cr-archive-024) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ARCHIVE-025](../operations/13-hisobot.md#cr-archive-025) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ARCHIVE-026](../operations/13-hisobot.md#cr-archive-026) | G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-ARCHIVE-001

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. A1 va A2 bir Bosma apparatiga biriktirilgan.

**When** aparatchi#1 completed-orders ni ochadi.

**Then** Ikki worker bir xil to‘rtta qatorni, jumladan partial-pause ni ko‘rdi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#archive).

Aniq dalil — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:204](../../../src/http/admin_route_tests/queue_history.rs#L204) · [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:227](../../../src/http/admin_route_tests/queue_history.rs#L227). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ARCHIVE-002

**aparatchi#1 → aparatchi#2** · P1 · COVERED

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. A1 va A2 bir Bosma apparatiga biriktirilgan.

**When** aparatchi#2 completed-orders ni ochadi.

**Then** Ikki worker bir xil to‘rtta qatorni, jumladan partial-pause ni ko‘rdi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#archive).

Aniq dalil — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:204](../../../src/http/admin_route_tests/queue_history.rs#L204) · [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:227](../../../src/http/admin_route_tests/queue_history.rs#L227). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ARCHIVE-003

**aparatchi#1 → aparatchi#2** · P1 · COVERED

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. Ikki boshqa Bosma apparati.

**When** aparatchi#2 completed-orders ni ochadi.

**Then** 200. Faqat A2 ga biriktirilgan apparat tarixi, A1 ishlari chiqmaydi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#archive).

Aniq dalil — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:240](../../../src/http/admin_route_tests/queue_history.rs#L240). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ARCHIVE-004

**aparatchi#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. Apparat Cut bo‘lishi va so‘rovchining joriy scope ga kirishi zarur.

**When** rezka_master#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Display name kalit emas. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54).

#### CR-ARCHIVE-005

**rezka_master#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Apparat Cut bo‘lishi va so‘rovchining joriy scope ga kirishi zarur.

**When** aparatchi#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Display name kalit emas. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54).

#### CR-ARCHIVE-006

**rezka_master#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Apparat Cut bo‘lishi va so‘rovchining joriy scope ga kirishi zarur.

**When** rezka_master#1 completed-orders ni ochadi.

**Then** Display name kalit emas. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54).

#### CR-ARCHIVE-007

**rezka_master#1 → rezka_master#2** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Apparat Cut bo‘lishi va so‘rovchining joriy scope ga kirishi zarur.

**When** rezka_master#2 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Display name kalit emas. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54).

#### CR-ARCHIVE-008

**aparatchi#1 → aparatchi#2 → admin#1** · P1 · COVERED

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. Bosma chiqishi keyingi laminator tomonidan ikkala QR bilan tugatilgan.

**When** admin#1 closed-orders ni ochadi.

**Then** Admin bitta yopilgan order, 8 log, closed_by_ref oxirgi laminatorni ko‘radi. Dastlabki Bosma actor_ref va oxirgi laminator ref tarixda alohida. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#archive).

Aniq dalil — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:404](../../../src/http/admin_route_tests/queue_history.rs#L404). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ARCHIVE-009

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 oldingi ishlab chiqarish bosqichini bajargan. Ish boshlanmay turib muddatidan oldin yopilgan.

**When** admin#1 arxivni ochadi.

**Then** Bir sabab, bo‘sh log va batch, qayta yuborish ikkinchi yopish yaratmaydi. Arxivdan o‘chirish 409. Tarix qoladi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#archive).

Aniq dalil — [`early_close_unstarted_order_route_retains_history_and_rejects_delete` · queue_history.rs:38](../../../src/http/admin_route_tests/queue_history.rs#L38). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ARCHIVE-010

**aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250).

#### CR-ARCHIVE-011

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** admin#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250).

#### CR-ARCHIVE-012

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250).

#### CR-ARCHIVE-013

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#1 closed-orders va detailni ko‘radi.

**Then** Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250).

#### CR-ARCHIVE-014

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#2 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250).

#### CR-ARCHIVE-015

**rezka_master#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** brigader#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250).

#### CR-ARCHIVE-016

**rezka_master#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. Butun xarita tugagan yoki erta yopilgan.

**When** admin#1 closed-orders va detailni ko‘radi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ruxsatli boshqaruvchi full history o‘qiydi. Ko‘rilgan yozuv saqlanadi, yangi log hosil qilinmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250).

#### CR-ARCHIVE-017

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. A2 yoki A1 da queue.read bor. Boshqa apparatdagi yopilgan order.

**When** aparatchi#2 closed-orders ni bevosita so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — closed-orders umumiy ro‘yxatida assignment filtri ko‘rinmadi. completed-orders esa filtrli. fully_completed_orders(200) natijasi. Alohida UI cheklovi endpointni o‘zgartirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q31. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ARCHIVE-018

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED · [Q31](../open-questions/README.md#q31)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. A2 yoki A1 da queue.read bor. Boshqa apparatdagi yopilgan order.

**When** aparatchi#1 closed-orders ni bevosita so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — closed-orders umumiy ro‘yxatida assignment filtri ko‘rinmadi. completed-orders esa filtrli. fully_completed_orders(200) natijasi. Alohida UI cheklovi endpointni o‘zgartirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q31. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ARCHIVE-019

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. R closed-orders umumiy arxivini so‘raydi.

**When** rezka_master#1 closed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — R uchun GET allowlistda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54) · [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ARCHIVE-020

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** rezka_master#1 oldingi ishlab chiqarish bosqichini bajargan. R closed-orders umumiy arxivini so‘raydi.

**When** rezka_master#1 closed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — R uchun GET allowlistda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54) · [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ARCHIVE-021

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 oldingi ishlab chiqarish bosqichini bajargan. Fully completed order, tegishli queue.read va yopiq order ekrani.

**When** admin#2 closed-orders da orderni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Boshqaruvchining yopiq order tarixi operatorning shaxsiy kunlik ro‘yxatidan alohida. Yaroqli scope va yakun bo‘lsa loglar va ijrochilar saqlangan holda ko‘rinadi. Hech bir hodisa qayta yozilmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54) · [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ARCHIVE-022

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** aparatchi#1 oldingi ishlab chiqarish bosqichini bajargan. Fully completed order, tegishli queue.read va yopiq order ekrani.

**When** admin#1 closed-orders da orderni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Boshqaruvchining yopiq order tarixi operatorning shaxsiy kunlik ro‘yxatidan alohida. Yaroqli scope va yakun bo‘lsa loglar va ijrochilar saqlangan holda ko‘rinadi. Hech bir hodisa qayta yozilmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/closed-orders` · `GET /v1/mobile/admin/production-maps/closed-order`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54) · [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ARCHIVE-023

**admin#1 → aparatchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 oldingi ishlab chiqarish bosqichini bajargan. Yakunlangan ishda output va to‘liq assignment mavjud.

**When** aparatchi#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ijrochilar bo‘yicha emas, operator uchun shu apparat doirasi va amaldagi tegishli ro‘yxat tekshiriladi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54) · [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ARCHIVE-024

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Yakunlangan ishda output va to‘liq assignment mavjud.

**When** aparatchi#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ijrochilar bo‘yicha emas, operator uchun shu apparat doirasi va amaldagi tegishli ro‘yxat tekshiriladi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54) · [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ARCHIVE-025

**admin#1 → rezka_master#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 oldingi ishlab chiqarish bosqichini bajargan. Yakunlangan ishda output va to‘liq assignment mavjud.

**When** rezka_master#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ijrochilar bo‘yicha emas, operator uchun shu apparat doirasi va amaldagi tegishli ro‘yxat tekshiriladi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54) · [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ARCHIVE-026

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 oldingi ishlab chiqarish bosqichini bajargan. Yakunlangan ishda output va to‘liq assignment mavjud.

**When** rezka_master#1 completed-orders ni ochadi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ijrochilar bo‘yicha emas, operator uchun shu apparat doirasi va amaldagi tegishli ro‘yxat tekshiriladi. Eng oxirgi ishlar avval. Shu apparatdagi outputli, hali ochiq ish ham tarixda bo‘lishi mumkin. O‘qish egani almashtirmaydi. Umumiy yopilgan arxiv bilan shaxsiy kunlikni ajratish. Reopen vakolati alohida.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/completed-orders`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#archive).

Yaqin test — [`worker_completed_orders_are_apparatus_scoped_and_latest_first` · queue_history.rs:54](../../../src/http/admin_route_tests/queue_history.rs#L54) · [`closed_orders_return_only_fully_completed_maps_with_action_logs` · queue_history.rs:250](../../../src/http/admin_route_tests/queue_history.rs#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## IMAGE

### Ishlab chiqarish kartasidagi order fotosi

**Flutter va state** · [`_loadOrderImage` · read_only_sheet.dart:918](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L918) · [`adminProductionMapOrderImageUrl` · mobile_api_order_images.dart:18](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L18)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Router** · [`production_routes` · production.rs:154](../../../src/http/router/mobile/admin_route_parts/production.rs#L154)

**Ruxsat** · Tegishli admin, map, queue.read, raw.assign, qolip yoki preparation capability. R da qo‘shimcha order scope.

**ERP, domen va saqlash** · [`order_image` · order_image.rs:6](../../../src/http/handlers/admin/production_maps/order_image.rs#L6) · [`require_order_scope` · rezka_master.rs:32](../../../src/http/handlers/admin/rezka_master.rs#L32) · [`production_map_order_image_view` · order_image.rs:13](../../../src/http/handlers/admin/production_maps/order_image.rs#L13) · [`production_map_order_image_view` · order_image.rs:39](../../../src/http/handlers/admin/production_maps/order_image.rs#L39) · [`template_image_id_for_map` · order_image.rs:78](../../../src/http/handlers/admin/production_maps/order_image.rs#L78) · [`get_image` · postgres_calculate_order.rs:240](../../../src/db/postgres_calculate_order.rs#L240) · [`image` · pending_orders.rs:69](../../../src/db/postgres_production_map/pending_orders.rs#L69)

**Yaqin testlar** · [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order, apparatus, davr, report muallifi, miqdor va tarix.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-IMAGE-001](../operations/13-hisobot.md#cr-image-001) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-002](../operations/13-hisobot.md#cr-image-002) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-003](../operations/13-hisobot.md#cr-image-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-004](../operations/13-hisobot.md#cr-image-004) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-005](../operations/13-hisobot.md#cr-image-005) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-006](../operations/13-hisobot.md#cr-image-006) | D1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-007](../operations/13-hisobot.md#cr-image-007) | D1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-008](../operations/13-hisobot.md#cr-image-008) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-009](../operations/13-hisobot.md#cr-image-009) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-010](../operations/13-hisobot.md#cr-image-010) | G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-011](../operations/13-hisobot.md#cr-image-011) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-012](../operations/13-hisobot.md#cr-image-012) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-013](../operations/13-hisobot.md#cr-image-013) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-014](../operations/13-hisobot.md#cr-image-014) | G1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-015](../operations/13-hisobot.md#cr-image-015) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-016](../operations/13-hisobot.md#cr-image-016) | G1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-017](../operations/13-hisobot.md#cr-image-017) | S1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-018](../operations/13-hisobot.md#cr-image-018) | S1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-019](../operations/13-hisobot.md#cr-image-019) | S1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-020](../operations/13-hisobot.md#cr-image-020) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-021](../operations/13-hisobot.md#cr-image-021) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-022](../operations/13-hisobot.md#cr-image-022) | D1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-023](../operations/13-hisobot.md#cr-image-023) | G1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-IMAGE-024](../operations/13-hisobot.md#cr-image-024) | S1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-IMAGE-001

**admin#1 → aparatchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** aparatchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-002

**admin#1 → rezka_master#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-003

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** brigader#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-004

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** admin#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-005

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** admin#2 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-006

**admin#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** tayyorlov_masteri#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-007

**admin#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** material_taminotchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-008

**admin#1 → qolipchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** qolipchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-009

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** aparatchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-010

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-011

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** brigader#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-012

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** brigader#2 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-013

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** admin#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-014

**brigader#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** tayyorlov_masteri#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-015

**brigader#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** material_taminotchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-016

**brigader#1 → qolipchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** qolipchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-017

**sales_manager#1 → aparatchi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** sales_manager#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** aparatchi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-018

**sales_manager#1 → rezka_master#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** sales_manager#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-019

**sales_manager#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** sales_manager#1 rasmni orderga ulagan. Yaroqli sessiya va kerakli capability.

**When** tayyorlov_masteri#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Ishchi bilan original uploader bir shaxs bo‘lishi shart emas. Map image_id, eski orderda template mosligi. Yuklagan shaxsga tenglik talab qilinmaydi. Rasm topilmasa 404. Kartada rasm chiqadi yoki bo‘lim yashiriladi. Order, batch va sarf o‘zgarmaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-020

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 rasmni orderga ulagan. Order master Cut doirasidan tashqarida.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** require_order_scope majburiy. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-021

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** brigader#1 rasmni orderga ulagan. Order master Cut doirasidan tashqarida.

**When** rezka_master#1 GET orqali order fotosini yuklaydi.

**Then** require_order_scope majburiy. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-022

**admin#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** admin#1 rasmni orderga ulagan. I uchun order-image/view routerdan o‘tmaydi.

**When** tayyorlov_ishchisi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — Bichimga tegishli hujjat boshqa yo‘l orqali berilishi mumkin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-023

**brigader#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** brigader#1 rasmni orderga ulagan. Bor order tasvirining ID si ma’lum.

**When** tayyorlov_ishchisi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — I routerida admin production-maps/order-image/view yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-IMAGE-024

**sales_manager#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q50](../open-questions/README.md#q50)

**Given** sales_manager#1 rasmni orderga ulagan. Bor order tasvirining ID si ma’lum.

**When** tayyorlov_ishchisi#1 GET orqali order fotosini yuklaydi.

**Then** Biznes qarori ochiq (Q50). Tekshiriladigan kod natijasi — I routerida admin production-maps/order-image/view yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-image/view`

**Talab asosi** · Ochiq qaror Q50. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#image).

Yaqin test — [`production_map_order_image_view_serves_photo_linked_at_order_open` · production_map_save_order.rs:1413](../../../src/http/admin_route_tests/production_map_save_order.rs#L1413). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.
