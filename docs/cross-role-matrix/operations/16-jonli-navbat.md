# Jonli navbat

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Ishchi navbati, qidiruv, oldingi smena va sahifa](../operations/16-jonli-navbat.md#window) | 12 | 3 | 9 | 0 | 0 | 0 | 3 |
| [Jonli ko‘rinish, sessiya va o‘zgargan doira](../operations/16-jonli-navbat.md#live) | 34 | 2 | 25 | 7 | 0 | 0 | 2 |
| [Navbat revisionlarini tiklash](../operations/16-jonli-navbat.md#replay) | 26 | 0 | 11 | 15 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## WINDOW

### Ishchi navbati, qidiruv, oldingi smena va sahifa

**Flutter va state** · [`_startWorkerLive` · live_state.dart:108](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L108) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:339](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L339) · [`_loadProductionMapQueueSnapshot` · mobile_api_admin_queue_state_models_part_02.dart:102](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L102) · [`_workerListSnapshotFromJson` · mobile_api_worker_order_list.dart:203](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L203) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348) · [`adminProductionMapLiveUri` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:454](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L454)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/sequence` · `GET /v1/mobile/admin/production-maps/live`

**Router** · [`production_routes` · production.rs:138](../../../src/http/router/mobile/admin_route_parts/production.rs#L138) · [`production_routes` · production.rs:150](../../../src/http/router/mobile/admin_route_parts/production.rs#L150)

**Ruxsat** · Login va haqiqiy assignment ro‘yxati, Cut va show_all istisnolari. detail uchun orderning ayni apparat bilan bog‘liqligi ham kerak.

**ERP, domen va saqlash** · [`read_detail` · worker_snapshot.rs:260](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L260) · [`read_detail` · worker_snapshot.rs:269](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L269) · [`show_all_worker_apparatus` · app.rs:160](../../../src/app.rs#L160) · [`queue_action_logs_for_orders` · queue_action_logs_for_orders.rs:1](../../../src/db/postgres_production_map_parts/queue_action_logs_for_orders.rs#L1) · [`production_map_sequence` · part_02.rs:33](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L33) · [`new` · worker_queue_window.rs:18](../../../src/http/handlers/admin/production_maps/worker_queue_window.rs#L18) · [`project` · worker_queue_window.rs:104](../../../src/http/handlers/admin/production_maps/worker_queue_window.rs#L104) · [`project` · worker_queue_window.rs:147](../../../src/http/handlers/admin/production_maps/worker_queue_window.rs#L147) · [`cursor_matches` · worker_snapshot.rs:11](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L11) · [`production_map_sequence` · part_02.rs:81](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L81) · [`read_detail` · worker_snapshot.rs:288](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L288) · [`read_detail` · worker_snapshot.rs:309](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L309)

**Yaqin testlar** · [`conditional_read_requires_exact_epoch_revision_and_assignment_scope` · worker_snapshot.rs:332](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L332) · [`worker_list_http_matches_existing_windows_ranks_and_cursors_without_domain_records` · worker_list.rs:131](../../../tests/worker_queue_window/worker_list.rs#L131) · [`worker_list_pins_active_order_and_preserves_free_pick_search_semantics` · worker_list.rs:374](../../../tests/worker_queue_window/worker_list.rs#L374) · [`all_window_keeps_the_workers_complete_history` · worker_queue_window.rs:500](../../../tests/worker_queue_window.rs#L500) · [`test · REST and websocket carry the same search window with limit $limit` · worker_queue_window_api_test.dart:42](../../../../accord_mobile_v2/test/worker_queue_window_api_test.dart#L42) · [`test · a delta from a previous limit cannot mutate the new window` · worker_queue_window_api_test.dart:137](../../../../accord_mobile_v2/test/worker_queue_window_api_test.dart#L137) · [`worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order` · worker_list.rs:259](../../../tests/worker_queue_window/worker_list.rs#L259) · [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315) · [`worker_projection_preserves_route_and_history_but_removes_other_orders` · worker_snapshot.rs:353](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L353)

**Yozma asos** · [`worker-queue-window` · worker-queue-window.md:3](../../../docs/worker-queue-window.md#L3)

**Obyektlar** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-WINDOW-001](../operations/16-jonli-navbat.md#cr-window-001) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-WINDOW-002](../operations/16-jonli-navbat.md#cr-window-002) | A1 → A2 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-WINDOW-003](../operations/16-jonli-navbat.md#cr-window-003) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-WINDOW-004](../operations/16-jonli-navbat.md#cr-window-004) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WINDOW-005](../operations/16-jonli-navbat.md#cr-window-005) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WINDOW-006](../operations/16-jonli-navbat.md#cr-window-006) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WINDOW-007](../operations/16-jonli-navbat.md#cr-window-007) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WINDOW-008](../operations/16-jonli-navbat.md#cr-window-008) | A1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WINDOW-009](../operations/16-jonli-navbat.md#cr-window-009) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WINDOW-010](../operations/16-jonli-navbat.md#cr-window-010) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WINDOW-011](../operations/16-jonli-navbat.md#cr-window-011) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WINDOW-012](../operations/16-jonli-navbat.md#cr-window-012) | G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-WINDOW-001

**aparatchi#1 → aparatchi#2** · P1 · COVERED

**Given** aparatchi#1 nomidan oldingi ish hodisasi mavjud. A1 oldingi smenada asset-010 da Pause qilgan. A2 ga shu Cut biriktirilgan.

**When** aparatchi#2 o‘z profilida order kartasini ochadi.

**Then** 200, faqat bitta map. Tarix labeli saqlanadi. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#window).

Aniq dalil — [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:354](../../../tests/worker_queue_window/worker_list.rs#L354). [Bajarildi · E02](../test-coverage/runs.md).

#### CR-WINDOW-002

**aparatchi#1 → aparatchi#2** · P1 · COVERED

**Given** aparatchi#1 nomidan oldingi ish hodisasi mavjud. A1 tarixi faqat OTHER da. A2 da CUT.

**When** aparatchi#2 o‘z profilida order kartasini ochadi.

**Then** 404. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#window).

Aniq dalil — [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:340](../../../tests/worker_queue_window/worker_list.rs#L340). [Bajarildi · E02](../test-coverage/runs.md).

#### CR-WINDOW-003

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 nomidan oldingi ish hodisasi mavjud. A1 o‘zining OTHER tarixidan CUT kartasiga o‘tmoqchi.

**When** aparatchi#1 o‘z profilida order kartasini ochadi.

**Then** Shaxs mosligi yetarli emas. 404. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#window).

Aniq dalil — [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:347](../../../tests/worker_queue_window/worker_list.rs#L347). [Bajarildi · E02](../test-coverage/runs.md).

#### CR-WINDOW-004

**aparatchi#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 nomidan oldingi ish hodisasi mavjud. Order shu Cut da ishlangan.

**When** rezka_master#1 o‘z profilida order kartasini ochadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Xuddi shu apparat doirasi va tegishli saved history zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#window).

Yaqin test — [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315).

#### CR-WINDOW-005

**rezka_master#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 nomidan oldingi ish hodisasi mavjud. Order shu Cut da ishlangan.

**When** aparatchi#1 o‘z profilida order kartasini ochadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Xuddi shu apparat doirasi va tegishli saved history zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#window).

Yaqin test — [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315).

#### CR-WINDOW-006

**rezka_master#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 nomidan oldingi ish hodisasi mavjud. Order shu Cut da ishlangan.

**When** rezka_master#1 o‘z profilida order kartasini ochadi.

**Then** Xuddi shu apparat doirasi va tegishli saved history zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#window).

Yaqin test — [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315).

#### CR-WINDOW-007

**rezka_master#1 → rezka_master#2** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 nomidan oldingi ish hodisasi mavjud. Order shu Cut da ishlangan.

**When** rezka_master#2 o‘z profilida order kartasini ochadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Xuddi shu apparat doirasi va tegishli saved history zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#window).

Yaqin test — [`worker_detail_history_fallback_requires_persisted_assigned_apparatus_history` · worker_list.rs:315](../../../tests/worker_queue_window/worker_list.rs#L315).

#### CR-WINDOW-008

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 nomidan oldingi ish hodisasi mavjud. Yengil ro‘yxat, qidiruv, tartib va cursor.

**When** aparatchi#1 qidiruv bilan navbat sahifasini yangilaydi.

**Then** Og‘ir maplar yuklanmasdan ham tartib saqlanadi. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#window).

Yaqin test — [`worker_list_http_matches_existing_windows_ranks_and_cursors_without_domain_records` · worker_list.rs:131](../../../tests/worker_queue_window/worker_list.rs#L131).

#### CR-WINDOW-009

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 nomidan oldingi ish hodisasi mavjud. Rahbar tarkib, reja yoki joyni o‘zgartirdi.

**When** aparatchi#1 navbatdagi sahifani yangilaydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Avvalgi cursor va yangi scope mos bo‘lmasa kanonik snapshot zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#window).

Yaqin test — [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-WINDOW-010

**brigader#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 nomidan oldingi ish hodisasi mavjud. Rahbar tarkib, reja yoki joyni o‘zgartirdi.

**When** aparatchi#1 navbatdagi sahifani yangilaydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Avvalgi cursor va yangi scope mos bo‘lmasa kanonik snapshot zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#window).

Yaqin test — [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-WINDOW-011

**admin#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 nomidan oldingi ish hodisasi mavjud. Rahbar tarkib, reja yoki joyni o‘zgartirdi.

**When** rezka_master#1 navbatdagi sahifani yangilaydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Avvalgi cursor va yangi scope mos bo‘lmasa kanonik snapshot zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#window).

Yaqin test — [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-WINDOW-012

**brigader#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 nomidan oldingi ish hodisasi mavjud. Rahbar tarkib, reja yoki joyni o‘zgartirdi.

**When** rezka_master#1 navbatdagi sahifani yangilaydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Avvalgi cursor va yangi scope mos bo‘lmasa kanonik snapshot zarur. Shu apparatga biriktirish va undagi order tarixi o‘qishga asos bo‘lishi mumkin. queue ownership o‘zgarmaydi. Tarixiy label joriy faol navbat qatori yoki Start vakolatini bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#window).

Yaqin test — [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).


## LIVE

### Jonli ko‘rinish, sessiya va o‘zgargan doira

**Flutter va state** · [`allows` · route_access.dart:25](../../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L25) · [`_activeWarehouse` · preparation_cutting_work_screen.dart:67](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L67) · [`initState` · preparation_cutting_work_screen.dart:93](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L93) · [`PreparationCuttingLive` · preparation_cutting_live.dart:14](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_live.dart#L14) · [`preparationCuttingLive` · mobile_api_preparation_cutting.dart:62](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L62) · [`fail` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L32) · [`connectPrivateLive` · mobile_api_private_live.dart:64](../../../../accord_mobile_v2/lib/src/core/api/mobile_api_private_live.dart#L64) · [`connectPrivateLive` · mobile_api_private_live.dart:88](../../../../accord_mobile_v2/lib/src/core/api/mobile_api_private_live.dart#L88) · [`_startWorkerLive` · live_state.dart:108](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L108) · [`MobileApiPrivateLive` · mobile_api_private_live.dart:13](../../../../accord_mobile_v2/lib/src/core/api/mobile_api_private_live.dart#L13) · [`connectPrivateLive` · mobile_api_private_live.dart:85](../../../../accord_mobile_v2/lib/src/core/api/mobile_api_private_live.dart#L85) · [`adminProductionMapLiveUri` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:423](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L423) · [`_apply` · worker_queue_warm_store.dart:309](../../../../accord_mobile_v2/lib/src/core/production/worker_queue_warm_store.dart#L309) · [`adminProductionMapLiveUri` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:454](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L454) · [`supplyTaskLive` · mobile_api_supply_tasks.dart:500](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_supply_tasks.dart#L500) · [`preparationCuttingLive` · mobile_api_preparation_cutting.dart:66](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_cutting.dart#L66) · [`preparationOrdersLive` · mobile_api_preparation_orders.dart:535](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L535) · [`preparationFormulaLibraryLive` · mobile_api_preparation.dart:501](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L501) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live` · `GET /v1/mobile/production-tasks/live` · `GET /v1/mobile/preparation/cutting/live` · `GET /v1/mobile/preparation/orders/live` · `GET /v1/mobile/preparation/formulas/live` · `GET /v1/mobile/admin/production-maps/sequence`

**Router** · [`routes` · mobile.rs:16](../../../src/http/router/mobile.rs#L16) · [`production_routes` · production.rs:150](../../../src/http/router/mobile/admin_route_parts/production.rs#L150) · [`routes` · core.rs:18](../../../src/http/router/mobile/core.rs#L18) · [`routes` · core.rs:94](../../../src/http/router/mobile/core.rs#L94) · [`routes` · core.rs:101](../../../src/http/router/mobile/core.rs#L101) · [`routes` · core.rs:105](../../../src/http/router/mobile/core.rs#L105) · [`production_routes` · production.rs:138](../../../src/http/router/mobile/admin_route_parts/production.rs#L138)

**Ruxsat** · Avval live-ticket POST va aniq GET yo‘li, yangilanganda sessiya va obuna scope si. Har kanalda o‘z vakolati, jamoa va assignment.

**ERP, domen va saqlash** · [`routes` · mobile.rs:16](../../../src/http/router/mobile.rs#L16) · [`authenticate` · live_auth.rs:109](../../../src/http/router/mobile/live_auth.rs#L109) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`allows_preparation_cutting` · brigader.rs:54](../../../src/http/router/mobile/brigader.rs#L54) · [`cutting_team` · cutting_work.rs:157](../../../src/http/handlers/preparation/cutting_work.rs#L157) · [`queue_events_replay` · maps.rs:146](../../../src/db/postgres_production_map_parts/maps.rs#L146) · [`protect` · live_auth.rs:26](../../../src/http/router/mobile/live_auth.rs#L26) · [`issue` · live_auth.rs:90](../../../src/http/router/mobile/live_auth.rs#L90) · [`authenticate` · live_auth.rs:105](../../../src/http/router/mobile/live_auth.rs#L105) · [`production_map_live` · completion.rs:22](../../../src/http/handlers/admin/production_maps/completion.rs#L22) · [`cutting_live` · cutting_work.rs:167](../../../src/http/handlers/preparation/cutting_work.rs#L167) · [`formula_library_live` · formula_library.rs:33](../../../src/http/handlers/preparation/formula_library.rs#L33) · [`order_list_live` · read_list.rs:471](../../../src/http/handlers/preparation/orders_parts/read_list.rs#L471) · [`read_view_consistent` · live_delta.rs:64](../../../src/http/handlers/admin/production_maps/live_delta.rs#L64) · [`delivery` · delivery.rs:117](../../../src/http/handlers/admin/production_maps/live_delta_parts/delivery.rs#L117) · [`socket` · sockets.rs:71](../../../src/http/handlers/admin/production_maps/page_live_parts/sockets.rs#L71) · [`routes` · mobile.rs:27](../../../src/http/router/mobile.rs#L27) · [`enforce_scope` · brigader.rs:43](../../../src/http/router/mobile/brigader.rs#L43)

**Yaqin testlar** · [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31) · [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`private_live_streams_enforce_the_same_scope_for_headers_and_path_tickets` · sales_permissions.rs:301](../../../src/http/admin_route_tests/sales_permissions.rs#L301) · [`test · each connect to $route uses a fresh ticket and preserves all filters` · private_live_ticket_test.dart:42](../../../../accord_mobile_v2/test/private_live_ticket_test.dart#L42) · [`test · upgrade 401 gets one fresh ticket (denied again = $deniedAgain)` · private_live_ticket_test.dart:72](../../../../accord_mobile_v2/test/private_live_ticket_test.dart#L72) · [`test · a changed account is not logged out by an older ticket request` · private_live_ticket_test.dart:118](../../../../accord_mobile_v2/test/private_live_ticket_test.dart#L118) · [`live_noop_is_silent_but_next_material_delta_rebases_over_proven_steps` · live_delta_tests.rs:116](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L116) · [`scope_change_and_oversized_delta_require_canonical_resync` · live_delta_tests.rs:175](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L175) · [`oversized_patches_require_resync_and_cached_variants_are_bounded` · page_live_tests.rs:71](../../../src/http/handlers/admin/production_maps/page_live_tests.rs#L71) · [`test · a real delta gap causes one canonical reconciliation` · worker_queue_warm_store_test.dart:267](../../../../accord_mobile_v2/test/worker_queue_warm_store_test.dart#L267) · [`test · permission loss clears rows and prevents socket reconnect` · worker_queue_warm_store_test.dart:412](../../../../accord_mobile_v2/test/worker_queue_warm_store_test.dart#L412) · [`test · persisted rows beat an unfinished warm read and cannot be overwritten by it` · worker_queue_warm_page_test.dart:153](../../../../accord_mobile_v2/test/worker_queue_warm_page_test.dart#L153)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-LIVE-001](../operations/16-jonli-navbat.md#cr-live-001) | T1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-002](../operations/16-jonli-navbat.md#cr-live-002) | I1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LIVE-003](../operations/16-jonli-navbat.md#cr-live-003) | I1 → I2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LIVE-004](../operations/16-jonli-navbat.md#cr-live-004) | I1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-005](../operations/16-jonli-navbat.md#cr-live-005) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-006](../operations/16-jonli-navbat.md#cr-live-006) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-007](../operations/16-jonli-navbat.md#cr-live-007) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-LIVE-008](../operations/16-jonli-navbat.md#cr-live-008) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-LIVE-009](../operations/16-jonli-navbat.md#cr-live-009) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-010](../operations/16-jonli-navbat.md#cr-live-010) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-011](../operations/16-jonli-navbat.md#cr-live-011) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-012](../operations/16-jonli-navbat.md#cr-live-012) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-013](../operations/16-jonli-navbat.md#cr-live-013) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-014](../operations/16-jonli-navbat.md#cr-live-014) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-015](../operations/16-jonli-navbat.md#cr-live-015) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-016](../operations/16-jonli-navbat.md#cr-live-016) | G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-017](../operations/16-jonli-navbat.md#cr-live-017) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-018](../operations/16-jonli-navbat.md#cr-live-018) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-019](../operations/16-jonli-navbat.md#cr-live-019) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-020](../operations/16-jonli-navbat.md#cr-live-020) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-021](../operations/16-jonli-navbat.md#cr-live-021) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-022](../operations/16-jonli-navbat.md#cr-live-022) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-023](../operations/16-jonli-navbat.md#cr-live-023) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-024](../operations/16-jonli-navbat.md#cr-live-024) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-025](../operations/16-jonli-navbat.md#cr-live-025) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-026](../operations/16-jonli-navbat.md#cr-live-026) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-027](../operations/16-jonli-navbat.md#cr-live-027) | P1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-028](../operations/16-jonli-navbat.md#cr-live-028) | Q1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-029](../operations/16-jonli-navbat.md#cr-live-029) | A1 → G1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LIVE-030](../operations/16-jonli-navbat.md#cr-live-030) | A1 → R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LIVE-031](../operations/16-jonli-navbat.md#cr-live-031) | A1 → D1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LIVE-032](../operations/16-jonli-navbat.md#cr-live-032) | P1 → D1 → P1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LIVE-033](../operations/16-jonli-navbat.md#cr-live-033) | D1 → S1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LIVE-034](../operations/16-jonli-navbat.md#cr-live-034) | R1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-LIVE-001

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · PARTIALLY_COVERED · [F8](../inconsistencies/README.md#f8) · [Q36](../open-questions/README.md#q36)

**Given** tayyorlov_masteri#1 navbat, jamoa yoki manba holatini o‘zgartirgan. T1 ishchi jamoasida navbatni o‘zgartirdi. I1 worker queue oynasi jonli xaritaga obuna bo‘ladi.

**When** tayyorlov_ishchisi#1 preparation/cutting/live uchun live-ticket so‘raydi.

**Then** Biznes qarori ochiq (Q36). Tekshiriladigan kod natijasi — I uchun auth/live-ticket 403. cutting_live handleri I ni tushunadi, lekin V2 bu nuqtaga ticket bilan yetib bormaydi. Oddiy _read qayta ishlashi mumkin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/preparation/cutting/live`

**Talab asosi** · Ochiq qaror Q36. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31) · [`preparation_worker_can_read_their_apparatus` · brigader.rs:173](../../../src/http/router/mobile/brigader.rs#L173).

#### CR-LIVE-002

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [F8](../inconsistencies/README.md#f8) · [Q36](../open-questions/README.md#q36)

**Given** tayyorlov_ishchisi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. I1 bichim ishini o‘zgartirgan. Xuddi shu jamoadagi boshqa yoki ayni login.

**When** tayyorlov_ishchisi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q36). Tekshiriladigan kod natijasi — V2 ticket talab qiladi. HTTP queue ni yangilash bilan jonli ulanishni alohida kuzatish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/preparation/cutting/live`

**Talab asosi** · Ochiq qaror Q36. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31) · [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LIVE-003

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P0 · NOT_COVERED · [F8](../inconsistencies/README.md#f8) · [Q36](../open-questions/README.md#q36)

**Given** tayyorlov_ishchisi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. I1 bichim ishini o‘zgartirgan. Xuddi shu jamoadagi boshqa yoki ayni login.

**When** tayyorlov_ishchisi#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q36). Tekshiriladigan kod natijasi — V2 ticket talab qiladi. HTTP queue ni yangilash bilan jonli ulanishni alohida kuzatish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/preparation/cutting/live`

**Talab asosi** · Ochiq qaror Q36. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31) · [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LIVE-004

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** tayyorlov_ishchisi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. T joriy master va jamoa uchun ruxsatli bo‘lishi zarur.

**When** tayyorlov_masteri#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — A’zolik o‘zgarsa connection scope qayta tekshiriladi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/preparation/cutting/live` · `GET /v1/mobile/preparation/orders/live` · `GET /v1/mobile/preparation/formulas/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31).

#### CR-LIVE-005

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 navbat, jamoa yoki manba holatini o‘zgartirgan. T joriy master va jamoa uchun ruxsatli bo‘lishi zarur.

**When** tayyorlov_masteri#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** A’zolik o‘zgarsa connection scope qayta tekshiriladi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/preparation/cutting/live` · `GET /v1/mobile/preparation/orders/live` · `GET /v1/mobile/preparation/formulas/live`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31).

#### CR-LIVE-006

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** tayyorlov_masteri#1 navbat, jamoa yoki manba holatini o‘zgartirgan. T joriy master va jamoa uchun ruxsatli bo‘lishi zarur.

**When** tayyorlov_masteri#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — A’zolik o‘zgarsa connection scope qayta tekshiriladi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/preparation/cutting/live` · `GET /v1/mobile/preparation/orders/live` · `GET /v1/mobile/preparation/formulas/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31).

#### CR-LIVE-007

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Bir revision ichida A profiliga Cut, keyin laminatsiya, so‘ng Cut qayta biriktirildi.

**When** aparatchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** B ning private orderlari va eski replay yo‘q, boshqa scope resync talab qiladi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#live).

Aniq dalil — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:99](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L99). [Bajarildi · E18](../test-coverage/runs.md).

#### CR-LIVE-008

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Assignment olib tashlangan.

**When** aparatchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** refresh_feed endi ma’lumot bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#live).

Aniq dalil — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:110](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L110). [Bajarildi · E18](../test-coverage/runs.md).

#### CR-LIVE-009

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** aparatchi#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-010

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** rezka_master#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-011

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** aparatchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-012

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** rezka_master#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-013

**admin#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** aparatchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-014

**admin#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** rezka_master#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-015

**brigader#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** aparatchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-016

**brigader#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** rezka_master#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-017

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-018

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-019

**rezka_master#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-020

**rezka_master#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-021

**admin#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-022

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-023

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-024

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** admin#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-025

**brigader#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-026

**brigader#1 → brigader#2** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** brigader#2 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-027

**material_taminotchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** material_taminotchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** qolipchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/production-tasks/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-028

**qolipchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** qolipchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Tegishli ishlab chiqarish yoki task feedi.

**When** material_taminotchi#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa foydalanuvchi uchun chiqarilgan scope yoki ticket qayta ishlatilmaydi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/production-tasks/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19) · [`worker_list_live_state_and_graph_label_deltas_are_small_scoped_and_replayable` · worker_list.rs:205](../../../tests/worker_queue_window/worker_list.rs#L205).

#### CR-LIVE-029

**aparatchi#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Orada oxirgi kerakli biriktirish olib tashlangan.

**When** aparatchi#1 eski scope bilan keyingi o‘zgarishni olishga urinadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:110](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L110). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LIVE-030

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Orada oxirgi kerakli biriktirish olib tashlangan.

**When** aparatchi#1 eski scope bilan keyingi o‘zgarishni olishga urinadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:110](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L110). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LIVE-031

**aparatchi#1 → admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Orada oxirgi kerakli biriktirish olib tashlangan.

**When** aparatchi#1 eski scope bilan keyingi o‘zgarishni olishga urinadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:110](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L110). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LIVE-032

**material_taminotchi#1 → admin#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q53](../open-questions/README.md#q53)

**Given** material_taminotchi#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Orada oxirgi kerakli biriktirish olib tashlangan.

**When** material_taminotchi#1 eski scope bilan keyingi o‘zgarishni olishga urinadi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Eski obuna yoki cursor orqali avvalgi ma’lumot chiqmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/production-tasks/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:110](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L110). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LIVE-033

**admin#1 → sales_manager#1** · P0 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 navbat, jamoa yoki manba holatini o‘zgartirgan. Ishlab chiqarishdagi orderni o‘qish uchun tegishli savdo sessiyasi.

**When** sales_manager#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Faqat ruxsatli aniq yo‘l. Ticketni boshqa private streamga olib o‘tish mumkin emas. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`private_live_streams_enforce_the_same_scope_for_headers_and_path_tickets` · sales_permissions.rs:301](../../../src/http/admin_route_tests/sales_permissions.rs#L301).

#### CR-LIVE-034

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 navbat, jamoa yoki manba holatini o‘zgartirgan. R uchun faol Cut va shu qurilmadagi o‘z sessiyasi.

**When** rezka_master#1 o‘z sessiyasida kanal orqali yangilanishni oladi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — auth va production-maps/live yo‘llari alohida ochiq. Faqat o‘z scope bo‘yicha yangilanish kutiladi. Scope mos bo‘lsa snapshot yoki keyingi delta. Uzilish, o‘zgargan scope yoki juda katta delta qayta yuklanadi. Kanal domenni o‘zgartirmaydi. Oxirgi rev bilan detailni qayta o‘qish. Eski profil yozuvlarini yangi profilga aralashtirmaslik.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/auth/live-ticket` · `GET /v1/mobile/admin/production-maps/live`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#live).

Yaqin test — [`test · cutting socket applies the shared Admin sequence edit and row deltas` · preparation_work_map_screen_test.dart:31](../../../../accord_mobile_v2/test/preparation_work_map_screen_test.dart#L31) · [`same_revision_assignment_roundtrip_cannot_reuse_or_replay_other_scope` · live_delta_tests.rs:19](../../../src/http/handlers/admin/production_maps/live_delta_tests.rs#L19). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## REPLAY

### Navbat revisionlarini tiklash

**Flutter va state** · [`_recoverLiveDeltaGap` · live_state.dart:758](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L758) · [`adminProductionMapReplay` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:635](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L635) · [`adminProductionMapReplay` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:642](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L642)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/replay`

**Router** · [`production_routes` · production.rs:142](../../../src/http/router/mobile/admin_route_parts/production.rs#L142)

**Ruxsat** · Admin, map.read/manage, queue.read, raw.assign, qolip.manage yoki preparation.access. R va I router chegarasi alohida.

**ERP, domen va saqlash** · [`production_map_replay` · part_02.rs:370](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L370) · [`allows` · rezka_master.rs:87](../../../src/http/router/mobile/rezka_master.rs#L87) · [`production_map_replay` · part_02.rs:361](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L361) · [`queue_events_replay` · resolve_canonical_apparatus.rs:297](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L297) · [`queue_events_replay` · maps.rs:146](../../../src/db/postgres_production_map_parts/maps.rs#L146)

**Yaqin testlar** · [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · profil, scope, revision, qayta yuklash va serverdagi asosiy yozuv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REPLAY-001](../operations/16-jonli-navbat.md#cr-replay-001) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-002](../operations/16-jonli-navbat.md#cr-replay-002) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-003](../operations/16-jonli-navbat.md#cr-replay-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-004](../operations/16-jonli-navbat.md#cr-replay-004) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-005](../operations/16-jonli-navbat.md#cr-replay-005) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-006](../operations/16-jonli-navbat.md#cr-replay-006) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-007](../operations/16-jonli-navbat.md#cr-replay-007) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-008](../operations/16-jonli-navbat.md#cr-replay-008) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-009](../operations/16-jonli-navbat.md#cr-replay-009) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-010](../operations/16-jonli-navbat.md#cr-replay-010) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-011](../operations/16-jonli-navbat.md#cr-replay-011) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REPLAY-012](../operations/16-jonli-navbat.md#cr-replay-012) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-013](../operations/16-jonli-navbat.md#cr-replay-013) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-014](../operations/16-jonli-navbat.md#cr-replay-014) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-015](../operations/16-jonli-navbat.md#cr-replay-015) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-016](../operations/16-jonli-navbat.md#cr-replay-016) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-017](../operations/16-jonli-navbat.md#cr-replay-017) | A1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-018](../operations/16-jonli-navbat.md#cr-replay-018) | A1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-019](../operations/16-jonli-navbat.md#cr-replay-019) | A1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-020](../operations/16-jonli-navbat.md#cr-replay-020) | A1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-021](../operations/16-jonli-navbat.md#cr-replay-021) | D1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-022](../operations/16-jonli-navbat.md#cr-replay-022) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-023](../operations/16-jonli-navbat.md#cr-replay-023) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-024](../operations/16-jonli-navbat.md#cr-replay-024) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-025](../operations/16-jonli-navbat.md#cr-replay-025) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REPLAY-026](../operations/16-jonli-navbat.md#cr-replay-026) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-REPLAY-001

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-002

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#2 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-003

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-004

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-005

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-006

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** brigader#2 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-007

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-008

**aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** aparatchi#2 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-009

**aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-010

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-011

**rezka_master#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q53](../open-questions/README.md#q53)

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Qonuniy oraliq va tegishli capability.

**When** admin#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Rev raqamini actor ownership bilan adashtirmaslik. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126).

#### CR-REPLAY-012

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R o‘z Cut uchun to‘g‘ridan-to‘g‘ri GET replay yuboradi.

**When** rezka_master#1 from_rev va to_rev bilan replay so‘raydi.

**Then** R live/sequence ruxsatli, replay yo‘li ro‘yxatda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-013

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R o‘z Cut uchun to‘g‘ridan-to‘g‘ri GET replay yuboradi.

**When** rezka_master#1 from_rev va to_rev bilan replay so‘raydi.

**Then** R live/sequence ruxsatli, replay yo‘li ro‘yxatda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-014

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R o‘z Cut uchun to‘g‘ridan-to‘g‘ri GET replay yuboradi.

**When** rezka_master#2 from_rev va to_rev bilan replay so‘raydi.

**Then** R live/sequence ruxsatli, replay yo‘li ro‘yxatda yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-015

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** aparatchi#2 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q31. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-016

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED · [Q31](../open-questions/README.md#q31)

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q31. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-017

**aparatchi#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** material_taminotchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q31. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-018

**aparatchi#1 → qolipchi#1** · P1 · NOT_COVERED · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** qolipchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q31. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-019

**aparatchi#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q31](../open-questions/README.md#q31)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. So‘ralgan apparat actorning shaxsiy assignmentida yo‘q. GET uchun mos capability bor.

**When** tayyorlov_masteri#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — Handlerda shaxsiy assignment filtri topilmadi. SQL canonical apparat va rev bilan ishlaydi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q31. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-020

**aparatchi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q53](../open-questions/README.md#q53)

**Given** aparatchi#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. to_rev kichik yoki canonical bo‘lmagan apparat.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-021

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. to_rev kichik yoki canonical bo‘lmagan apparat.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-022

**admin#1 → aparatchi#1** · P1 · NOT_COVERED · [Q53](../open-questions/README.md#q53)

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Aga tegishli scope, uzilishning oldingi va yangi revisioni mavjud.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa profil tokeni olinmaydi. Replay oynasidan chiqilsa snapshot kerak. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-023

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q53](../open-questions/README.md#q53)

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Aga tegishli scope, uzilishning oldingi va yangi revisioni mavjud.

**When** aparatchi#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q53). Tekshiriladigan kod natijasi — Boshqa profil tokeni olinmaydi. Replay oynasidan chiqilsa snapshot kerak. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q53. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-024

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R navbati eskirgan.

**When** rezka_master#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Masterga replay ochilmagan. O‘z navbatini GET orqali tiklash mumkin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-025

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** brigader#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. R navbati eskirgan.

**When** rezka_master#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Masterga replay ochilmagan. O‘z navbatini GET orqali tiklash mumkin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REPLAY-026

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q31](../open-questions/README.md#q31)

**Given** rezka_master#1 ishlagan apparatda oldinroq queue hodisalari saqlangan. Master Cut navbatini o‘zgartirgan.

**When** brigader#1 from_rev va to_rev bilan replay so‘raydi.

**Then** Biznes qarori ochiq (Q31). Tekshiriladigan kod natijasi — G ning ushbu endpointga alohida ruxsati va eski scope qayta tekshiriladi. Canonical ID bo‘yicha revisionlar tartibida 200 tagacha ops. Bu hodisani qayta ijro etmaydi. V2 bazaviy versiyasi mos kelmasa to‘liq view bilan tiklaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/replay`

**Talab asosi** · Ochiq qaror Q31. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#replay).

Yaqin test — [`test · parses delta with canonical_apparatus_id fallback from replay API` · admin_production_map_live_delta_test.dart:40](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L40) · [`test · clamped move preserves active order at head and matches server sequence` · admin_production_map_live_delta_test.dart:126](../../../../accord_mobile_v2/test/admin_production_map_live_delta_test.dart#L126). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.
