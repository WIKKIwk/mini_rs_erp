# Tayyorlov va bichim

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [A’zolik, kesim va master almashinuvi](../operations/05-tayyorlov-va-bichim.md#team) | 20 | 3 | 7 | 10 | 0 | 0 | 0 |
| [Ishchi profili va loginni kim boshqaradi](../operations/05-tayyorlov-va-bichim.md#worker) | 6 | 2 | 1 | 3 | 0 | 0 | 0 |
| [Bichim va formula suratini jamoaga topshirish](../operations/05-tayyorlov-va-bichim.md#cutplan) | 9 | 4 | 3 | 2 | 0 | 0 | 0 |
| [Navbat joyi va apparat bandligi](../operations/05-tayyorlov-va-bichim.md#cutqueue) | 8 | 2 | 4 | 2 | 0 | 0 | 0 |
| [Bichimni olish](../operations/05-tayyorlov-va-bichim.md#cutstart) | 11 | 6 | 0 | 5 | 0 | 0 | 0 |
| [Bichim pauzasi, astatka va davom ettirish](../operations/05-tayyorlov-va-bichim.md#cutpause) | 12 | 1 | 6 | 5 | 0 | 0 | 0 |
| [Bichimni muzlatish, erta yopish va bekor qilish](../operations/05-tayyorlov-va-bichim.md#cutctrl) | 14 | 6 | 1 | 7 | 0 | 0 | 0 |
| [Bichim rulonini kirim qilish va yopish](../operations/05-tayyorlov-va-bichim.md#cutroll) | 15 | 12 | 2 | 1 | 0 | 0 | 0 |
| [Ijrochi kuni va jamoa tarixi](../operations/05-tayyorlov-va-bichim.md#cutlog) | 7 | 1 | 4 | 2 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## TEAM

### A’zolik, kesim va master almashinuvi

**Flutter va state** · [`_assign` · admin_preparation_teams_tab.dart:127](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_preparation_teams_tab.dart#L127) · [`_replaceMaster` · admin_preparation_teams_tab.dart:145](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_preparation_teams_tab.dart#L145) · [`_adminPreparationTeamRequest` · mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart:136](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L136) · [`preparationAssignWorkerApparatus` · mobile_api_preparation.dart:117](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L117) · [`savePreparationApparatusSettings` · mobile_api_preparation.dart:50](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L50)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/preparation-teams` · `PUT /v1/mobile/admin/preparation-teams/workers/{worker_id}` · `PUT /v1/mobile/admin/preparation-teams/{team_id}` · `PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus` · `GET /v1/mobile/preparation/worker-apparatus` · `GET /v1/mobile/preparation/apparatus-settings` · `PUT /v1/mobile/preparation/apparatus-settings` · `PATCH /v1/mobile/preparation/apparatus-settings` · `GET /v1/mobile/preparation/workers`

**Router** · [`identity_routes` · identity.rs:39](../../../src/http/router/mobile/admin_route_parts/identity.rs#L39) · [`identity_routes` · identity.rs:47](../../../src/http/router/mobile/admin_route_parts/identity.rs#L47) · [`identity_routes` · identity.rs:43](../../../src/http/router/mobile/admin_route_parts/identity.rs#L43) · [`routes` · core.rs:70](../../../src/http/router/mobile/core.rs#L70) · [`routes` · core.rs:73](../../../src/http/router/mobile/core.rs#L73) · [`routes` · core.rs:44](../../../src/http/router/mobile/core.rs#L44) · [`routes` · core.rs:56](../../../src/http/router/mobile/core.rs#L56)

**Ruxsat** · Jamoalar uchun D va AdminAccess. Apparat uchun T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL.

**ERP, domen va saqlash** · [`authorize` · preparation.rs:55](../../../src/http/handlers/preparation.rs#L55) · [`worker_has_active_cutting` · workers.rs:397](../../../src/db/postgres_preparation/workers.rs#L397) · [`assign_team_worker` · workers.rs:324](../../../src/db/postgres_preparation/workers.rs#L324) · [`replace_team_master` · workers.rs:375](../../../src/db/postgres_preparation/workers.rs#L375) · [`authorize_team_admin` · apparatus_settings.rs:228](../../../src/http/handlers/preparation/apparatus_settings.rs#L228) · [`admin_assign_team_worker` · apparatus_settings.rs:256](../../../src/http/handlers/preparation/apparatus_settings.rs#L256) · [`set_worker_apparatus` · apparatus_settings.rs:164](../../../src/http/handlers/preparation/apparatus_settings.rs#L164) · [`worker_apparatus` · cutting_work.rs:305](../../../src/http/handlers/preparation/cutting_work.rs#L305) · [`patch_apparatus_settings` · apparatus_settings.rs:52](../../../src/http/handlers/preparation/apparatus_settings.rs#L52) · [`validate_and_normalize` · apparatus_settings.rs:57](../../../src/core/preparation_parts/apparatus_settings.rs#L57) · [`assign_team_worker` · workers.rs:296](../../../src/db/postgres_preparation/workers.rs#L296) · [`replace_team_master` · workers.rs:353](../../../src/db/postgres_preparation/workers.rs#L353) · [`set_worker_apparatus` · workers.rs:104](../../../src/db/postgres_preparation/workers.rs#L104) · [`save_apparatus_settings` · apparatus_settings.rs:22](../../../src/db/postgres_preparation/apparatus_settings.rs#L22) · [`patch_apparatus_settings` · apparatus_settings.rs:50](../../../src/db/postgres_preparation/apparatus_settings.rs#L50)

**Yaqin testlar** · [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250) · [`preparation_variant_limit_accepts_zero_and_rejects_negative_values` · apparatus_settings.rs:116](../../../src/core/preparation_parts/apparatus_settings.rs#L116) · [`test · configures the dedicated Rezka widths without an apparatus list` · preparation_apparatus_width_range_test.dart:17](../../../../accord_mobile_v2/test/preparation_apparatus_width_range_test.dart#L17)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Ishchi profili va loginni kim boshqaradi](../operations/05-tayyorlov-va-bichim.md#worker)

**Obyektlar** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TEAM-001](../operations/05-tayyorlov-va-bichim.md#cr-team-001) | T1 → D1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-TEAM-002](../operations/05-tayyorlov-va-bichim.md#cr-team-002) | T1 → D1 → T2 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-TEAM-003](../operations/05-tayyorlov-va-bichim.md#cr-team-003) | T1 → D1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-TEAM-004](../operations/05-tayyorlov-va-bichim.md#cr-team-004) | T1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEAM-005](../operations/05-tayyorlov-va-bichim.md#cr-team-005) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEAM-006](../operations/05-tayyorlov-va-bichim.md#cr-team-006) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEAM-007](../operations/05-tayyorlov-va-bichim.md#cr-team-007) | I1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEAM-008](../operations/05-tayyorlov-va-bichim.md#cr-team-008) | I1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEAM-009](../operations/05-tayyorlov-va-bichim.md#cr-team-009) | I1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEAM-010](../operations/05-tayyorlov-va-bichim.md#cr-team-010) | D1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEAM-011](../operations/05-tayyorlov-va-bichim.md#cr-team-011) | D1 → D2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEAM-012](../operations/05-tayyorlov-va-bichim.md#cr-team-012) | D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TEAM-013](../operations/05-tayyorlov-va-bichim.md#cr-team-013) | I1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEAM-014](../operations/05-tayyorlov-va-bichim.md#cr-team-014) | I1 → D1 → I1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEAM-015](../operations/05-tayyorlov-va-bichim.md#cr-team-015) | I1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEAM-016](../operations/05-tayyorlov-va-bichim.md#cr-team-016) | I1 → T1 → I1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEAM-017](../operations/05-tayyorlov-va-bichim.md#cr-team-017) | T1 → I1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEAM-018](../operations/05-tayyorlov-va-bichim.md#cr-team-018) | D1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEAM-019](../operations/05-tayyorlov-va-bichim.md#cr-team-019) | D1 → I1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TEAM-020](../operations/05-tayyorlov-va-bichim.md#cr-team-020) | T1 → I1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-TEAM-001

**tayyorlov_masteri#1 → admin#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Boshqa jamoada bo‘lmagan faol yangi master, expected_master mos.

**When** admin#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Jamoaning o‘zida master_ref almashadi. Yangilangan jamoa va amaldagi a’zolik qayta o‘qiladi. Eski ish tarixi va egasi saqlanadi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/{team_id}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#team).

Aniq dalil — [`check_settings` · preparation_apparatus_settings.rs:427](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L427).

#### CR-TEAM-002

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2** · P0 · COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. D jamoani T2 ga topshirgan, T2 worker_required ni yoqqan.

**When** tayyorlov_masteri#2 ishchilarni o‘qiydi.

**Then** T2 yangi ro‘yxatda meros ishchilarni ko‘radi. Read-only. A’zolar qayta yaratilmaydi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/workers`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#team).

Aniq dalil — [`check_settings` · preparation_apparatus_settings.rs:451](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L451).

#### CR-TEAM-003

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. D master_ref ni T2 ga o‘tkazdi.

**When** tayyorlov_masteri#1 ishchilarni qayta o‘qiydi.

**Then** Sobiq master uchun eski ro‘yxat bo‘sh qaytadi. Sobiq jamoa tarkibi qaytmaydi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/workers`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#team).

Aniq dalil — [`check_settings` · preparation_apparatus_settings.rs:444](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L444).

#### CR-TEAM-004

**tayyorlov_masteri#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** brigader#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/{team_id}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14).

#### CR-TEAM-005

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_masteri#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/{team_id}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14).

#### CR-TEAM-006

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_masteri#2 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/{team_id}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14).

#### CR-TEAM-007

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_ishchisi#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/{team_id}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14).

#### CR-TEAM-008

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_ishchisi#2 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/{team_id}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14).

#### CR-TEAM-009

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_masteri#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/{team_id}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14).

#### CR-TEAM-010

**admin#1 → admin#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Jamoa va daraja bir xil.

**When** admin#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Idempotent javob. A’zolik soni o‘zgarmaydi. Yangilangan jamoa va amaldagi a’zolik qayta o‘qiladi. Eski ish tarixi va egasi saqlanadi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/workers/{worker_id}` · `PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEAM-011

**admin#1 → admin#2** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Jamoa va daraja bir xil.

**When** admin#2 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Idempotent javob. A’zolik soni o‘zgarmaydi. Yangilangan jamoa va amaldagi a’zolik qayta o‘qiladi. Eski ish tarixi va egasi saqlanadi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/workers/{worker_id}` · `PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEAM-012

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Boshqa jamoa yoki master, expected qiymat eskirgan.

**When** admin#2 ishchi yoki master bog‘lanishini yangilaydi.

**Then** 409. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/{team_id}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#team).

Yaqin test — [`check_settings` · preparation_apparatus_settings.rs:490](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L490).

#### CR-TEAM-013

**tayyorlov_ishchisi#1 → admin#1** · P0 · NOT_COVERED

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I da boshlangan yoki paused bichim bor. Boshqa jamoaga o‘tkazish.

**When** admin#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Roll_detached ham paused holatini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/workers/{worker_id}` · `PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEAM-014

**tayyorlov_ishchisi#1 → admin#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I ning ochiq bichimi yo‘q. D jamoani o‘zgartirdi.

**When** tayyorlov_ishchisi#1 yangi jamoada ish ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Yangi a’zolikda apparatus meros bo‘lmaydi. Yangi master apparatni sozlashi kerak. Eski jamoa navbati ko‘rinmasin. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/worker-apparatus`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEAM-015

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I hali paused, T o‘z ishchisini katta yoki kichik kesimga o‘tkazmoqchi.

**When** tayyorlov_masteri#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Avval bichim yakunlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/preparation-teams/workers/{worker_id}` · `PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEAM-016

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I da ochiq bichim yo‘q. T worker_required ni yoqqan.

**When** T apparatni almashtiradi va I yangi apparatni o‘qiydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Sozlangan kesim va faol a’zolik shart. Yangilangan jamoa va amaldagi a’zolik qayta o‘qiladi. Eski ish tarixi va egasi saqlanadi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus` · `GET /v1/mobile/preparation/worker-apparatus`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEAM-017

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I da ochiq bichim yo‘q. T worker_required ni yoqqan.

**When** T apparatni almashtiradi va I yangi apparatni o‘qiydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Sozlangan kesim va faol a’zolik shart. Yangilangan jamoa va amaldagi a’zolik qayta o‘qiladi. Eski ish tarixi va egasi saqlanadi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus` · `GET /v1/mobile/preparation/worker-apparatus`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEAM-018

**admin#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Yangi jamoa a’zoligi bor. Uskuna yangi jamoada alohida belgilanadi.

**When** tayyorlov_masteri#1 o‘z profilida tayyorlov ro‘yxatini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoani ko‘rish admin sifatida qayta tayinlash vakolati bermaydi. T amaldagi ishchilarni, I faqat o‘z ish kontekstini oladi. A’zolik tugagan bo‘lsa avvalgi apparatga huquq berilmaydi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/workers`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEAM-019

**admin#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Yangi jamoa a’zoligi bor. Uskuna yangi jamoada alohida belgilanadi.

**When** tayyorlov_ishchisi#1 o‘z profilida tayyorlov ro‘yxatini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoani ko‘rish admin sifatida qayta tayinlash vakolati bermaydi. T amaldagi ishchilarni, I faqat o‘z ish kontekstini oladi. A’zolik tugagan bo‘lsa avvalgi apparatga huquq berilmaydi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/worker-apparatus`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TEAM-020

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Yangi jamoa a’zoligi bor. Uskuna yangi jamoada alohida belgilanadi.

**When** tayyorlov_ishchisi#1 o‘z profilida tayyorlov ro‘yxatini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoani ko‘rish admin sifatida qayta tayinlash vakolati bermaydi. T amaldagi ishchilarni, I faqat o‘z ish kontekstini oladi. A’zolik tugagan bo‘lsa avvalgi apparatga huquq berilmaydi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/worker-apparatus`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#team).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · admin attaches an existing worker from the preparation teams tab` · preparation_workers_screen_test.dart:250](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## WORKER

### Ishchi profili va loginni kim boshqaradi

**Flutter va state** · [`_PreparationWorkerProfile` · preparation_worker_access.dart:7](../../../../accord_mobile_v2/lib/src/features/directory/presentation/worker/preparation_worker_access.dart#L7) · [`_load` · admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart:43](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L43) · [`preparationCreateWorker` · mobile_api_preparation.dart:157](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L157) · [`preparationWorkerApparatus` · mobile_api_preparation.dart:138](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L138)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/preparation/workers` · `POST /v1/mobile/preparation/workers` · `PATCH /v1/mobile/preparation/workers/{worker_id}` · `GET /v1/mobile/preparation/workers/{worker_id}/login` · `PATCH /v1/mobile/preparation/workers/{worker_id}/login`

**Router** · [`routes` · core.rs:56](../../../src/http/router/mobile/core.rs#L56) · [`routes` · core.rs:61](../../../src/http/router/mobile/core.rs#L61) · [`routes` · core.rs:65](../../../src/http/router/mobile/core.rs#L65)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. Login uchun worker_credentials birinchi a’zolikning started_by maydonini ham tekshiradi.

**ERP, domen va saqlash** · [`authorize` · preparation.rs:55](../../../src/http/handlers/preparation.rs#L55) · [`worker_login_profile` · worker_credentials.rs:52](../../../src/db/postgres_preparation/worker_credentials.rs#L52) · [`create_worker` · apparatus_settings.rs:184](../../../src/http/handlers/preparation/apparatus_settings.rs#L184) · [`worker_login_profile` · worker_login.rs:26](../../../src/http/handlers/preparation/worker_login.rs#L26) · [`change_worker_login` · worker_login.rs:56](../../../src/http/handlers/preparation/worker_login.rs#L56) · [`change_worker_login` · worker_login.rs:88](../../../src/http/handlers/preparation/worker_login.rs#L88) · [`create_worker` · workers.rs:156](../../../src/db/postgres_preparation/workers.rs#L156) · [`update_worker` · workers.rs:208](../../../src/db/postgres_preparation/workers.rs#L208) · [`worker_login_profile` · worker_credentials.rs:86](../../../src/db/postgres_preparation/worker_credentials.rs#L86)

**Yaqin testlar** · [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · preparation creates a worker and sets up login from the profile` · preparation_workers_screen_test.dart:23](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L23)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-WORKER-001](../operations/05-tayyorlov-va-bichim.md#cr-worker-001) | T1 → T1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WORKER-002](../operations/05-tayyorlov-va-bichim.md#cr-worker-002) | T1 → T2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-WORKER-003](../operations/05-tayyorlov-va-bichim.md#cr-worker-003) | T1 → D1 → T2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-WORKER-004](../operations/05-tayyorlov-va-bichim.md#cr-worker-004) | T1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WORKER-005](../operations/05-tayyorlov-va-bichim.md#cr-worker-005) | T1 → D1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WORKER-006](../operations/05-tayyorlov-va-bichim.md#cr-worker-006) | T1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-WORKER-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. Joriy va birinchi master bir xil, xodim faol, tayyorlov ishchisi.

**When** tayyorlov_masteri#1 login ma’lumotini so‘raydi.

**Then** Joriy login ko‘rinadi. Loginni o‘qish vazifani qayta biriktirmaydi. I o‘z profili bilan apparat yo‘lini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/workers/{worker_id}/login`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#worker).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14).

#### CR-WORKER-002

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · COVERED

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. Begona jamoa.

**When** tayyorlov_masteri#2 login ma’lumotini so‘raydi.

**Then** Login tarqalmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/workers/{worker_id}/login`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#worker).

Aniq dalil — [`check_worker_login` · preparation_apparatus_settings.rs:618](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L618).

#### CR-WORKER-003

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2** · P1 · COVERED · [Q14](../open-questions/README.md#q14)

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. D T2 ni voris qilgan. I ro‘yxatda bor, T1 ochgan.

**When** tayyorlov_masteri#2 login ma’lumotini so‘raydi.

**Then** Voris bo‘lish loginni ko‘rish uchun yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/workers/{worker_id}/login`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#worker).

Aniq dalil — [`check_settings` · preparation_apparatus_settings.rs:463](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L463).

#### CR-WORKER-004

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. T ning login boshqarish endpointi, I ning o‘z autentifikatsiyasi alohida.

**When** tayyorlov_ishchisi#1 login ma’lumotini so‘raydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/workers/{worker_id}/login`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#worker).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · preparation creates a worker and sets up login from the profile` · preparation_workers_screen_test.dart:23](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L23). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WORKER-005

**tayyorlov_masteri#1 → admin#1** · P1 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. T ning login boshqarish endpointi, I ning o‘z autentifikatsiyasi alohida.

**When** admin#1 login ma’lumotini so‘raydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/workers/{worker_id}/login`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#worker).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · preparation creates a worker and sets up login from the profile` · preparation_workers_screen_test.dart:23](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L23). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WORKER-006

**tayyorlov_masteri#1 → brigader#1** · P1 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. T ning login boshqarish endpointi, I ning o‘z autentifikatsiyasi alohida.

**When** brigader#1 login ma’lumotini so‘raydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/workers/{worker_id}/login`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#worker).

Yaqin test — [`preparation_apparatus_settings_persist_for_the_authenticated_master` · preparation_apparatus_settings.rs:14](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) · [`test · preparation creates a worker and sets up login from the profile` · preparation_workers_screen_test.dart:23](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L23). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## CUTPLAN

### Bichim va formula suratini jamoaga topshirish

**Flutter va state** · [`_readQueue` · preparation_work_map_screen.dart:193](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L193) · [`_edit` · preparation_work_map_screen.dart:353](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L353) · [`_save` · preparation_cutting_edit_screen.dart:290](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_edit_screen.dart#L290) · [`preparationSubmitCutting` · mobile_api_preparation_cutting.dart:4](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L4) · [`_CutPriority` · preparation_cutting.dart:234](../../../../accord_mobile_v2/lib/src/features/preparation/logic/preparation_cutting.dart#L234) · [`_planCuttingVariants` · preparation_cutting.dart:442](../../../../accord_mobile_v2/lib/src/features/preparation/logic/preparation_cutting.dart#L442) · [`preparationReplaceCuttingSeriyo` · mobile_api_preparation_cutting.dart:128](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L128) · [`preparationSaveCuttingEdit` · mobile_api_preparation_cutting.dart:147](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L147)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit` · `GET /v1/mobile/preparation/cutting/work-map/{id}/edit` · `POST /v1/mobile/preparation/cutting/work-map/{id}/seriyo` · `PATCH /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Router** · [`routes` · core.rs:88](../../../src/http/router/mobile/core.rs#L88) · [`routes` · core.rs:100](../../../src/http/router/mobile/core.rs#L100) · [`routes` · core.rs:95](../../../src/http/router/mobile/core.rs#L95)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL.

**ERP, domen va saqlash** · [`authorize` · preparation.rs:55](../../../src/http/handlers/preparation.rs#L55) · [`cutting_worker` · cutting_work.rs:24](../../../src/http/handlers/preparation/cutting_work.rs#L24) · [`cutting_master` · cutting_work.rs:48](../../../src/http/handlers/preparation/cutting_work.rs#L48) · [`validate` · cutting_work.rs:108](../../../src/core/preparation_parts/cutting_work.rs#L108) · [`resolve` · cutting_work.rs:145](../../../src/core/preparation_parts/cutting_work.rs#L145) · [`guided_roll` · cutting_work.rs:233](../../../src/core/preparation_parts/cutting_work.rs#L233) · [`automatic_guided_roll` · cutting_work.rs:257](../../../src/core/preparation_parts/cutting_work.rs#L257) · [`require_worker_settings` · workers.rs:438](../../../src/db/postgres_preparation/workers.rs#L438) · [`resolve_cutting_plan` · cutting_work.rs:208](../../../src/db/postgres_preparation/cutting_work.rs#L208) · [`submit_cutting_job` · cutting_work.rs:441](../../../src/db/postgres_preparation/cutting_work.rs#L441) · [`resolve_cutting_plan` · cutting_work.rs:249](../../../src/db/postgres_preparation/cutting_work.rs#L249) · [`save_cutting_plan` · cutting_work.rs:411](../../../src/db/postgres_preparation/cutting_work.rs#L411) · [`edit_cutting_plan` · cutting_work.rs:524](../../../src/db/postgres_preparation/cutting_work.rs#L524) · [`set_legacy_cutting_warehouse` · cutting_work.rs:587](../../../src/db/postgres_preparation/cutting_work.rs#L587) · [`replace_cutting_seriyo` · cutting_work.rs:732](../../../src/db/postgres_preparation/cutting_work.rs#L732)

**Yaqin testlar** · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · CPP apparatus mixes orders and formulas only in Barchasi` · preparation_orders_list_test.dart:1118](../../../../accord_mobile_v2/test/preparation_orders_list_test.dart#L1118) · [`test · micron allowance is reserved once per parent and uses the saved range` · preparation_cutting_test.dart:38](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L38) · [`test · 2200–2500 mm admits both endpoints and rejects outside layouts` · preparation_cutting_test.dart:58](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L58) · [`test · manual mixed lengths separate variant metres from order output` · preparation_cutting_test.dart:125](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L125) · [`test · automatic mode offers a variant only when the regular plan is narrow` · preparation_cutting_test.dart:161](../../../../accord_mobile_v2/test/preparation_cutting_test.dart#L161) · [`rezka_layout_is_saved_without_lane_confirmation_and_selects_the_machine` · cutting_work.rs:546](../../../src/core/preparation_parts/cutting_work.rs#L546) · [`test · master edits the saved plan in place and running rolls stay read-only` · preparation_cutting_edit_screen_test.dart:18](../../../../accord_mobile_v2/test/preparation_cutting_edit_screen_test.dart#L18)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CUTPLAN-001](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTPLAN-002](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-002) | T1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTPLAN-003](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-003) | T1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTPLAN-004](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-004) | T1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTPLAN-005](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-005) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTPLAN-006](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-006) | I1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTPLAN-007](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-007) | T1 → T1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTPLAN-008](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-008) | I1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTPLAN-009](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-009) | I1 → I2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-CUTPLAN-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. Bitta request_id va o‘zgarmagan reja ikki marta yuborildi.

**When** tayyorlov_masteri#1 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Bitta job. Bichim rejasi va retsept nusxasi saqlanadi. Ishga olinmagan vazifani I navbatdan oladi. Navbat, revision va formula tarkibini I sifatida qayta ochish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutplan).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:449](../../../src/http/admin_route_tests/preparation_orders.rs#L449).

#### CR-CUTPLAN-002

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. I submit qiladi.

**When** tayyorlov_ishchisi#1 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** I ijrochi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutplan).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:450](../../../src/http/admin_route_tests/preparation_orders.rs#L450).

#### CR-CUTPLAN-003

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. T reja yubordi. So‘ng asl retsept nomi o‘zgardi.

**When** tayyorlov_ishchisi#1 navbatni o‘qiydi.

**Then** Rejadagi avvalgi nom va tarkib qoladi. O‘z omborlari va qat’iy formula nusxasi ko‘rinadi. Navbat, revision va formula tarkibini I sifatida qayta ochish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutplan).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:440](../../../src/http/admin_route_tests/preparation_orders.rs#L440).

#### CR-CUTPLAN-004

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. I boshqa jamoada.

**When** tayyorlov_ishchisi#1 navbatni o‘qiydi.

**Then** Bo‘sh ro‘yxat va faqat o‘z omborlari. T1 vazifasi ko‘rinmaydi. Navbat, revision va formula tarkibini I sifatida qayta ochish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutplan).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:451](../../../src/http/admin_route_tests/preparation_orders.rs#L451).

#### CR-CUTPLAN-005

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. Begona jamoa id bo‘yicha tahrir.

**When** tayyorlov_masteri#2 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Team scope. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutplan).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:493](../../../src/http/admin_route_tests/preparation_orders.rs#L493).

#### CR-CUTPLAN-006

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. I allaqachon olgan.

**When** tayyorlov_masteri#1 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Pending tahriri yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutplan).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:540](../../../src/http/admin_route_tests/preparation_orders.rs#L540).

#### CR-CUTPLAN-007

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. Pending va amaldagi revision.

**When** tayyorlov_masteri#1 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Reja tarixi bilan yangilanadi. Bichim rejasi va retsept nusxasi saqlanadi. Ishga olinmagan vazifani I navbatdan oladi. Navbat, revision va formula tarkibini I sifatida qayta ochish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#cutplan).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:534](../../../src/http/admin_route_tests/preparation_orders.rs#L534).

#### CR-CUTPLAN-008

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. Ishchi reja qatorini ko‘ra oladi.

**When** tayyorlov_ishchisi#1 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Master plan tahririni I bajarolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutplan).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · CPP apparatus mixes orders and formulas only in Barchasi` · preparation_orders_list_test.dart:1118](../../../../accord_mobile_v2/test/preparation_orders_list_test.dart#L1118). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTPLAN-009

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P1 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. Ishchi reja qatorini ko‘ra oladi.

**When** tayyorlov_ishchisi#2 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Master plan tahririni I bajarolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/submit` · `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutplan).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · CPP apparatus mixes orders and formulas only in Barchasi` · preparation_orders_list_test.dart:1118](../../../../accord_mobile_v2/test/preparation_orders_list_test.dart#L1118). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## CUTQUEUE

### Navbat joyi va apparat bandligi

**Flutter va state** · [`_readQueue` · preparation_work_map_screen.dart:193](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L193) · [`_edit` · preparation_work_map_screen.dart:353](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L353) · [`preparationCuttingQueueHead` · preparation_cutting_work.dart:8](../../../../accord_mobile_v2/lib/src/features/preparation/models/preparation_cutting_work.dart#L8) · [`preparationMoveCuttingSequence` · mobile_api_preparation_cutting.dart:173](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L173)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/preparation/cutting/work-map` · `POST /v1/mobile/preparation/cutting/work-map/sequence`

**Router** · [`routes` · core.rs:97](../../../src/http/router/mobile/core.rs#L97) · [`routes` · core.rs:98](../../../src/http/router/mobile/core.rs#L98)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL.

**ERP, domen va saqlash** · [`authorize` · preparation.rs:55](../../../src/http/handlers/preparation.rs#L55) · [`cutting_worker` · cutting_work.rs:24](../../../src/http/handlers/preparation/cutting_work.rs#L24) · [`apply_cutting_command` · cutting_work.rs:1051](../../../src/db/postgres_preparation/cutting_work.rs#L1051) · [`sequence_version` · cutting_work.rs:119](../../../src/db/postgres_preparation/cutting_work.rs#L119) · [`is_movable` · cutting_work.rs:138](../../../src/db/postgres_preparation/cutting_work.rs#L138) · [`move_cutting_sequence` · cutting_work.rs:677](../../../src/db/postgres_preparation/cutting_work.rs#L677) · [`move_cutting_sequence` · cutting_work.rs:708](../../../src/db/postgres_preparation/cutting_work.rs#L708)

**Yaqin testlar** · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · master keeps the active roll fixed and saves the new pending order` · preparation_work_map_screen_test.dart:101](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L101)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CUTQUEUE-001](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTQUEUE-002](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-002) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTQUEUE-003](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-003) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTQUEUE-004](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-004) | T1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTQUEUE-005](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-005) | I1 → T1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTQUEUE-006](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-006) | I1 → T1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTQUEUE-007](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-007) | I1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTQUEUE-008](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-008) | I1 → I2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-CUTQUEUE-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 qatnashgan navbatda ikkita bichim bor. Ko‘chadigan pending yoki ruxsatli paused yozuv, versiya mos.

**When** tayyorlov_masteri#1 sequence_version bilan ishni yuqoriga olib chiqadi.

**Then** Navbat versiyasi almashadi. Band apparatning haqiqiy bosh vazifasi saqlanadi. I Start qilishdan oldin boshni tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map` · `POST /v1/mobile/preparation/cutting/work-map/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutqueue).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:504](../../../src/http/admin_route_tests/preparation_orders.rs#L504).

#### CR-CUTQUEUE-002

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 qatnashgan navbatda ikkita bichim bor. Eskirgan versiya va boshqa tartib.

**When** tayyorlov_masteri#1 sequence_version bilan ishni yuqoriga olib chiqadi.

**Then** Versiya konflikti. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map` · `POST /v1/mobile/preparation/cutting/work-map/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutqueue).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:512](../../../src/http/admin_route_tests/preparation_orders.rs#L512).

#### CR-CUTQUEUE-003

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 qatnashgan navbatda ikkita bichim bor. Begona jamoa.

**When** tayyorlov_masteri#2 sequence_version bilan ishni yuqoriga olib chiqadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map` · `POST /v1/mobile/preparation/cutting/work-map/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutqueue).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:503](../../../src/http/admin_route_tests/preparation_orders.rs#L503).

#### CR-CUTQUEUE-004

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 qatnashgan navbatda ikkita bichim bor. I master xaritasiga murojaat qildi.

**When** tayyorlov_ishchisi#1 master work-map ni ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map` · `POST /v1/mobile/preparation/cutting/work-map/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutqueue).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:490](../../../src/http/admin_route_tests/preparation_orders.rs#L490).

#### CR-CUTQUEUE-005

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 qatnashgan navbatda ikkita bichim bor. I1 pauza qilgan va rulon joyida. T1 navbatni o‘zgartirdi.

**When** tayyorlov_ishchisi#2 yuqoriga ko‘chirilgan boshqa ishga Start qiladi.

**Then** Band apparat sabab boshqa ishga 409. Navbatning tasdiqlangan o‘zgarishi saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map` · `POST /v1/mobile/preparation/cutting/work-map/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutqueue).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:574](../../../src/http/admin_route_tests/preparation_orders.rs#L574).

#### CR-CUTQUEUE-006

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 qatnashgan navbatda ikkita bichim bor. I1 pauza qilgan va rulon joyida. T1 navbatni o‘zgartirdi.

**When** tayyorlov_ishchisi#1 yuqoriga ko‘chirilgan boshqa ishga Start qiladi.

**Then** Band apparat sabab boshqa ishga 409. Navbatning tasdiqlangan o‘zgarishi saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map` · `POST /v1/mobile/preparation/cutting/work-map/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutqueue).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:574](../../../src/http/admin_route_tests/preparation_orders.rs#L574).

#### CR-CUTQUEUE-007

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 qatnashgan navbatda ikkita bichim bor. I ishchi navbatini ko‘radi.

**When** tayyorlov_ishchisi#1 sequence_version bilan ishni yuqoriga olib chiqadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoa rejasining ketma-ketligini master yozadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map` · `POST /v1/mobile/preparation/cutting/work-map/sequence`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutqueue).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · master keeps the active roll fixed and saves the new pending order` · preparation_work_map_screen_test.dart:101](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L101). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTQUEUE-008

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P1 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 qatnashgan navbatda ikkita bichim bor. I ishchi navbatini ko‘radi.

**When** tayyorlov_ishchisi#2 sequence_version bilan ishni yuqoriga olib chiqadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoa rejasining ketma-ketligini master yozadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map` · `POST /v1/mobile/preparation/cutting/work-map/sequence`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutqueue).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · master keeps the active roll fixed and saves the new pending order` · preparation_work_map_screen_test.dart:101](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L101). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## CUTSTART

### Bichimni olish

**Flutter va state** · [`isAllowed` · preparation_cutting_job_sheet.dart:89](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L89) · [`_run` · preparation_cutting_job_sheet.dart:273](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L273) · [`_read` · preparation_cutting_work_screen.dart:289](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L289) · [`preparationCuttingDaily` · mobile_api_preparation_cutting.dart:245](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L245)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Router** · [`routes` · core.rs:89](../../../src/http/router/mobile/core.rs#L89) · [`routes` · core.rs:92](../../../src/http/router/mobile/core.rs#L92)

**Ruxsat** · I uchun amaldagi tayyorlov logini, jamoa va preparation apparati tekshiriladi. team queue qulf, job.worker_id biriktirilgach boshqa ref o‘tmaydi.

**ERP, domen va saqlash** · [`require_cutting_worker` · cutting_work.rs:35](../../../src/http/handlers/preparation/cutting_work.rs#L35) · [`apply_cutting_command` · cutting_work.rs:988](../../../src/db/postgres_preparation/cutting_work.rs#L988) · [`worker_team` · cutting_work.rs:1112](../../../src/db/postgres_preparation/cutting_work.rs#L1112) · [`next` · cutting_work.rs:420](../../../src/core/preparation_parts/cutting_work.rs#L420) · [`apply_cutting_command` · cutting_work.rs:1051](../../../src/db/postgres_preparation/cutting_work.rs#L1051)

**Yaqin testlar** · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CUTSTART-001](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-001) | T1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTSTART-002](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-002) | T1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTSTART-003](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-003) | T1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTSTART-004](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-004) | T1 → I1 → I2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTSTART-005](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-005) | I1 → I2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTSTART-006](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-006) | I1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTSTART-007](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-007) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTSTART-008](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-008) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTSTART-009](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-009) | I1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTSTART-010](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-010) | T1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTSTART-011](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-011) | T1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-CUTSTART-001

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. Bosh vazifa, jamoa mos.

**When** tayyorlov_ishchisi#1 Start yuboradi.

**Then** in_progress, bitta worker_id, started_at, revision va bitta event yoziladi. Master xaritasi yangilanadi. Egasi Pause yoki hisobot qiladi.

**Amal ijrochisi** I1 · **Avval** claimdan oldingi job.worker_id · **Keyin** band qiluvchi I1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutstart).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:474](../../../src/http/admin_route_tests/preparation_orders.rs#L474).

#### CR-CUTSTART-002

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. Boshqa jamoa.

**When** tayyorlov_ishchisi#1 Start yuboradi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutstart).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:466](../../../src/http/admin_route_tests/preparation_orders.rs#L466).

#### CR-CUTSTART-003

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. Navbat boshi o‘tkazib yuborildi.

**When** tayyorlov_ishchisi#1 Start yuboradi.

**Then** 409. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutstart).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:465](../../../src/http/admin_route_tests/preparation_orders.rs#L465).

#### CR-CUTSTART-004

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I1 qulfni birinchi oldi. I2 ayni job uchun raqobatlashmoqda.

**When** tayyorlov_ishchisi#2 Start yuboradi.

**Then** Faqat g‘olibning yozuvi qoladi. I2 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutstart).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:471](../../../src/http/admin_route_tests/preparation_orders.rs#L471).

#### CR-CUTSTART-005

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I1 qulfni birinchi oldi. I2 ayni job uchun raqobatlashmoqda.

**When** tayyorlov_ishchisi#2 Start yuboradi.

**Then** Faqat g‘olibning yozuvi qoladi. I2 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutstart).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:471](../../../src/http/admin_route_tests/preparation_orders.rs#L471).

#### CR-CUTSTART-006

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. Birinchi muvaffaqiyatdan keyin ayni payload va request_id.

**When** tayyorlov_ishchisi#1 Start yuboradi.

**Then** Joriy job qaytadi. Qo‘shimcha event va revision yo‘q. Master xaritasi yangilanadi. Egasi Pause yoki hisobot qiladi.

**Amal ijrochisi** I1 · **Avval** claimdan oldingi job.worker_id · **Keyin** band qiluvchi I1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutstart).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:474](../../../src/http/admin_route_tests/preparation_orders.rs#L474).

#### CR-CUTSTART-007

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** tayyorlov_masteri#1 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutstart).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTSTART-008

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** tayyorlov_masteri#2 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutstart).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTSTART-009

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** tayyorlov_ishchisi#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** tayyorlov_masteri#1 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutstart).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTSTART-010

**tayyorlov_masteri#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** aparatchi#1 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutstart).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTSTART-011

**tayyorlov_masteri#1 → homashyo_rezkachi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** homashyo_rezkachi#1 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutstart).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## CUTPAUSE

### Bichim pauzasi, astatka va davom ettirish

**Flutter va state** · [`isAllowed` · preparation_cutting_job_sheet.dart:89](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L89) · [`_run` · preparation_cutting_job_sheet.dart:273](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L273) · [`_read` · preparation_cutting_work_screen.dart:289](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L289) · [`preparationCuttingDaily` · mobile_api_preparation_cutting.dart:245](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L245)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Router** · [`routes` · core.rs:89](../../../src/http/router/mobile/core.rs#L89) · [`routes` · core.rs:92](../../../src/http/router/mobile/core.rs#L92)

**Ruxsat** · I uchun amaldagi tayyorlov logini, jamoa va preparation apparati tekshiriladi. team queue qulf, job.worker_id biriktirilgach boshqa ref o‘tmaydi.

**ERP, domen va saqlash** · [`require_cutting_worker` · cutting_work.rs:35](../../../src/http/handlers/preparation/cutting_work.rs#L35) · [`apply_cutting_command` · cutting_work.rs:988](../../../src/db/postgres_preparation/cutting_work.rs#L988) · [`worker_team` · cutting_work.rs:1112](../../../src/db/postgres_preparation/cutting_work.rs#L1112) · [`apply_cutting_command` · cutting_work.rs:1023](../../../src/db/postgres_preparation/cutting_work.rs#L1023) · [`next` · cutting_work.rs:420](../../../src/core/preparation_parts/cutting_work.rs#L420) · [`validate` · cutting_work.rs:471](../../../src/core/preparation_parts/cutting_work.rs#L471) · [`apply_cutting_command` · cutting_work.rs:1051](../../../src/db/postgres_preparation/cutting_work.rs#L1051) · [`occupies_machine` · cutting_work.rs:149](../../../src/db/postgres_preparation/cutting_work.rs#L149) · [`apply_cutting_command` · cutting_work.rs:1032](../../../src/db/postgres_preparation/cutting_work.rs#L1032) · [`apply_cutting_command` · cutting_work.rs:1072](../../../src/db/postgres_preparation/cutting_work.rs#L1072)

**Yaqin testlar** · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CUTPAUSE-001](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-001) | I1 → I1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTPAUSE-002](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-002) | I1 → I2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTPAUSE-003](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-003) | I1 → T1 → I2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTPAUSE-004](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-004) | I1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTPAUSE-005](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-005) | I1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTPAUSE-006](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-006) | I1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTPAUSE-007](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-007) | I1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTPAUSE-008](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-008) | I1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTPAUSE-009](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-009) | I1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTPAUSE-010](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-010) | I1 → I1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTPAUSE-011](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-011) | I1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTPAUSE-012](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-012) | I1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-CUTPAUSE-001

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Paused, bosh vazifa va retsept mavjud.

**When** tayyorlov_ishchisi#1 paused ish uchun Resume yuboradi.

**Then** in_progress. Avvalgi worker_id o‘zgarmaydi. Yangi revision va event, oldingi rulonlar saqlanadi. I qayta pauza yoki ajratish qiladi. T monitoringda ko‘radi.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:658](../../../src/http/admin_route_tests/preparation_orders.rs#L658).

#### CR-CUTPAUSE-002

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · PARTIALLY_COVERED · [Q15](../open-questions/README.md#q15)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Bitta jamoa, smena o‘zgargan, paused, rulon yechilgan.

**When** tayyorlov_ishchisi#2 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q15). Tekshiriladigan kod natijasi — Worker_id almashish yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Ochiq qaror Q15. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:591](../../../src/http/admin_route_tests/preparation_orders.rs#L591).

#### CR-CUTPAUSE-003

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#2** · P0 · NOT_COVERED · [Q15](../open-questions/README.md#q15)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Bitta jamoa, smena o‘zgargan, paused, rulon yechilgan.

**When** tayyorlov_ishchisi#2 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q15). Tekshiriladigan kod natijasi — Worker_id almashish yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Ochiq qaror Q15. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:591](../../../src/http/admin_route_tests/preparation_orders.rs#L591). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTPAUSE-004

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. I1 pauzada qolgan, rulon yechilmagan.

**When** tayyorlov_ishchisi#2 paused ish uchun Resume yuboradi.

**Then** Hatto bir jamoada ham owner tengligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:471](../../../src/http/admin_route_tests/preparation_orders.rs#L471).

#### CR-CUTPAUSE-005

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Ijrochi tayyorlov ishchisi emas.

**When** tayyorlov_masteri#1 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTPAUSE-006

**tayyorlov_ishchisi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Ijrochi tayyorlov ishchisi emas.

**When** aparatchi#1 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTPAUSE-007

**tayyorlov_ishchisi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Ijrochi tayyorlov ishchisi emas.

**When** rezka_master#1 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTPAUSE-008

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Eski job, retsept yo‘q.

**When** tayyorlov_ishchisi#1 paused ish uchun Resume yuboradi.

**Then** Formulasiz ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:794](../../../src/http/admin_route_tests/preparation_orders.rs#L794).

#### CR-CUTPAUSE-009

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. in_progress, control active.

**When** tayyorlov_ishchisi#1 Pause qiladi.

**Then** paused va band. Rulon yechilmagan. worker_id o‘sha, bitta pause event. I qayta pauza yoki ajratish qiladi. T monitoringda ko‘radi.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutpause).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:560](../../../src/http/admin_route_tests/preparation_orders.rs#L560).

#### CR-CUTPAUSE-010

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Ijobiy metr, rolls bo‘sh, running yoki paused.

**When** tayyorlov_ishchisi#1 Remainder yuboradi.

**Then** Astatka tarixi qo‘shiladi. Job holati o‘zgarmaydi, rulon kirimi yo‘q. I qayta pauza yoki ajratish qiladi. T monitoringda ko‘radi.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:641](../../../src/http/admin_route_tests/preparation_orders.rs#L641).

#### CR-CUTPAUSE-011

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. in_progress.

**When** tayyorlov_ishchisi#2 Pause yoki astatka yozishga urinadi.

**Then** Begona worker. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:591](../../../src/http/admin_route_tests/preparation_orders.rs#L591).

#### CR-CUTPAUSE-012

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Remainder 0 yoki rolls yuborilgan.

**When** tayyorlov_ishchisi#1 Remainder yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Validatsiya. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/cutting/queue` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutpause).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## CUTCTRL

### Bichimni muzlatish, erta yopish va bekor qilish

**Flutter va state** · [`_readQueue` · preparation_work_map_screen.dart:193](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L193) · [`_edit` · preparation_work_map_screen.dart:353](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L353) · [`isAllowed` · preparation_cutting_job_sheet.dart:89](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L89) · [`_run` · preparation_cutting_job_sheet.dart:273](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L273) · [`_read` · preparation_cutting_work_screen.dart:289](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L289) · [`preparationControlCutting` · mobile_api_preparation_cutting.dart:115](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L115) · [`preparationCuttingDaily` · mobile_api_preparation_cutting.dart:245](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L245)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/preparation/cutting/work-map/{id}/control` · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Router** · [`routes` · core.rs:96](../../../src/http/router/mobile/core.rs#L96) · [`routes` · core.rs:92](../../../src/http/router/mobile/core.rs#L92)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. I faqat o‘z ishini yechadi.

**ERP, domen va saqlash** · [`authorize` · preparation.rs:55](../../../src/http/handlers/preparation.rs#L55) · [`cutting_worker` · cutting_work.rs:24](../../../src/http/handlers/preparation/cutting_work.rs#L24) · [`require_cutting_worker` · cutting_work.rs:35](../../../src/http/handlers/preparation/cutting_work.rs#L35) · [`apply_cutting_command` · cutting_work.rs:988](../../../src/db/postgres_preparation/cutting_work.rs#L988) · [`worker_team` · cutting_work.rs:1112](../../../src/db/postgres_preparation/cutting_work.rs#L1112) · [`validate` · cutting_work.rs:487](../../../src/core/preparation_parts/cutting_work.rs#L487) · [`occupies_machine` · cutting_work.rs:149](../../../src/db/postgres_preparation/cutting_work.rs#L149) · [`control_cutting_job` · cutting_work.rs:780](../../../src/db/postgres_preparation/cutting_work.rs#L780) · [`control_cutting_job` · cutting_work.rs:806](../../../src/db/postgres_preparation/cutting_work.rs#L806) · [`apply_cutting_command` · cutting_work.rs:1033](../../../src/db/postgres_preparation/cutting_work.rs#L1033) · [`apply_cutting_command` · cutting_work.rs:1023](../../../src/db/postgres_preparation/cutting_work.rs#L1023) · [`apply_cutting_command` · cutting_work.rs:1039](../../../src/db/postgres_preparation/cutting_work.rs#L1039) · [`apply_cutting_command` · cutting_work.rs:1080](../../../src/db/postgres_preparation/cutting_work.rs#L1080)

**Yaqin testlar** · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`roll_reports_require_measurements_and_valid_order_ids` · cutting_work.rs:616](../../../src/core/preparation_parts/cutting_work.rs#L616)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Bichim rulonini kirim qilish va yopish](../operations/05-tayyorlov-va-bichim.md#cutroll)

**Obyektlar** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CUTCTRL-001](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-001) | I1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTCTRL-002](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-002) | I1 → T2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTCTRL-003](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-003) | T1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTCTRL-004](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-004) | T1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTCTRL-005](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-005) | I1 → T1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTCTRL-006](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-006) | T1 → I1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTCTRL-007](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-007) | I1 → T1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTCTRL-008](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-008) | T1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTCTRL-009](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-009) | I1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTCTRL-010](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-010) | I1 → T1 → I1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTCTRL-011](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-011) | T1 → D1 → T2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTCTRL-012](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-012) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTCTRL-013](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-013) | I1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTCTRL-014](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-014) | I1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-CUTCTRL-001

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. Band, retsept bor, T1 joriy master.

**When** tayyorlov_masteri#1 Freeze yuboradi.

**Then** Har ikki profil delta oladi. Band bo‘lsa freeze_requested, bo‘sh bo‘lsa frozen. master_control tarixi va revision yoziladi. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/work-map/{id}/control`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutctrl).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:744](../../../src/http/admin_route_tests/preparation_orders.rs#L744).

#### CR-CUTCTRL-002

**tayyorlov_ishchisi#1 → tayyorlov_masteri#2** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. T2 boshqa jamoada.

**When** tayyorlov_masteri#2 Freeze yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/work-map/{id}/control`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutctrl).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:739](../../../src/http/admin_route_tests/preparation_orders.rs#L739).

#### CR-CUTCTRL-003

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. I master boshqaruvini chaqirdi.

**When** tayyorlov_ishchisi#1 Freeze yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutctrl).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:740](../../../src/http/admin_route_tests/preparation_orders.rs#L740).

#### CR-CUTCTRL-004

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. Pending va active.

**When** tayyorlov_masteri#1 Cancel yoki CloseEarly ni alohida nusxada yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Cancel faqat pending uchun. CloseEarly pending ishga yo‘q. Cancel → cancelled va event. Noqonuniy erta yopish holatni o‘zgartirmaydi. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/work-map/{id}/control`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutctrl).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`roll_reports_require_measurements_and_valid_order_ids` · cutting_work.rs:616](../../../src/core/preparation_parts/cutting_work.rs#L616). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTCTRL-005

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. I1 ishlayotganida T1 Freeze berdi, holat freeze_requested.

**When** tayyorlov_ishchisi#1 valid rulonlarni yechadi.

**Then** paused, frozen, roll_detached, barcode li kirim. Worker I1. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutctrl).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:758](../../../src/http/admin_route_tests/preparation_orders.rs#L758).

#### CR-CUTCTRL-006

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. T1 Freeze berdi, I1 yechdi va frozen.

**When** tayyorlov_masteri#1 Unfreeze beradi.

**Then** active, job hali paused. Egasi I1 va oldingi kirim saqlanadi. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/work-map/{id}/control`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutctrl).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:764](../../../src/http/admin_route_tests/preparation_orders.rs#L764).

#### CR-CUTCTRL-007

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#2** · P0 · NOT_COVERED

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. T1 muzlatdi, I2 o‘sha jamoada.

**When** tayyorlov_ishchisi#2 DetachRoll qiladi.

**Then** Faqat egasi rulonni yechadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutctrl).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:585](../../../src/http/admin_route_tests/preparation_orders.rs#L585). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTCTRL-008

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. So‘rov freeze_requested yoki early_close_requested.

**When** tayyorlov_ishchisi#1 Resume yoki Complete qiladi.

**Then** DetachRoll dan boshqa harakat o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutctrl).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`roll_reports_require_measurements_and_valid_order_ids` · cutting_work.rs:616](../../../src/core/preparation_parts/cutting_work.rs#L616). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTCTRL-009

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. Ish boshlangan, rulon yechilgan, active, sabab 1–2000 belgi.

**When** tayyorlov_masteri#1 CloseEarly qiladi.

**Then** early_closed va completed, sabab va tarix saqlanadi. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/work-map/{id}/control`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutctrl).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:770](../../../src/http/admin_route_tests/preparation_orders.rs#L770).

#### CR-CUTCTRL-010

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. Band retseptli ishda T1 sabab bilan CloseEarly berdi.

**When** tayyorlov_ishchisi#1 so‘rovga DetachRoll bilan javob beradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — I1 yechmaguncha so‘rov ochiq. Kirim tasdiqlansa early_closed, completed va eventlar birga saqlanadi. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutctrl).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`roll_reports_require_measurements_and_valid_order_ids` · cutting_work.rs:616](../../../src/core/preparation_parts/cutting_work.rs#L616). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTCTRL-011

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED · [Q14](../open-questions/README.md#q14)

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. D master almashtirdi. Oldingi frozen job, yangi master jamoada.

**When** tayyorlov_masteri#2 Unfreeze qiladi.

**Then** Biznes qarori ochiq (Q14). Tekshiriladigan kod natijasi — Qulf team bilan tekshiriladi. active, eski master tarixi qoladi, yangi master_control T2 bilan. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/preparation/cutting/work-map/{id}/control`

**Talab asosi** · Ochiq qaror Q14. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutctrl).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`roll_reports_require_measurements_and_valid_order_ids` · cutting_work.rs:616](../../../src/core/preparation_parts/cutting_work.rs#L616). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTCTRL-012

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. T1 ning ishlayotgan jamoasiga T2 mas’ul emas. Revision to‘g‘ri.

**When** tayyorlov_masteri#2 Freeze yuboradi.

**Then** Boshqa master bir xil rol bilan bu jamoaning ishini muzlata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/work-map/{id}/control`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutctrl).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303).

#### CR-CUTCTRL-013

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. Ishchi boshlangan jobga ega.

**When** tayyorlov_ishchisi#1 Freeze yuboradi.

**Then** DetachRoll bilan master Freeze alohida. I boshqaruvchi sifatida muzlata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutctrl).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`roll_reports_require_measurements_and_valid_order_ids` · cutting_work.rs:616](../../../src/core/preparation_parts/cutting_work.rs#L616). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTCTRL-014

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · NOT_COVERED

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. Ishchi boshlangan jobga ega.

**When** tayyorlov_ishchisi#2 Freeze yuboradi.

**Then** DetachRoll bilan master Freeze alohida. I boshqaruvchi sifatida muzlata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutctrl).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`roll_reports_require_measurements_and_valid_order_ids` · cutting_work.rs:616](../../../src/core/preparation_parts/cutting_work.rs#L616). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## CUTROLL

### Bichim rulonini kirim qilish va yopish

**Flutter va state** · [`isAllowed` · preparation_cutting_job_sheet.dart:89](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L89) · [`_run` · preparation_cutting_job_sheet.dart:273](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L273) · [`_read` · preparation_cutting_work_screen.dart:289](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L289) · [`_reprint` · preparation_cutting_history_sheet.dart:115](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_history_sheet.dart#L115) · [`preparationCuttingDaily` · mobile_api_preparation_cutting.dart:245](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L245) · [`preparationCuttingRollLabel` · mobile_api_preparation_cutting.dart:40](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L40) · [`inventoryAssets` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart:129](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L129)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/preparation/cutting/queue/{id}/action` · `POST /v1/mobile/preparation/cutting/queue/{id}/label` · `GET /v1/mobile/admin/inventory/assets`

**Router** · [`routes` · core.rs:92](../../../src/http/router/mobile/core.rs#L92) · [`routes` · core.rs:93](../../../src/http/router/mobile/core.rs#L93) · [`inventory_and_system_routes` · inventory_and_system.rs:8](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L8)

**Ruxsat** · I uchun amaldagi tayyorlov logini, jamoa va preparation apparati tekshiriladi. team queue qulf, job.worker_id biriktirilgach boshqa ref o‘tmaydi.

**ERP, domen va saqlash** · [`require_cutting_worker` · cutting_work.rs:35](../../../src/http/handlers/preparation/cutting_work.rs#L35) · [`apply_cutting_command` · cutting_work.rs:988](../../../src/db/postgres_preparation/cutting_work.rs#L988) · [`worker_team` · cutting_work.rs:1112](../../../src/db/postgres_preparation/cutting_work.rs#L1112) · [`cutting_receipt_item` · cutting_work.rs:302](../../../src/db/postgres_preparation/cutting_work.rs#L302) · [`apply_cutting_command` · cutting_work.rs:999](../../../src/db/postgres_preparation/cutting_work.rs#L999) · [`validate` · cutting_work.rs:487](../../../src/core/preparation_parts/cutting_work.rs#L487) · [`validate` · cutting_work.rs:514](../../../src/core/preparation_parts/cutting_work.rs#L514) · [`service` · service.rs:20](../../../crates/mini_rs_gscale_domain/src/service.rs#L20) · [`validate` · cutting_work.rs:477](../../../src/core/preparation_parts/cutting_work.rs#L477) · [`apply_cutting_action` · cutting_work.rs:363](../../../src/http/handlers/preparation/cutting_work.rs#L363) · [`cutting_roll_label` · cutting_work.rs:397](../../../src/http/handlers/preparation/cutting_work.rs#L397) · [`apply_cutting_command` · cutting_work.rs:1023](../../../src/db/postgres_preparation/cutting_work.rs#L1023) · [`apply_cutting_command` · cutting_work.rs:1039](../../../src/db/postgres_preparation/cutting_work.rs#L1039) · [`apply_cutting_command` · cutting_work.rs:1080](../../../src/db/postgres_preparation/cutting_work.rs#L1080) · [`post_cutting_rolls` · cutting_work.rs:329](../../../src/db/postgres_preparation/cutting_work.rs#L329) · [`apply_cutting_command` · cutting_work.rs:1059](../../../src/db/postgres_preparation/cutting_work.rs#L1059) · [`cutting_receipt_label` · postgres_gscale_receipt.rs:193](../../../src/db/postgres_gscale_receipt.rs#L193)

**Yaqin testlar** · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`roll_reports_require_measurements_and_valid_order_ids` · cutting_work.rs:616](../../../src/core/preparation_parts/cutting_work.rs#L616) · [`bluetooth_print_requires_one_roll_and_supported_printer` · cutting_work.rs:588](../../../src/core/preparation_parts/cutting_work.rs#L588) · [`test · worker swipes tabs, keeps the warehouse action, and reprints from QR` · preparation_cutting_work_screen_test.dart:92](../../../../accord_mobile_v2/test/preparation_cutting_work_screen_test.dart#L92)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Inventar, vaqtinchalik joy va omborga qaytarish](../operations/14-inventar.md#place)

**Obyektlar** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CUTROLL-001](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-001) | I1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTROLL-002](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-002) | I1 → I2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTROLL-003](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-003) | I1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTROLL-004](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-004) | I1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTROLL-005](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-005) | I1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTROLL-006](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-006) | I1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTROLL-007](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-007) | I1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTROLL-008](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-008) | I1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTROLL-009](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-009) | I1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTROLL-010](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-010) | I1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTROLL-011](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-011) | I1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTROLL-012](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-012) | I1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTROLL-013](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-013) | I1 → I2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTROLL-014](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-014) | I1 → I1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-CUTROLL-015](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-015) | I1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |

#### CR-CUTROLL-001

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Faol yoki birinchi paused. Bir dona mos rulon.

**When** tayyorlov_ishchisi#1 DetachRoll yuboradi.

**Then** Kirim va stock xuddi shu transactionda, barcode, paused, roll_detached va pause event ichida aniq command. T ombordagi barcode ni, I o‘z tarixini va yorlig‘ini ko‘radi.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:597](../../../src/http/admin_route_tests/preparation_orders.rs#L597).

#### CR-CUTROLL-002

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Bitta jamoa, boshqa ijrochi.

**When** tayyorlov_ishchisi#2 DetachRoll yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:585](../../../src/http/admin_route_tests/preparation_orders.rs#L585).

#### CR-CUTROLL-003

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Begona ombor.

**When** tayyorlov_ishchisi#1 DetachRoll yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:584](../../../src/http/admin_route_tests/preparation_orders.rs#L584).

#### CR-CUTROLL-004

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. kg yo‘q yoki order noto‘g‘ri.

**When** tayyorlov_ishchisi#1 DetachRoll yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:590](../../../src/http/admin_route_tests/preparation_orders.rs#L590).

#### CR-CUTROLL-005

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Rulon yechilgan, Resume yo‘q. Yangi request_id.

**When** tayyorlov_ishchisi#1 DetachRoll yuboradi.

**Then** Ikkinchi kirim yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:644](../../../src/http/admin_route_tests/preparation_orders.rs#L644).

#### CR-CUTROLL-006

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Rulon yechilgan, Resume yo‘q, qo‘shimcha rulon berildi.

**When** tayyorlov_ishchisi#1 Complete yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:649](../../../src/http/admin_route_tests/preparation_orders.rs#L649).

#### CR-CUTROLL-007

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Yechilgan rulon saqlangan, 125 m astatka, Resume va yangi rulon 9650 m, 120.5 kg.

**When** tayyorlov_ishchisi#1 Complete va 20.5 m yakuniy astatka beradi.

**Then** completed, eski va yangi rulon jami ikki dona. Oldingi 125 m alohida saqlanadi. T ombordagi barcode ni, I o‘z tarixini va yorlig‘ini ko‘radi.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:664](../../../src/http/admin_route_tests/preparation_orders.rs#L664).

#### CR-CUTROLL-008

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Boshqa profil egasi nomidan yopmoqda.

**When** tayyorlov_ishchisi#2 Complete yuboradi.

**Then** Role yoki worker_id to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutroll).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:585](../../../src/http/admin_route_tests/preparation_orders.rs#L585).

#### CR-CUTROLL-009

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Boshqa profil egasi nomidan yopmoqda.

**When** tayyorlov_masteri#1 Complete yuboradi.

**Then** Role yoki worker_id to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#cutroll).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:585](../../../src/http/admin_route_tests/preparation_orders.rs#L585).

#### CR-CUTROLL-010

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Job allaqachon tugadi. Eski DetachRoll tanasi va request_id aynan takrorlandi.

**When** tayyorlov_ishchisi#1 DetachRoll yuboradi.

**Then** Joriy completed job va avvalgi yorliq. Ikki rulonligicha qoladi. Yangi yozuv yo‘q. T ombordagi barcode ni, I o‘z tarixini va yorlig‘ini ko‘radi.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:675](../../../src/http/admin_route_tests/preparation_orders.rs#L675).

#### CR-CUTROLL-011

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Ayni request_id, boshqa payload.

**When** tayyorlov_ishchisi#1 DetachRoll yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Konflikt. Avvalgi receipt yagona. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/action`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutroll).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`roll_reports_require_measurements_and_valid_order_ids` · cutting_work.rs:616](../../../src/core/preparation_parts/cutting_work.rs#L616). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTROLL-012

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. I1 muvaffaqiyatli yechdi.

**When** tayyorlov_masteri#1 prepared_roll inventarini ochadi.

**Then** Aynan bitta barcode. Stock eni 2096 mm, keng rulon orderga rezervlanmagan. T ombordagi barcode ni, I o‘z tarixini va yorlig‘ini ko‘radi.

**Amal ijrochisi** T1 · **Avval** I1 tayyorlagan rulon · **Keyin** I1 muallif, T1 faqat o‘qiydi.

**So‘rov** · `GET /v1/mobile/admin/inventory/assets`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:614](../../../src/http/admin_route_tests/preparation_orders.rs#L614).

#### CR-CUTROLL-013

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Bir jamoa, lekin produced_by boshqa.

**When** tayyorlov_ishchisi#2 birinchi ishning label so‘rovini yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/label`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:622](../../../src/http/admin_route_tests/preparation_orders.rs#L622).

#### CR-CUTROLL-014

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Boshqa job_id.

**When** tayyorlov_ishchisi#1 ayni barcode ni boshqa ishda qayta chop etadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/label`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:625](../../../src/http/admin_route_tests/preparation_orders.rs#L625).

#### CR-CUTROLL-015

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · COVERED

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. To‘g‘ri egasi, jamoa, job, submitted barcode.

**When** tayyorlov_ishchisi#1 yorliq so‘rovini takrorlaydi.

**Then** Bir xil EPC, kg, metr, ombor va en. Stock ko‘paymaydi. T ombordagi barcode ni, I o‘z tarixini va yorlig‘ini ko‘radi.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `POST /v1/mobile/preparation/cutting/queue/{id}/label`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutroll).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:634](../../../src/http/admin_route_tests/preparation_orders.rs#L634).


## CUTLOG

### Ijrochi kuni va jamoa tarixi

**Flutter va state** · [`isAllowed` · preparation_cutting_job_sheet.dart:89](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L89) · [`_run` · preparation_cutting_job_sheet.dart:273](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_job_sheet.dart#L273) · [`_read` · preparation_cutting_work_screen.dart:289](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L289) · [`_readQueue` · preparation_work_map_screen.dart:193](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L193) · [`_edit` · preparation_work_map_screen.dart:353](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L353) · [`_readHistory` · preparation_cutting_work_screen.dart:247](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L247) · [`preparationCuttingLive` · mobile_api_preparation_cutting.dart:62](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L62) · [`preparationCuttingDaily` · mobile_api_preparation_cutting.dart:202](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L202) · [`preparationCuttingLive` · mobile_api_preparation_cutting.dart:66](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L66)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/preparation/cutting/history` · `GET /v1/mobile/preparation/cutting/daily` · `GET /v1/mobile/preparation/cutting/work-map/completed` · `GET /v1/mobile/preparation/cutting/live`

**Router** · [`routes` · core.rs:90](../../../src/http/router/mobile/core.rs#L90) · [`routes` · core.rs:91](../../../src/http/router/mobile/core.rs#L91) · [`routes` · core.rs:99](../../../src/http/router/mobile/core.rs#L99) · [`routes` · core.rs:94](../../../src/http/router/mobile/core.rs#L94)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. I kunligi worker ref va Toshkent sanasiga qaraydi.

**ERP, domen va saqlash** · [`require_cutting_worker` · cutting_work.rs:35](../../../src/http/handlers/preparation/cutting_work.rs#L35) · [`apply_cutting_command` · cutting_work.rs:988](../../../src/db/postgres_preparation/cutting_work.rs#L988) · [`worker_team` · cutting_work.rs:1112](../../../src/db/postgres_preparation/cutting_work.rs#L1112) · [`authorize` · preparation.rs:55](../../../src/http/handlers/preparation.rs#L55) · [`cutting_worker` · cutting_work.rs:24](../../../src/http/handlers/preparation/cutting_work.rs#L24) · [`stream_cutting` · cutting_work.rs:185](../../../src/http/handlers/preparation/cutting_work.rs#L185) · [`cutting_history` · cutting_work.rs:286](../../../src/http/handlers/preparation/cutting_work.rs#L286) · [`completed_cutting_work` · cutting_work.rs:841](../../../src/db/postgres_preparation/cutting_work.rs#L841) · [`cutting_history` · cutting_work.rs:880](../../../src/db/postgres_preparation/cutting_work.rs#L880) · [`cutting_daily` · cutting_work.rs:914](../../../src/db/postgres_preparation/cutting_work.rs#L914) · [`daily_cutting_remainders` · cutting_work.rs:960](../../../src/db/postgres_preparation/cutting_work.rs#L960)

**Yaqin testlar** · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CUTLOG-001](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-001) | I1 → I1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-CUTLOG-002](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-002) | I1 → I2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTLOG-003](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-003) | I1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTLOG-004](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-004) | T1 → I1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTLOG-005](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-005) | I1 → T2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CUTLOG-006](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-006) | T1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CUTLOG-007](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-007) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-CUTLOG-001

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P1 · COVERED

**Given** tayyorlov_ishchisi#1 ning bichim yozuvlari bor. Joriy sana, tugagan ish.

**When** tayyorlov_ishchisi#1 kunlik yoki jamoa tarixini ochadi.

**Then** Kunlik natijada ikkala rulon saqlangan. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/history` · `GET /v1/mobile/preparation/cutting/daily`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#cutlog).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:680](../../../src/http/admin_route_tests/preparation_orders.rs#L680).

#### CR-CUTLOG-002

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P1 · PARTIALLY_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 ning bichim yozuvlari bor. I2 o‘z kunligini o‘qiydi.

**When** tayyorlov_ishchisi#2 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — I1 shaxsiy natijasi I2 ga yozilmaydi. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/history` · `GET /v1/mobile/preparation/cutting/daily`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutlog).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:680](../../../src/http/admin_route_tests/preparation_orders.rs#L680).

#### CR-CUTLOG-003

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 ning bichim yozuvlari bor. Jamoa umumiy, completed yoki history kesimi tanlandi.

**When** tayyorlov_masteri#1 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — T completed va I team history turli proyeksiya. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** T1 · **Avval** job.worker_id I1 · **Keyin** shart bajarilsa job.worker_id I1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map/completed` · `GET /v1/mobile/preparation/cutting/live`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutlog).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:699](../../../src/http/admin_route_tests/preparation_orders.rs#L699).

#### CR-CUTLOG-004

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · PARTIALLY_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 ning bichim yozuvlari bor. Jamoa umumiy, completed yoki history kesimi tanlandi.

**When** tayyorlov_ishchisi#1 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — T completed va I team history turli proyeksiya. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id T1 · **Keyin** shart bajarilsa job.worker_id T1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/history` · `GET /v1/mobile/preparation/cutting/daily`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutlog).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:699](../../../src/http/admin_route_tests/preparation_orders.rs#L699).

#### CR-CUTLOG-005

**tayyorlov_ishchisi#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 ning bichim yozuvlari bor. T2 boshqa jamoada.

**When** tayyorlov_masteri#2 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — O‘z completed ro‘yxati ochiladi. I1 yozuvi ko‘rinmaydi. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** T2 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map/completed` · `GET /v1/mobile/preparation/cutting/live`

**Talab asosi** · Ochiq qaror Q42. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutlog).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:493](../../../src/http/admin_route_tests/preparation_orders.rs#L493).

#### CR-CUTLOG-006

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q14](../open-questions/README.md#q14)

**Given** tayyorlov_masteri#1 ning bichim yozuvlari bor. Tayyorlov sexidagi tarix bir masterdan so‘ng qayta ochilgan.

**When** tayyorlov_masteri#1 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q14). Tekshiriladigan kod natijasi — Hozirgi mas’ul, jamoa va qaysi tarix endpointi tanlangani muhim. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** T1 · **Avval** job.worker_id T1 · **Keyin** shart bajarilsa job.worker_id T1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map/completed` · `GET /v1/mobile/preparation/cutting/live`

**Talab asosi** · Ochiq qaror Q14. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutlog).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CUTLOG-007

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · NOT_COVERED · [Q14](../open-questions/README.md#q14)

**Given** tayyorlov_masteri#1 ning bichim yozuvlari bor. Tayyorlov sexidagi tarix bir masterdan so‘ng qayta ochilgan.

**When** tayyorlov_masteri#2 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q14). Tekshiriladigan kod natijasi — Hozirgi mas’ul, jamoa va qaysi tarix endpointi tanlangani muhim. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** T2 · **Avval** job.worker_id T1 · **Keyin** shart bajarilsa job.worker_id T1.

**So‘rov** · `GET /v1/mobile/preparation/cutting/work-map/completed` · `GET /v1/mobile/preparation/cutting/live`

**Talab asosi** · Ochiq qaror Q14. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#cutlog).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.
