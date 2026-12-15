# Material topshirish

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Ta’minot va qolip vazifalarini ajratish](../operations/08-material-topshirish.md#tasks) | 11 | 2 | 9 | 0 | 0 | 0 | 2 |
| [Apparatdan yordam so‘rash va qayta yuborish](../operations/08-material-topshirish.md#alert) | 10 | 3 | 6 | 1 | 0 | 0 | 3 |
| [Rulonni order va apparatga bog‘lash](../operations/08-material-topshirish.md#link) | 40 | 4 | 32 | 4 | 0 | 0 | 4 |
| [Bog‘lanishni yechish va materialni bo‘shatish](../operations/08-material-topshirish.md#unlink) | 33 | 0 | 2 | 31 | 0 | 0 | 0 |
| [Apparatga fizik yetkazishni qayd etish](../operations/08-material-topshirish.md#delivery) | 16 | 2 | 8 | 6 | 0 | 0 | 2 |
| [Start skani va ish davomida qo‘shimcha material](../operations/08-material-topshirish.md#intake) | 26 | 7 | 8 | 11 | 0 | 0 | 7 |
| [Ishchi so‘rovi, ta’minotchi yoki rahbar qarori](../operations/08-material-topshirish.md#request) | 22 | 5 | 9 | 8 | 0 | 0 | 1 |
| [Ishchining mustaqil material tanlashi](../operations/08-material-topshirish.md#selfuse) | 14 | 1 | 7 | 6 | 0 | 0 | 0 |
| [Qatlam ruloni, hisoblagich va smena](../operations/08-material-topshirish.md#layer) | 14 | 3 | 8 | 3 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## TASKS

### Ta’minot va qolip vazifalarini ajratish

**Flutter va state** · [`_add` · qolip_tasks.dart:253](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/qolip_tasks.dart#L253) · [`supplyTaskWindow` · mobile_api_supply_tasks.dart:445](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_supply_tasks.dart#L445) · [`read` · supply_tasks_warm_store.dart:102](../../../../accord_mobile_v2/lib/src/core/production/supply_tasks_warm_store.dart#L102) · [`supplyTaskWindow` · mobile_api_supply_tasks.dart:461](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_supply_tasks.dart#L461) · [`supplyTaskLive` · mobile_api_supply_tasks.dart:500](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_supply_tasks.dart#L500)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/production-tasks/window` · `GET /v1/mobile/production-tasks/live`

**Router** · [`routes` · core.rs:17](../../../src/http/router/mobile/core.rs#L17) · [`routes` · core.rs:18](../../../src/http/router/mobile/core.rs#L18)

**Ruxsat** · P faqat material va raw_material.assign, Q faqat qolip va qolip.manage. Akkaunt faol, guruh yoki ombor scope.

**ERP, domen va saqlash** · [`read_scope` · supply_tasks.rs:141](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L141) · [`normalized` · supply_tasks.rs:41](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L41) · [`task_capability` · supply_tasks.rs:133](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L133) · [`read_scope` · supply_tasks.rs:185](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L185) · [`read_window` · supply_tasks.rs:288](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L288) · [`read_window` · supply_tasks.rs:327](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L327) · [`socket_loop` · production_tasks_live.rs:77](../../../src/http/handlers/admin/production_maps/supply_tasks_parts/production_tasks_live.rs#L77) · [`maps` · maps.rs:2](../../../src/db/postgres_production_map_parts/maps.rs#L2) · [`apparatus_queue_states` · maps.rs:313](../../../src/db/postgres_production_map_parts/maps.rs#L313)

**Yaqin testlar** · [`supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search` · supply_tasks.rs:167](../../../src/http/admin_route_tests/supply_tasks.rs#L167) · [`supply_tasks_auth_rejects_wrong_role_kind_bad_limits_and_empty_scope_leaks` · supply_tasks.rs:225](../../../src/http/admin_route_tests/supply_tasks.rs#L225) · [`supply_tasks_qolip_readiness_is_warehouse_scoped_and_failures_are_not_ready` · supply_tasks.rs:290](../../../src/http/admin_route_tests/supply_tasks.rs#L290) · [`supply_tasks_stale_selection_falls_back_and_qolip_picker_excludes_other_machines` · supply_tasks.rs:323](../../../src/http/admin_route_tests/supply_tasks.rs#L323) · [`supply_tasks_live_sends_readiness_delta_without_queue_or_global_payload_changes` · supply_tasks.rs:463](../../../src/http/admin_route_tests/supply_tasks.rs#L463) · [`test · compact tasks preserve first N before missing and search filters` · supply_tasks_widget_test.dart:347](../../../../accord_mobile_v2/test/supply_tasks_widget_test.dart#L347) · [`test · compact tasks clear rows after live permission rejection` · supply_tasks_widget_test.dart:629](../../../../accord_mobile_v2/test/supply_tasks_widget_test.dart#L629)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TASKS-001](../operations/08-material-topshirish.md#cr-tasks-001) | P1 → Q1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TASKS-002](../operations/08-material-topshirish.md#cr-tasks-002) | Q1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TASKS-003](../operations/08-material-topshirish.md#cr-tasks-003) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TASKS-004](../operations/08-material-topshirish.md#cr-tasks-004) | D1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TASKS-005](../operations/08-material-topshirish.md#cr-tasks-005) | G1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TASKS-006](../operations/08-material-topshirish.md#cr-tasks-006) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TASKS-007](../operations/08-material-topshirish.md#cr-tasks-007) | P1 → P1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TASKS-008](../operations/08-material-topshirish.md#cr-tasks-008) | Q1 → Q1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TASKS-009](../operations/08-material-topshirish.md#cr-tasks-009) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TASKS-010](../operations/08-material-topshirish.md#cr-tasks-010) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TASKS-011](../operations/08-material-topshirish.md#cr-tasks-011) | P1 → P2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-TASKS-001

**material_taminotchi#1 → qolipchi#1** · P1 · COVERED

**Given** material_taminotchi#1 xarita yoki ta’minot kesimini ochgan. Birinchi rolga tegishli kind ikkinchi profil bilan qayta so‘ralgan.

**When** qolipchi#1 vazifalar oynasini oladi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#tasks).

Aniq dalil — [`supply_tasks_auth_rejects_wrong_role_kind_bad_limits_and_empty_scope_leaks` · supply_tasks.rs:225](../../../src/http/admin_route_tests/supply_tasks.rs#L225). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-TASKS-002

**qolipchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** qolipchi#1 xarita yoki ta’minot kesimini ochgan. Birinchi rolga tegishli kind ikkinchi profil bilan qayta so‘ralgan.

**When** material_taminotchi#1 vazifalar oynasini oladi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#tasks).

Aniq dalil — [`supply_tasks_auth_rejects_wrong_role_kind_bad_limits_and_empty_scope_leaks` · supply_tasks.rs:225](../../../src/http/admin_route_tests/supply_tasks.rs#L225). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-TASKS-003

**brigader#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 xarita yoki ta’minot kesimini ochgan. Order joriy navbatda.

**When** material_taminotchi#1 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — P guruhi va Q omborlari alohida. Q faqat tooling bilan Print. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tasks).

Yaqin test — [`supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search` · supply_tasks.rs:167](../../../src/http/admin_route_tests/supply_tasks.rs#L167).

#### CR-TASKS-004

**admin#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** admin#1 xarita yoki ta’minot kesimini ochgan. Order joriy navbatda.

**When** material_taminotchi#1 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — P guruhi va Q omborlari alohida. Q faqat tooling bilan Print. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tasks).

Yaqin test — [`supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search` · supply_tasks.rs:167](../../../src/http/admin_route_tests/supply_tasks.rs#L167).

#### CR-TASKS-005

**brigader#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 xarita yoki ta’minot kesimini ochgan. Order joriy navbatda.

**When** qolipchi#1 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — P guruhi va Q omborlari alohida. Q faqat tooling bilan Print. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tasks).

Yaqin test — [`supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search` · supply_tasks.rs:167](../../../src/http/admin_route_tests/supply_tasks.rs#L167).

#### CR-TASKS-006

**admin#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** admin#1 xarita yoki ta’minot kesimini ochgan. Order joriy navbatda.

**When** qolipchi#1 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — P guruhi va Q omborlari alohida. Q faqat tooling bilan Print. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tasks).

Yaqin test — [`supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search` · supply_tasks.rs:167](../../../src/http/admin_route_tests/supply_tasks.rs#L167).

#### CR-TASKS-007

**material_taminotchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 xarita yoki ta’minot kesimini ochgan. Amaldagi scope, tegishli kind.

**When** material_taminotchi#1 vazifalar oynasini oladi.

**Then** O‘z profilining oynasi. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#tasks).

Yaqin test — [`supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search` · supply_tasks.rs:167](../../../src/http/admin_route_tests/supply_tasks.rs#L167).

#### CR-TASKS-008

**qolipchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 xarita yoki ta’minot kesimini ochgan. Amaldagi scope, tegishli kind.

**When** qolipchi#1 vazifalar oynasini oladi.

**Then** O‘z profilining oynasi. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#tasks).

Yaqin test — [`supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search` · supply_tasks.rs:167](../../../src/http/admin_route_tests/supply_tasks.rs#L167).

#### CR-TASKS-009

**material_taminotchi#1 → material_taminotchi#2** · P1 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 xarita yoki ta’minot kesimini ochgan. Profil almashgan, scope boshqacha.

**When** material_taminotchi#2 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Eski actor cache i qaytmasin. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tasks).

Yaqin test — [`supply_tasks_cache_is_scoped_by_actor_and_assignments_and_does_not_repeat_task_queries` · supply_tasks.rs:271](../../../src/http/admin_route_tests/supply_tasks.rs#L271).

#### CR-TASKS-010

**qolipchi#1 → qolipchi#2** · P1 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** qolipchi#1 xarita yoki ta’minot kesimini ochgan. Profil almashgan, scope boshqacha.

**When** qolipchi#2 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Eski actor cache i qaytmasin. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tasks).

Yaqin test — [`supply_tasks_cache_is_scoped_by_actor_and_assignments_and_does_not_repeat_task_queries` · supply_tasks.rs:271](../../../src/http/admin_route_tests/supply_tasks.rs#L271).

#### CR-TASKS-011

**material_taminotchi#1 → material_taminotchi#2** · P1 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 xarita yoki ta’minot kesimini ochgan. P2 da guruh yo‘q.

**When** material_taminotchi#2 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bo‘sh material kesimi. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/production-tasks/window`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#tasks).

Yaqin test — [`supply_tasks_auth_rejects_wrong_role_kind_bad_limits_and_empty_scope_leaks` · supply_tasks.rs:263](../../../src/http/admin_route_tests/supply_tasks.rs#L263).


## ALERT

### Apparatdan yordam so‘rash va qayta yuborish

**Flutter va state** · [`build` · start_card.dart:314](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/start_card.dart#L314) · [`build` · start_card.dart:692](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/start_card.dart#L692) · [`build` · start_card.dart:841](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/start_card.dart#L841) · [`sendOrderAlert` · mobile_api_order_alert.dart:6](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_alert.dart#L6) · [`_send` · order_alert_button.dart:52](../../../../accord_mobile_v2/lib/src/features/aparatchi/presentation/widgets/order_alert_button.dart#L52) · [`sendOrderAlert` · mobile_api_order_alert.dart:21](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_alert.dart#L21)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/order-alert`

**Router** · [`production_routes` · production.rs:17](../../../src/http/router/mobile/admin_route_parts/production.rs#L17)

**Ruxsat** · A/R operator va queue.manage, uskuna berilgan, map da shu tugun, faol adresat va request_id.

**ERP, domen va saqlash** · [`allows` · rezka_master.rs:121](../../../src/http/router/mobile/rezka_master.rs#L121) · [`production_map_order_alert` · order_alerts.rs:70](../../../src/http/handlers/admin/production_maps/order_alerts.rs#L70) · [`production_map_order_alert` · order_alerts.rs:118](../../../src/http/handlers/admin/production_maps/order_alerts.rs#L118) · [`production_map_order_alert` · order_alerts.rs:158](../../../src/http/handlers/admin/production_maps/order_alerts.rs#L158) · [`alert_recipients` · order_alerts.rs:191](../../../src/http/handlers/admin/production_maps/order_alerts.rs#L191) · [`send_message` · part_01.rs:94](../../../src/db/postgres_chat/write_parts/part_01.rs#L94)

**Yaqin testlar** · [`order_alert_material_routes_by_role_and_reuses_retry_id` · order_alerts.rs:78](../../../src/http/admin_route_tests/order_alerts.rs#L78) · [`order_alert_qolip_skips_blocked_and_removed_recipients` · order_alerts.rs:113](../../../src/http/admin_route_tests/order_alerts.rs#L113) · [`order_alert_partial_failure_can_retry_without_duplicate_messages` · order_alerts.rs:170](../../../src/http/admin_route_tests/order_alerts.rs#L170) · [`order_alert_reports_missing_recipients_and_rejects_invalid_targets` · order_alerts.rs:206](../../../src/http/admin_route_tests/order_alerts.rs#L206) · [`order_alert_queues_telegram_by_role_with_dedup_and_internal_delivery` · order_alerts.rs:321](../../../src/http/admin_route_tests/order_alerts.rs#L321) · [`test · failed delivery retries with the same ID and never claims success early` · order_alert_button_test.dart:130](../../../../accord_mobile_v2/test/order_alert_button_test.dart#L130) · [`test · order alerts require print apparatus and empty assignments: ` · admin_production_map_order_alert_test_part.dart:118](../../../../accord_mobile_v2/test/admin_production_map_order_alert_test_part.dart#L118)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-ALERT-001](../operations/08-material-topshirish.md#cr-alert-001) | A1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ALERT-002](../operations/08-material-topshirish.md#cr-alert-002) | A1 → Q1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ALERT-003](../operations/08-material-topshirish.md#cr-alert-003) | R1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ALERT-004](../operations/08-material-topshirish.md#cr-alert-004) | R1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ALERT-005](../operations/08-material-topshirish.md#cr-alert-005) | A1 → P1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ALERT-006](../operations/08-material-topshirish.md#cr-alert-006) | A1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-ALERT-007](../operations/08-material-topshirish.md#cr-alert-007) | P1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ALERT-008](../operations/08-material-topshirish.md#cr-alert-008) | Q1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ALERT-009](../operations/08-material-topshirish.md#cr-alert-009) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ALERT-010](../operations/08-material-topshirish.md#cr-alert-010) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-ALERT-001

**aparatchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** aparatchi#1 apparatdagi order bo‘yicha yordam so‘raydi. Material signali, bir xil request_id takrorlandi.

**When** aparatchi#1 signal yuboradi, material_taminotchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Bitta ichki xabar. Material P ga, qolip Q ga. Ichki xabar va sozlangan bo‘lsa Telegram navbati hisoblanadi. Order yoki zaxira o‘zgarmaydi. Adresat vazifani o‘z vakolati bilan ochadi. Signal material yoki qolipni avtomatik bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#alert).

Aniq dalil — [`order_alert_material_routes_by_role_and_reuses_retry_id` · order_alerts.rs:98](../../../src/http/admin_route_tests/order_alerts.rs#L98). [Bajarildi · E05](../test-coverage/runs.md).

#### CR-ALERT-002

**aparatchi#1 → qolipchi#1** · P1 · COVERED

**Given** aparatchi#1 apparatdagi order bo‘yicha yordam so‘raydi. Q1 faol. Bloklangan va chiqarilgan Q lar ham ro‘yxatda bo‘lgan.

**When** aparatchi#1 signal yuboradi, qolipchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Faqat amaldagi Q ga. Material P ga, qolip Q ga. Ichki xabar va sozlangan bo‘lsa Telegram navbati hisoblanadi. Order yoki zaxira o‘zgarmaydi. Adresat vazifani o‘z vakolati bilan ochadi. Signal material yoki qolipni avtomatik bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#alert).

Aniq dalil — [`order_alert_qolip_skips_blocked_and_removed_recipients` · order_alerts.rs:155](../../../src/http/admin_route_tests/order_alerts.rs#L155). [Bajarildi · E05](../test-coverage/runs.md).

#### CR-ALERT-003

**rezka_master#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** rezka_master#1 apparatdagi order bo‘yicha yordam so‘raydi. Faol Cut order.

**When** rezka_master#1 signal yuboradi, material_taminotchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — R uchun ham operator va order node tekshiriladi. Material P ga, qolip Q ga. Ichki xabar va sozlangan bo‘lsa Telegram navbati hisoblanadi. Order yoki zaxira o‘zgarmaydi. Adresat vazifani o‘z vakolati bilan ochadi. Signal material yoki qolipni avtomatik bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#alert).

Yaqin test — [`order_alert_material_routes_by_role_and_reuses_retry_id` · order_alerts.rs:78](../../../src/http/admin_route_tests/order_alerts.rs#L78).

#### CR-ALERT-004

**rezka_master#1 → qolipchi#1** · P1 · NOT_COVERED · [Q18](../open-questions/README.md#q18)

**Given** rezka_master#1 apparatdagi order bo‘yicha yordam so‘raydi. Cut da qolip signali.

**When** rezka_master#1 signal yuboradi, qolipchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Biznes qarori ochiq (Q18). Tekshiriladigan kod natijasi — Handler kind ni qabul qiladi, UI tegishli kartani ko‘rsatishiga bog‘liq. Material P ga, qolip Q ga. Ichki xabar va sozlangan bo‘lsa Telegram navbati hisoblanadi. Order yoki zaxira o‘zgarmaydi. Adresat vazifani o‘z vakolati bilan ochadi. Signal material yoki qolipni avtomatik bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Ochiq qaror Q18. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#alert).

Yaqin test — [`order_alert_qolip_skips_blocked_and_removed_recipients` · order_alerts.rs:113](../../../src/http/admin_route_tests/order_alerts.rs#L113). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ALERT-005

**aparatchi#1 → material_taminotchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 apparatdagi order bo‘yicha yordam so‘raydi. Xabarlar qisman yetkazilgan. Retry ayni so‘rov id bilan.

**When** aparatchi#1 shu request_id bilan qayta yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Birinchi urinishda yozilgan xabarlar qolishi mumkin, qayta urinish nusxa yaratmaydi. Material P ga, qolip Q ga. Ichki xabar va sozlangan bo‘lsa Telegram navbati hisoblanadi. Order yoki zaxira o‘zgarmaydi. Adresat vazifani o‘z vakolati bilan ochadi. Signal material yoki qolipni avtomatik bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#alert).

Yaqin test — [`order_alert_partial_failure_can_retry_without_duplicate_messages` · order_alerts.rs:200](../../../src/http/admin_route_tests/order_alerts.rs#L200).

#### CR-ALERT-006

**aparatchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** aparatchi#1 apparatdagi order bo‘yicha yordam so‘raydi. Apparat A ga biriktirilmagan.

**When** aparatchi#1 signal yuboradi, material_taminotchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Manba doirasi yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#alert).

Aniq dalil — [`order_alert_reports_missing_recipients_and_rejects_invalid_targets` · order_alerts.rs:220](../../../src/http/admin_route_tests/order_alerts.rs#L220). [Bajarildi · E05](../test-coverage/runs.md).

#### CR-ALERT-007

**material_taminotchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 apparatdagi order bo‘yicha yordam so‘raydi. Teskari signal original operator endpointi orqali.

**When** material_taminotchi#1 signal yuboradi, aparatchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Qabul qiluvchining operator vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#alert).

Yaqin test — [`order_alert_reports_missing_recipients_and_rejects_invalid_targets` · order_alerts.rs:220](../../../src/http/admin_route_tests/order_alerts.rs#L220).

#### CR-ALERT-008

**qolipchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 apparatdagi order bo‘yicha yordam so‘raydi. Teskari signal original operator endpointi orqali.

**When** qolipchi#1 signal yuboradi, aparatchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Qabul qiluvchining operator vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#alert).

Yaqin test — [`order_alert_reports_missing_recipients_and_rejects_invalid_targets` · order_alerts.rs:220](../../../src/http/admin_route_tests/order_alerts.rs#L220).

#### CR-ALERT-009

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 apparatdagi order bo‘yicha yordam so‘raydi. Teskari signal original operator endpointi orqali.

**When** admin#1 signal yuboradi, aparatchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Qabul qiluvchining operator vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#alert).

Yaqin test — [`order_alert_reports_missing_recipients_and_rejects_invalid_targets` · order_alerts.rs:220](../../../src/http/admin_route_tests/order_alerts.rs#L220).

#### CR-ALERT-010

**brigader#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 apparatdagi order bo‘yicha yordam so‘raydi. Teskari signal original operator endpointi orqali.

**When** brigader#1 signal yuboradi, aparatchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Qabul qiluvchining operator vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/order-alert`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#alert).

Yaqin test — [`order_alert_reports_missing_recipients_and_rejects_invalid_targets` · order_alerts.rs:220](../../../src/http/admin_route_tests/order_alerts.rs#L220).


## LINK

### Rulonni order va apparatga bog‘lash

**Flutter va state** · [`_openManualCandidate` · assignment_actions_and_qr_tab.dart:134](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/assignment_actions_and_qr_tab.dart#L134) · [`_confirmAndAssign` · raw_material_order_assignment_section.dart:255](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart#L255) · [`_assign` · sequence_assignment_sheet.dart:236](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sequence/sequence_assignment_sheet.dart#L236) · [`adminAssignRawMaterialToOrder` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:430](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L430) · [`adminRawMaterialIntakeCandidates` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:303](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L303) · [`adminRawMaterialAssignmentOrders` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart:337](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L337) · [`MobileApiAdminRawMaterialsAstPart02` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:91](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L91) · [`adminRawMaterialAssignments` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart:303](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L303) · [`adminUnlinkRawMaterialAssignment` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart:150](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L150)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/raw-material-assignments/orders` · `GET /v1/mobile/admin/raw-material-assignments/candidates` · `GET /v1/mobile/admin/raw-material-assignments` · `POST /v1/mobile/admin/raw-material-assignments` · `DELETE /v1/mobile/admin/raw-material-assignments` · `GET /v1/mobile/admin/raw-material-intake-candidates`

**Router** · [`material_routes` · material.rs:28](../../../src/http/router/mobile/admin_route_parts/material.rs#L28) · [`material_routes` · material.rs:32](../../../src/http/router/mobile/admin_route_parts/material.rs#L32) · [`material_routes` · material.rs:44](../../../src/http/router/mobile/admin_route_parts/material.rs#L44) · [`material_routes` · material.rs:52](../../../src/http/router/mobile/admin_route_parts/material.rs#L52)

**Ruxsat** · raw_material.assign. P uchun uskuna, ombor va item group yo‘li, T uchun mos order oilasi va ulashda ombor. D/G/W vakolatli chegarada.  T keng rulonni keyingi qirqim uchun bog‘lay oladi. Start mosligi alohida.

**ERP, domen va saqlash** · [`fill_raw_material_assignment_input` · raw_material_details.rs:26](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L26) · [`fill_raw_material_assignment_for_stock` · raw_material_details.rs:94](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L94) · [`fill_raw_material_assignment_for_stock` · raw_material_details.rs:139](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L139) · [`require_material_warehouse_scope` · raw_material_details.rs:185](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L185) · [`prepare_raw_material_assignment` · raw_material_assignment_orders.rs:307](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L307) · [`save_raw_material_assignment_tx` · rules.rs:194](../../../src/db/postgres_production_map/materials/rules.rs#L194) · [`authz_catalog` · authz_catalog.rs:358](../../../src/core/authz_catalog.rs#L358) · [`raw_material_assignments` · raw_material_assignments.rs:80](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L80) · [`require_tayyorlov_order_scope` · raw_material_assignments.rs:151](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L151) · [`raw_material_assignment_candidates` · raw_material_assignments.rs:334](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L334) · [`raw_material_unlink_stock_guard` · raw_material_intake_candidates.rs:320](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L320) · [`prepare_raw_material_assignment` · raw_material_assignment_orders.rs:349](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L349) · [`roll_execution_status` · raw_materials.rs:357](../../../src/http/handlers/admin/production_maps/raw_materials.rs#L357) · [`raw_material_assignment_candidates` · raw_material_assignments.rs:408](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L408) · [`raw_material_intake_candidates` · raw_material_intake_candidates.rs:94](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L94) · [`use_worker_material` · worker_material_use.rs:136](../../../src/db/postgres_production_map/worker_material_use.rs#L136) · [`allows` · rezka_master.rs:69](../../../src/http/router/mobile/rezka_master.rs#L69)

**Yaqin testlar** · [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203) · [`material_taminotchi_raw_material_assignment_rejects_unassigned_item_group` · assignment_flow.rs:1431](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1431) · [`material_taminotchi_raw_material_assignment_allows_child_group_from_assigned_parent` · stock_and_rolls.rs:884](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L884) · [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319) · [`raw_material_assignment_limits_laminatsiya_roll_width_to_ten_mm_below_and_forty_mm_above_order` · stock_and_rolls.rs:731](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L731) · [`raw_material_assignment_candidates_rank_rulons_by_smallest_leftover` · assignment_flow.rs:360](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L360)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-LINK-001](../operations/08-material-topshirish.md#cr-link-001) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-LINK-002](../operations/08-material-topshirish.md#cr-link-002) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-LINK-003](../operations/08-material-topshirish.md#cr-link-003) | P1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-LINK-004](../operations/08-material-topshirish.md#cr-link-004) | D1 → D1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-LINK-005](../operations/08-material-topshirish.md#cr-link-005) | D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-006](../operations/08-material-topshirish.md#cr-link-006) | P1 → P2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-007](../operations/08-material-topshirish.md#cr-link-007) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-008](../operations/08-material-topshirish.md#cr-link-008) | G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-009](../operations/08-material-topshirish.md#cr-link-009) | P1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-010](../operations/08-material-topshirish.md#cr-link-010) | T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-011](../operations/08-material-topshirish.md#cr-link-011) | P1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-012](../operations/08-material-topshirish.md#cr-link-012) | D1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-013](../operations/08-material-topshirish.md#cr-link-013) | G1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-014](../operations/08-material-topshirish.md#cr-link-014) | P1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-015](../operations/08-material-topshirish.md#cr-link-015) | D1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-016](../operations/08-material-topshirish.md#cr-link-016) | D1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-017](../operations/08-material-topshirish.md#cr-link-017) | D1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-018](../operations/08-material-topshirish.md#cr-link-018) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-019](../operations/08-material-topshirish.md#cr-link-019) | G1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-020](../operations/08-material-topshirish.md#cr-link-020) | G1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-021](../operations/08-material-topshirish.md#cr-link-021) | P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-022](../operations/08-material-topshirish.md#cr-link-022) | P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-023](../operations/08-material-topshirish.md#cr-link-023) | T1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-024](../operations/08-material-topshirish.md#cr-link-024) | T1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-025](../operations/08-material-topshirish.md#cr-link-025) | W1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-026](../operations/08-material-topshirish.md#cr-link-026) | W1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-027](../operations/08-material-topshirish.md#cr-link-027) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-028](../operations/08-material-topshirish.md#cr-link-028) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-029](../operations/08-material-topshirish.md#cr-link-029) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-030](../operations/08-material-topshirish.md#cr-link-030) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-031](../operations/08-material-topshirish.md#cr-link-031) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-032](../operations/08-material-topshirish.md#cr-link-032) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-033](../operations/08-material-topshirish.md#cr-link-033) | P1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-034](../operations/08-material-topshirish.md#cr-link-034) | T1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LINK-035](../operations/08-material-topshirish.md#cr-link-035) | P1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LINK-036](../operations/08-material-topshirish.md#cr-link-036) | P1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LINK-037](../operations/08-material-topshirish.md#cr-link-037) | T1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LINK-038](../operations/08-material-topshirish.md#cr-link-038) | H1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-039](../operations/08-material-topshirish.md#cr-link-039) | I1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LINK-040](../operations/08-material-topshirish.md#cr-link-040) | M1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-LINK-001

**admin#1 → admin#1** · P0 · COVERED

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Faol order va mos 30AA.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Admin yaratgan birinchi aloqa. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#link).

Aniq dalil — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:785](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L785). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-LINK-002

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Mos ombor va uskuna, belgilangan ota guruh ostidagi item.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Child group ham mos. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#link).

Aniq dalil — [`material_taminotchi_raw_material_assignment_allows_child_group_from_assigned_parent` · stock_and_rolls.rs:884](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L884). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-LINK-003

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Item boshqa guruhda.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Guruh doirasi yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#link).

Aniq dalil — [`material_taminotchi_raw_material_assignment_rejects_unassigned_item_group` · assignment_flow.rs:1431](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1431). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-LINK-004

**admin#1 → admin#1** · P0 · COVERED

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Shu barcode birinchi marta bog‘langan, yana ayni orderga POST.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Konflikt. Ikkinchi assignment yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#link).

Aniq dalil — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:916](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L916). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-LINK-005

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** admin#2 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-006

**material_taminotchi#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** material_taminotchi#2 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-007

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** tayyorlov_masteri#2 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-008

**brigader#1 → brigader#2** · P0 · PARTIALLY_COVERED

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** brigader#2 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-009

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-010

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-011

**material_taminotchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-012

**admin#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-013

**brigader#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-014

**material_taminotchi#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:844](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L844).

#### CR-LINK-015

**admin#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-016

**admin#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-017

**admin#1 → werka#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** werka#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-018

**brigader#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-019

**brigader#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-020

**brigader#1 → werka#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** werka#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-021

**material_taminotchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-022

**material_taminotchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-023

**tayyorlov_masteri#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-024

**tayyorlov_masteri#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-025

**werka#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** werka#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-026

**werka#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** werka#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-027

**brigader#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-028

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-029

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-030

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-031

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203).

#### CR-LINK-032

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Keng rulon, mas’uliyat va ombor mos.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biriktirishda en istisnosi bor, lekin needs_cutting bo‘lsa Start oldidan kesish kerak. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-LINK-033

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Laminatsiya uchun testdagi ruxsat etilgan en chegarasidan tashqari.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Hisoblangan chegarani va real enni tekshirish. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`raw_material_assignment_limits_laminatsiya_roll_width_to_ten_mm_below_and_forty_mm_above_order` · stock_and_rolls.rs:731](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L731).

#### CR-LINK-034

**tayyorlov_masteri#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Standart bevosita POST, maxsus worker-material-use yo‘li chaqirilmaydi.

**When** aparatchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Operatorga assignment POST ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` · rezka_master.rs:153](../../../src/http/admin_route_tests/rezka_master.rs#L153) · [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:835](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L835). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan. Master routeri boshqa taqiqlangan yo‘llarda tekshirilgan. Aynan shu POST uchun xodim almashuvi tekshirilmagan.

#### CR-LINK-035

**material_taminotchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Standart bevosita POST, maxsus worker-material-use yo‘li chaqirilmaydi.

**When** aparatchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Operatorga assignment POST ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` · rezka_master.rs:153](../../../src/http/admin_route_tests/rezka_master.rs#L153) · [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:835](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L835). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan. Master routeri boshqa taqiqlangan yo‘llarda tekshirilgan. Aynan shu POST uchun xodim almashuvi tekshirilmagan.

#### CR-LINK-036

**material_taminotchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Standart bevosita POST, maxsus worker-material-use yo‘li chaqirilmaydi.

**When** rezka_master#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Operatorga assignment POST ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` · rezka_master.rs:153](../../../src/http/admin_route_tests/rezka_master.rs#L153) · [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:835](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L835). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan. Master routeri boshqa taqiqlangan yo‘llarda tekshirilgan. Aynan shu POST uchun xodim almashuvi tekshirilmagan.

#### CR-LINK-037

**tayyorlov_masteri#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Standart bevosita POST, maxsus worker-material-use yo‘li chaqirilmaydi.

**When** rezka_master#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Operatorga assignment POST ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#link).

Yaqin test — [`rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` · rezka_master.rs:153](../../../src/http/admin_route_tests/rezka_master.rs#L153) · [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:835](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L835). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan. Master routeri boshqa taqiqlangan yo‘llarda tekshirilgan. Aynan shu POST uchun xodim almashuvi tekshirilmagan.

#### CR-LINK-038

**homashyo_rezkachi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** homashyo_rezkachi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Oxirgi bosqichda olingan eligible bola yoki qayta ishlangan rulon.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Asl keng manba bilan almashtirilmaydi. Yangi barcode ning status va eni tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:667](../../../src/db/tests/raw_material_split.rs#L667).

#### CR-LINK-039

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_ishchisi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Oxirgi bosqichda olingan eligible bola yoki qayta ishlangan rulon.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Asl keng manba bilan almashtirilmaydi. Yangi barcode ning status va eni tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:667](../../../src/db/tests/raw_material_split.rs#L667).

#### CR-LINK-040

**metalayzer#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** metalayzer#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Oxirgi bosqichda olingan eligible bola yoki qayta ishlangan rulon.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Asl keng manba bilan almashtirilmaydi. Yangi barcode ning status va eni tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#link).

Yaqin test — [`verify_guided_rezka` · raw_material_split.rs:667](../../../src/db/tests/raw_material_split.rs#L667).


## UNLINK

### Bog‘lanishni yechish va materialni bo‘shatish

**Flutter va state** · [`_openManualCandidate` · assignment_actions_and_qr_tab.dart:134](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/assignment_actions_and_qr_tab.dart#L134) · [`_confirmAndAssign` · raw_material_order_assignment_section.dart:255](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart#L255) · [`_assign` · sequence_assignment_sheet.dart:236](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sequence/sequence_assignment_sheet.dart#L236) · [`adminAssignRawMaterialToOrder` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:430](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L430) · [`adminRawMaterialAssignmentOrders` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart:337](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L337) · [`MobileApiAdminRawMaterialsAstPart02` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:91](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L91) · [`adminRawMaterialAssignments` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart:303](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L303) · [`adminUnlinkRawMaterialAssignment` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart:150](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L150)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/raw-material-assignments/orders` · `GET /v1/mobile/admin/raw-material-assignments/candidates` · `GET /v1/mobile/admin/raw-material-assignments` · `POST /v1/mobile/admin/raw-material-assignments` · `DELETE /v1/mobile/admin/raw-material-assignments`

**Router** · [`material_routes` · material.rs:28](../../../src/http/router/mobile/admin_route_parts/material.rs#L28) · [`material_routes` · material.rs:32](../../../src/http/router/mobile/admin_route_parts/material.rs#L32) · [`material_routes` · material.rs:44](../../../src/http/router/mobile/admin_route_parts/material.rs#L44)

**Ruxsat** · raw_material.assign. P uchun uskuna, ombor va item group yo‘li, T uchun mos order oilasi va ulashda ombor. D/G/W vakolatli chegarada.  DELETE da P uchun ombor, guruh va apparat, T uchun order scope. Qulflangan stock holati qayta tekshiriladi.

**ERP, domen va saqlash** · [`fill_raw_material_assignment_input` · raw_material_details.rs:26](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L26) · [`fill_raw_material_assignment_for_stock` · raw_material_details.rs:94](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L94) · [`fill_raw_material_assignment_for_stock` · raw_material_details.rs:139](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L139) · [`require_material_warehouse_scope` · raw_material_details.rs:185](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L185) · [`prepare_raw_material_assignment` · raw_material_assignment_orders.rs:307](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L307) · [`save_raw_material_assignment_tx` · rules.rs:194](../../../src/db/postgres_production_map/materials/rules.rs#L194) · [`authz_catalog` · authz_catalog.rs:358](../../../src/core/authz_catalog.rs#L358) · [`raw_material_unlink_stock_guard` · raw_material_intake_candidates.rs:297](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L297) · [`delete_raw_material_assignment` · rules.rs:226](../../../src/db/postgres_production_map/materials/rules.rs#L226) · [`raw_material_assignments` · raw_material_assignments.rs:135](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L135) · [`raw_material_assignments` · raw_material_assignments.rs:80](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L80) · [`require_tayyorlov_order_scope` · raw_material_assignments.rs:151](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L151) · [`raw_material_assignment_candidates` · raw_material_assignments.rs:334](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L334) · [`raw_material_unlink_stock_guard` · raw_material_intake_candidates.rs:320](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L320) · [`prepare_raw_material_assignment` · raw_material_assignment_orders.rs:349](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L349) · [`use_worker_material` · worker_material_use.rs:136](../../../src/db/postgres_production_map/worker_material_use.rs#L136) · [`fill_raw_material_assignment_input` · raw_material_details.rs:45](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L45)

**Yaqin testlar** · [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203) · [`material_taminotchi_raw_material_assignment_rejects_unassigned_item_group` · assignment_flow.rs:1431](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1431) · [`material_taminotchi_raw_material_assignment_allows_child_group_from_assigned_parent` · stock_and_rolls.rs:884](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L884)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-UNLINK-001](../operations/08-material-topshirish.md#cr-unlink-001) | P1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-002](../operations/08-material-topshirish.md#cr-unlink-002) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-003](../operations/08-material-topshirish.md#cr-unlink-003) | P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-004](../operations/08-material-topshirish.md#cr-unlink-004) | P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-005](../operations/08-material-topshirish.md#cr-unlink-005) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-006](../operations/08-material-topshirish.md#cr-unlink-006) | D1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-007](../operations/08-material-topshirish.md#cr-unlink-007) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-008](../operations/08-material-topshirish.md#cr-unlink-008) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-009](../operations/08-material-topshirish.md#cr-unlink-009) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-010](../operations/08-material-topshirish.md#cr-unlink-010) | D1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-011](../operations/08-material-topshirish.md#cr-unlink-011) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-012](../operations/08-material-topshirish.md#cr-unlink-012) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-013](../operations/08-material-topshirish.md#cr-unlink-013) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-014](../operations/08-material-topshirish.md#cr-unlink-014) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-015](../operations/08-material-topshirish.md#cr-unlink-015) | G1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-016](../operations/08-material-topshirish.md#cr-unlink-016) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-017](../operations/08-material-topshirish.md#cr-unlink-017) | T1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-018](../operations/08-material-topshirish.md#cr-unlink-018) | T1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-019](../operations/08-material-topshirish.md#cr-unlink-019) | T1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-020](../operations/08-material-topshirish.md#cr-unlink-020) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-021](../operations/08-material-topshirish.md#cr-unlink-021) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-022](../operations/08-material-topshirish.md#cr-unlink-022) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-023](../operations/08-material-topshirish.md#cr-unlink-023) | W1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-024](../operations/08-material-topshirish.md#cr-unlink-024) | W1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-025](../operations/08-material-topshirish.md#cr-unlink-025) | P1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-026](../operations/08-material-topshirish.md#cr-unlink-026) | P1 → A1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-027](../operations/08-material-topshirish.md#cr-unlink-027) | P1 → R1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-028](../operations/08-material-topshirish.md#cr-unlink-028) | T1 → A1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-029](../operations/08-material-topshirish.md#cr-unlink-029) | D1 → A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-030](../operations/08-material-topshirish.md#cr-unlink-030) | A1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNLINK-031](../operations/08-material-topshirish.md#cr-unlink-031) | R1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNLINK-032](../operations/08-material-topshirish.md#cr-unlink-032) | P1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNLINK-033](../operations/08-material-topshirish.md#cr-unlink-033) | P1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-UNLINK-001

**material_taminotchi#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-002

**material_taminotchi#1 → material_taminotchi#2** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-003

**material_taminotchi#1 → admin#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-004

**material_taminotchi#1 → brigader#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-005

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-006

**admin#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-007

**admin#1 → admin#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-008

**admin#1 → admin#2** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-009

**admin#1 → brigader#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-010

**admin#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-011

**brigader#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-012

**brigader#1 → admin#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-013

**brigader#1 → brigader#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-014

**brigader#1 → brigader#2** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-015

**brigader#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-016

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-017

**tayyorlov_masteri#1 → admin#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-018

**tayyorlov_masteri#1 → brigader#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-019

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-020

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-021

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED · [F5](../inconsistencies/README.md#f5) · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. T2 yoki joriy T shu orderga mas’ul, ammo ulash ombori unga berilmagan.

**When** tayyorlov_masteri#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — DELETE guard T uchun omborni qayta talab qilmaydi. POST da ombor tekshiriladi. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-022

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [F5](../inconsistencies/README.md#f5) · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. T2 yoki joriy T shu orderga mas’ul, ammo ulash ombori unga berilmagan.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — DELETE guard T uchun omborni qayta talab qilmaydi. POST da ombor tekshiriladi. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-023

**werka#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** werka#1 barcode ni orderga bog‘lagan. Bevosita ishlab chiqarish orderi. Ombor chegarasidagi amaldagi huquq va bo‘sh stock.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Yechishdan so‘ng ishchining eski QR to‘plami yaroqsiz bo‘lishi mumkin. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-024

**werka#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** werka#1 barcode ni orderga bog‘lagan. Bevosita ishlab chiqarish orderi. Ombor chegarasidagi amaldagi huquq va bo‘sh stock.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Yechishdan so‘ng ishchining eski QR to‘plami yaroqsiz bo‘lishi mumkin. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-025

**material_taminotchi#1 → werka#1** · P0 · NOT_COVERED · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Bevosita ishlab chiqarish orderi. Ombor chegarasidagi amaldagi huquq va bo‘sh stock.

**When** werka#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Yechishdan so‘ng ishchining eski QR to‘plami yaroqsiz bo‘lishi mumkin. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Ochiq qaror Q19. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-026

**material_taminotchi#1 → aparatchi#1 → material_taminotchi#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1124](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1124). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-027

**material_taminotchi#1 → rezka_master#1 → material_taminotchi#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1124](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1124). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-028

**tayyorlov_masteri#1 → aparatchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1124](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1124). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-029

**admin#1 → aparatchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** admin#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1124](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1124). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-030

**aparatchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1124](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1124).

#### CR-UNLINK-031

**rezka_master#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1124](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1124).

#### CR-UNLINK-032

**material_taminotchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Operator original bog‘lanishni DELETE orqali olib tashlayapti.

**When** aparatchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Standart vakolat mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNLINK-033

**material_taminotchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Operator original bog‘lanishni DELETE orqali olib tashlayapti.

**When** rezka_master#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Standart vakolat mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unlink).

Yaqin test — [`raw_material_assignment_orders_only_return_active_orders` · assignment_flow.rs:5](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L5) · [`raw_material_assignment_candidates_only_return_assignable_stock` · assignment_flow.rs:203](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L203). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## DELIVERY

### Apparatga fizik yetkazishni qayd etish

**Flutter va state** · [`_handleQuickScan` · read_only_sheet.dart:2326](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L2326) · [`_receiveScannedMaterialForStart` · material_delivery.dart:249](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/material_delivery.dart#L249) · [`adminMaterialStartDeliveryCandidates` · mobile_api_material_start_receipt.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_start_receipt.dart#L77) · [`adminReceiveMaterialForStart` · mobile_api_material_start_receipt.dart:144](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_start_receipt.dart#L144) · [`_handleRawMaterialContextScan` · material_delivery.dart:105](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/supply/material_delivery.dart#L105)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Router** · [`material_routes` · material.rs:4](../../../src/http/router/mobile/admin_route_parts/material.rs#L4)

**Ruxsat** · queue.manage va A ning haqiqiy assignmenti yoki admin workspace. Start scan_required yoki active intake. Yetkazuvchi tanlangan custody ombori, faol hisob va inventory.movement.manage bilan tekshiriladi.

**ERP, domen va saqlash** · [`receipt_context` · raw_material_start_receipt.rs:180](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L180) · [`receipt_context` · raw_material_start_receipt.rs:288](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L288) · [`allows` · rezka_master.rs:66](../../../src/http/router/mobile/rezka_master.rs#L66) · [`raw_material_start_receipt` · raw_material_start_receipt.rs:33](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L33) · [`receipt_context` · raw_material_start_receipt.rs:135](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L135) · [`receipt_context` · raw_material_start_receipt.rs:316](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L316) · [`raw_material_start_receipt` · raw_material_start_receipt.rs:88](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L88) · [`receipt_context` · raw_material_start_receipt.rs:155](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L155) · [`configure_fresh_start` · service.rs:114](../../../src/core/production_map/queue/service.rs#L114) · [`relocate` · part_01.rs:184](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L184) · [`allows` · rezka_master.rs:62](../../../src/http/router/mobile/rezka_master.rs#L62) · [`routes` · mobile.rs:27](../../../src/http/router/mobile.rs#L27) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`enforce_scope` · brigader.rs:43](../../../src/http/router/mobile/brigader.rs#L43)

**Yaqin testlar** · [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:151](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) · [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332) · [`material_start_receipt_rechecks_order_freeze_before_moving_material` · material_start_receipt.rs:493](../../../src/http/admin_route_tests/material_start_receipt.rs#L493) · [`material_start_receipt_rechecks_deliverer_permission_after_selection` · material_start_receipt.rs:553](../../../src/http/admin_route_tests/material_start_receipt.rs#L553)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-DELIVERY-001](../operations/08-material-topshirish.md#cr-delivery-001) | Q1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-DELIVERY-002](../operations/08-material-topshirish.md#cr-delivery-002) | Q1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-DELIVERY-003](../operations/08-material-topshirish.md#cr-delivery-003) | Q1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DELIVERY-004](../operations/08-material-topshirish.md#cr-delivery-004) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DELIVERY-005](../operations/08-material-topshirish.md#cr-delivery-005) | W1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DELIVERY-006](../operations/08-material-topshirish.md#cr-delivery-006) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DELIVERY-007](../operations/08-material-topshirish.md#cr-delivery-007) | A1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DELIVERY-008](../operations/08-material-topshirish.md#cr-delivery-008) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DELIVERY-009](../operations/08-material-topshirish.md#cr-delivery-009) | P1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DELIVERY-010](../operations/08-material-topshirish.md#cr-delivery-010) | T1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DELIVERY-011](../operations/08-material-topshirish.md#cr-delivery-011) | Q1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DELIVERY-012](../operations/08-material-topshirish.md#cr-delivery-012) | W1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DELIVERY-013](../operations/08-material-topshirish.md#cr-delivery-013) | P1 → G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DELIVERY-014](../operations/08-material-topshirish.md#cr-delivery-014) | Q1 → D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DELIVERY-015](../operations/08-material-topshirish.md#cr-delivery-015) | A1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DELIVERY-016](../operations/08-material-topshirish.md#cr-delivery-016) | A1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-DELIVERY-001

**qolipchi#1 → aparatchi#1** · P0 · COVERED

**Given** qolipchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Q fixture da allowed-mover, A delivery-worker. Takroriy ayni kalit.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Bitta joylashuv versiyasi va audit. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#delivery).

Aniq dalil — [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:424](../../../src/http/admin_route_tests/material_start_receipt.rs#L424). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-DELIVERY-002

**qolipchi#1 → aparatchi#1** · P0 · COVERED

**Given** qolipchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Q ruxsati tanlovdan keyin olindi.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Tekshiruv POST da qaytariladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#delivery).

Aniq dalil — [`material_start_receipt_rechecks_deliverer_permission_after_selection` · material_start_receipt.rs:553](../../../src/http/admin_route_tests/material_start_receipt.rs#L553). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-DELIVERY-003

**qolipchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. A boshqa apparatga biriktirilgan yoki barcode orderga mos emas.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`material_start_receipt_rejects_unassigned_operator_and_unassigned_barcode` · material_start_receipt.rs:452](../../../src/http/admin_route_tests/material_start_receipt.rs#L452).

#### CR-DELIVERY-004

**material_taminotchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q20](../open-questions/README.md#q20)

**Given** material_taminotchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Ochiq qaror Q20. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332).

#### CR-DELIVERY-005

**werka#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q20](../open-questions/README.md#q20)

**Given** werka#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Ochiq qaror Q20. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332).

#### CR-DELIVERY-006

**tayyorlov_masteri#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q20](../open-questions/README.md#q20)

**Given** tayyorlov_masteri#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Ochiq qaror Q20. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332).

#### CR-DELIVERY-007

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q20](../open-questions/README.md#q20)

**Given** aparatchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Ochiq qaror Q20. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332).

#### CR-DELIVERY-008

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q20](../open-questions/README.md#q20)

**Given** aparatchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#2 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Ochiq qaror Q20. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332).

#### CR-DELIVERY-009

**material_taminotchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q20](../open-questions/README.md#q20)

**Given** material_taminotchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. R Cut ga kira oladi, lekin start-receipt yopiq.

**When** R1 apparatga hali o‘tkazilmagan barcode uchun start-receipt GET yoki POST yuboradi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Routerda requirements va intake bor, ushbu marshrut yo‘q. Cutga aynan shunday barcode biriktirilishi real konfiguratsiyada tasdiqlanmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Ochiq qaror Q20. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:151](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) · [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DELIVERY-010

**tayyorlov_masteri#1 → rezka_master#1** · P0 · NOT_COVERED · [Q20](../open-questions/README.md#q20)

**Given** tayyorlov_masteri#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. R Cut ga kira oladi, lekin start-receipt yopiq.

**When** R1 apparatga hali o‘tkazilmagan barcode uchun start-receipt GET yoki POST yuboradi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Routerda requirements va intake bor, ushbu marshrut yo‘q. Cutga aynan shunday barcode biriktirilishi real konfiguratsiyada tasdiqlanmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Ochiq qaror Q20. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:151](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) · [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DELIVERY-011

**qolipchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q20](../open-questions/README.md#q20)

**Given** qolipchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. R Cut ga kira oladi, lekin start-receipt yopiq.

**When** R1 apparatga hali o‘tkazilmagan barcode uchun start-receipt GET yoki POST yuboradi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Routerda requirements va intake bor, ushbu marshrut yo‘q. Cutga aynan shunday barcode biriktirilishi real konfiguratsiyada tasdiqlanmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Ochiq qaror Q20. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:151](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) · [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DELIVERY-012

**werka#1 → rezka_master#1** · P0 · NOT_COVERED · [Q20](../open-questions/README.md#q20)

**Given** werka#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. R Cut ga kira oladi, lekin start-receipt yopiq.

**When** R1 apparatga hali o‘tkazilmagan barcode uchun start-receipt GET yoki POST yuboradi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Routerda requirements va intake bor, ushbu marshrut yo‘q. Cutga aynan shunday barcode biriktirilishi real konfiguratsiyada tasdiqlanmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Ochiq qaror Q20. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:151](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) · [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DELIVERY-013

**material_taminotchi#1 → brigader#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. G yoki D receipt preview dan keyin orderni muzlatgan.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Joy almashmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`material_start_receipt_rechecks_order_freeze_before_moving_material` · material_start_receipt.rs:493](../../../src/http/admin_route_tests/material_start_receipt.rs#L493).

#### CR-DELIVERY-014

**qolipchi#1 → admin#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. G yoki D receipt preview dan keyin orderni muzlatgan.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Joy almashmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`material_start_receipt_rechecks_order_freeze_before_moving_material` · material_start_receipt.rs:493](../../../src/http/admin_route_tests/material_start_receipt.rs#L493).

#### CR-DELIVERY-015

**aparatchi#1 → material_taminotchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi operator o‘rniga qabulni tasdiqlamoqchi.

**When** material_taminotchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** queue.manage va apparat vakolati kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:151](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) · [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DELIVERY-016

**aparatchi#1 → qolipchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi operator o‘rniga qabulni tasdiqlamoqchi.

**When** qolipchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** queue.manage va apparat vakolati kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-receipt` · `POST /v1/mobile/admin/raw-material-start-receipt`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#delivery).

Yaqin test — [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:151](../../../src/http/admin_route_tests/material_start_receipt.rs#L151) · [`material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan` · material_start_receipt.rs:332](../../../src/http/admin_route_tests/material_start_receipt.rs#L332). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## INTAKE

### Start skani va ish davomida qo‘shimcha material

**Flutter va state** · [`_fetchMaterialAssignments` · read_only_sheet.dart:1193](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1193) · [`_receiveAdditionalMaterialFromQuickScan` · read_only_sheet.dart:3573](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3573) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminRawMaterialStartRequirements` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart:258](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart#L258) · [`adminReceiveRawMaterialForActiveOrder` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart:98](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L98) · [`adminRawMaterialIntakeCandidates` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:303](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L303)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/raw-material-start-requirements` · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Router** · [`material_routes` · material.rs:20](../../../src/http/router/mobile/admin_route_parts/material.rs#L20) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`material_routes` · material.rs:52](../../../src/http/router/mobile/admin_route_parts/material.rs#L52) · [`material_routes` · material.rs:48](../../../src/http/router/mobile/admin_route_parts/material.rs#L48)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan. Qo‘shimcha intake ga queue.manage, assigned apparatus, mos assignment, State da staged, available va rezervsiz, joriy order hamda stage nazorati.

**ERP, domen va saqlash** · [`receive_raw_material_for_active_order` · raw_material_assignment_orders.rs:266](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L266) · [`receive_raw_material_assignment` · create_opening_wip.rs:166](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L166) · [`receive_assigned_material_tx` · worker_material_use.rs:207](../../../src/db/postgres_production_map/worker_material_use.rs#L207) · [`allows` · rezka_master.rs:74](../../../src/http/router/mobile/rezka_master.rs#L74) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`raw_material_start_requirements` · raw_materials.rs:183](../../../src/http/handlers/admin/production_maps/raw_materials.rs#L183) · [`validate_material_scan` · prepare_apparatus_queue_action_with_material_scan_and_progress.rs:252](../../../src/core/production_map/materials/implementation_parts/prepare_apparatus_queue_action_with_material_scan_and_progress.rs#L252) · [`laminatsiya_material_scan_can_be_skipped_for_wip` · prepare_apparatus_queue_action_with_material_scan_and_progress.rs:333](../../../src/core/production_map/materials/implementation_parts/prepare_apparatus_queue_action_with_material_scan_and_progress.rs#L333) · [`production_map_queue_action` · queue_actions.rs:176](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L176) · [`raw_material_intake` · raw_material_intake_candidates.rs:105](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L105) · [`record_raw_material_unassignment_event` · raw_material_intake_candidates.rs:267](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L267) · [`raw_material_intake_is_available` · raw_material_assignment_orders.rs:63](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L63) · [`receive_raw_material_for_active_order` · raw_material_assignment_orders.rs:237](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L237) · [`allows_material_intake` · state.rs:51](../../../src/core/production_map/queue/state.rs#L51) · [`use_worker_material` · worker_material_use.rs:129](../../../src/db/postgres_production_map/worker_material_use.rs#L129)

**Yaqin testlar** · [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1188](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1188) · [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:577](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L577) · [`queue_start_commit_failure_does_not_reserve_raw_material_stock` · stock_and_rolls.rs:216](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L216) · [`optional_rulon_policy_requires_scan_once_material_is_assigned` · stock_and_rolls.rs:494](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L494) · [`scanned_plan_store_error_preserves_committed_start` · material_start_receipt.rs:605](../../../src/http/admin_route_tests/material_start_receipt.rs#L605) · [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:151](../../../src/http/admin_route_tests/material_start_receipt.rs#L151)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-INTAKE-001](../operations/08-material-topshirish.md#cr-intake-001) | D1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-INTAKE-002](../operations/08-material-topshirish.md#cr-intake-002) | D1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-INTAKE-003](../operations/08-material-topshirish.md#cr-intake-003) | D1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-INTAKE-004](../operations/08-material-topshirish.md#cr-intake-004) | D1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-INTAKE-005](../operations/08-material-topshirish.md#cr-intake-005) | Q1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-INTAKE-006](../operations/08-material-topshirish.md#cr-intake-006) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-INTAKE-007](../operations/08-material-topshirish.md#cr-intake-007) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-INTAKE-008](../operations/08-material-topshirish.md#cr-intake-008) | P1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-INTAKE-009](../operations/08-material-topshirish.md#cr-intake-009) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-INTAKE-010](../operations/08-material-topshirish.md#cr-intake-010) | T1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-INTAKE-011](../operations/08-material-topshirish.md#cr-intake-011) | W1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-INTAKE-012](../operations/08-material-topshirish.md#cr-intake-012) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-INTAKE-013](../operations/08-material-topshirish.md#cr-intake-013) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-INTAKE-014](../operations/08-material-topshirish.md#cr-intake-014) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-015](../operations/08-material-topshirish.md#cr-intake-015) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-016](../operations/08-material-topshirish.md#cr-intake-016) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-017](../operations/08-material-topshirish.md#cr-intake-017) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-018](../operations/08-material-topshirish.md#cr-intake-018) | A1 → A2 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-019](../operations/08-material-topshirish.md#cr-intake-019) | A1 → R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-020](../operations/08-material-topshirish.md#cr-intake-020) | R1 → A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-021](../operations/08-material-topshirish.md#cr-intake-021) | R1 → R2 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-022](../operations/08-material-topshirish.md#cr-intake-022) | A1 → G1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-023](../operations/08-material-topshirish.md#cr-intake-023) | R1 → D1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-INTAKE-024](../operations/08-material-topshirish.md#cr-intake-024) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-INTAKE-025](../operations/08-material-topshirish.md#cr-intake-025) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-INTAKE-026](../operations/08-material-topshirish.md#cr-intake-026) | R1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-INTAKE-001

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 tayyorlagan order va bog‘langan rulon bor. Start uchun kerakli barcha bog‘langan material skanlangan, mos uskuna.

**When** aparatchi#1 Start bilan QR ro‘yxatini yuboradi.

**Then** Start in_progress. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-requirements` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#intake).

Aniq dalil — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1109](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1109). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-INTAKE-002

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 tayyorlagan order va bog‘langan rulon bor. Scan talab etiladi, so‘rovda barcode yo‘q.

**When** aparatchi#1 materiallarsiz Start qiladi.

**Then** Start yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-requirements` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#intake).

Aniq dalil — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1085](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1085). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-INTAKE-003

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 tayyorlagan order va bog‘langan rulon bor. Bog‘langan rulon hali apparat joyida emas.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** State not ready. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#intake).

Aniq dalil — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1188](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1188). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-INTAKE-004

**admin#1 → aparatchi#1** · P0 · COVERED

**Given** admin#1 tayyorlagan order va bog‘langan rulon bor. Faol queue, staged, mos assignment.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Qo‘shimcha barcode ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#intake).

Aniq dalil — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-INTAKE-005

**qolipchi#1 → aparatchi#1** · P0 · COVERED

**Given** qolipchi#1 tayyorlagan order va bog‘langan rulon bor. Tegishli apparatga yetkazish rasmiylashtirilgan, ikkinchi barcode.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** received_qty=8, stock_status=in_use. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#intake).

Aniq dalil — [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:307](../../../src/http/admin_route_tests/material_start_receipt.rs#L307). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-INTAKE-006

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Olingan barcode takrorlanmoqda.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#intake).

Aniq dalil — [`active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake` · material_start_receipt.rs:319](../../../src/http/admin_route_tests/material_start_receipt.rs#L319). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-INTAKE-007

**material_taminotchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228).

#### CR-INTAKE-008

**material_taminotchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228).

#### CR-INTAKE-009

**tayyorlov_masteri#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228).

#### CR-INTAKE-010

**tayyorlov_masteri#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228).

#### CR-INTAKE-011

**werka#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** werka#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228).

#### CR-INTAKE-012

**brigader#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228).

#### CR-INTAKE-013

**admin#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** admin#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228).

#### CR-INTAKE-014

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** aparatchi#2 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-015

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-016

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-017

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** rezka_master#2 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-018

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-019

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-020

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-021

**rezka_master#1 → rezka_master#2 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1228](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1228). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-022

**aparatchi#1 → brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Nazoratchi freeze_requested yoki frozen qildi.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`material_start_receipt_rechecks_order_freeze_before_moving_material` · material_start_receipt.rs:493](../../../src/http/admin_route_tests/material_start_receipt.rs#L493). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-023

**rezka_master#1 → admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Nazoratchi freeze_requested yoki frozen qildi.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`material_start_receipt_rechecks_order_freeze_before_moving_material` · material_start_receipt.rs:493](../../../src/http/admin_route_tests/material_start_receipt.rs#L493). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-INTAKE-024

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Order uchun scan plan qo‘shimcha yozuvi xato qaytardi. Start avval commit bo‘lgan.

**When** aparatchi#1 bog‘langan material bilan Start qiladi.

**Then** Start davom etadi. in_progress saqlanadi. Qo‘shimcha reja yozuvini qayta o‘qishda alohida tekshirish kerak. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-requirements` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#intake).

Aniq dalil — [`scanned_plan_store_error_preserves_committed_start` · material_start_receipt.rs:605](../../../src/http/admin_route_tests/material_start_receipt.rs#L605). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-INTAKE-025

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Navbat commitidan oldin saqlash xatosi.

**When** aparatchi#1 skan bilan Start qiladi.

**Then** Rezerv ham yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/raw-material-start-requirements` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`queue_start_commit_failure_does_not_reserve_raw_material_stock` · stock_and_rolls.rs:216](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L216).

#### CR-INTAKE-026

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Cut operatori master. Qo‘shimcha barcode mos va apparatga oldindan yetkazilgan.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Routerda intake mavjud. Start-receipt alohida yo‘l. Faol order, yaroqli material va qabul rejimi shart. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-intake-candidates` · `POST /v1/mobile/admin/raw-material-intake`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#intake).

Yaqin test — [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:1188](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L1188) · [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:577](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L577). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## REQUEST

### Ishchi so‘rovi, ta’minotchi yoki rahbar qarori

**Flutter va state** · [`_readOverview` · material_link_request_panel.dart:153](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/material_link_request_panel.dart#L153) · [`_materialLinkCommand` · mobile_api_material_link.dart:73](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L73) · [`materialLinkRequests` · mobile_api_material_link.dart:12](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L12) · [`materialLinkRequest` · mobile_api_material_link.dart:24](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_material_link.dart#L24)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/material-link-requests` · `POST /v1/mobile/material-link-requests`

**Router** · [`material_routes` · material.rs:5](../../../src/http/router/mobile/admin_route_parts/material.rs#L5)

**Ruxsat** · Yaratuvchi faqat A, berilgan apparat va aktiv order. Qaror D/G yoki aynan mover_ref bo‘lgan P, raw_material.assign bilan. Bekor qilish requester A.

**ERP, domen va saqlash** · [`material_link_requests` · material_link_requests.rs:220](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L220) · [`reconcile_tx` · material_link_requests.rs:450](../../../src/db/postgres_production_map/material_link_requests.rs#L450) · [`decide` · material_link_requests.rs:286](../../../src/db/postgres_production_map/material_link_requests.rs#L286) · [`save_raw_material_assignment_tx` · rules.rs:194](../../../src/db/postgres_production_map/materials/rules.rs#L194) · [`worker_scope` · material_link_requests.rs:53](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L53) · [`material_link_requests` · material_link_requests.rs:201](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L201) · [`material_link_requests` · material_link_requests.rs:255](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L255) · [`can_decide` · material_link_requests.rs:67](../../../src/db/postgres_production_map/material_link_requests.rs#L67) · [`decide` · material_link_requests.rs:220](../../../src/db/postgres_production_map/material_link_requests.rs#L220) · [`cancel` · material_link_requests.rs:299](../../../src/db/postgres_production_map/material_link_requests.rs#L299)

**Yaqin testlar** · [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:86](../../../src/db/tests/material_link_requests.rs#L86) · [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:309](../../../src/db/tests/material_link_requests.rs#L309) · [`material_link_worker_selection_rejects_empty_duplicate_and_stale_rolls` · material_link_requests.rs:367](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L367) · [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:70](../../../src/db/tests/material_link_requests.rs#L70) · [`test · worker selects requested rolls and admin approves only a subset` · material_link_request_test.dart:649](../../../../accord_mobile_v2/test/material_link_request_test.dart#L649) · [`test · card actions limited to ${entry.role.name}/${entry.ref}` · material_link_request_test.dart:830](../../../../accord_mobile_v2/test/material_link_request_test.dart#L830)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Rulonni order va apparatga bog‘lash](../operations/08-material-topshirish.md#link)

**Obyektlar** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REQUEST-001](../operations/08-material-topshirish.md#cr-request-001) | P1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REQUEST-002](../operations/08-material-topshirish.md#cr-request-002) | A1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REQUEST-003](../operations/08-material-topshirish.md#cr-request-003) | A1 → P2 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-REQUEST-004](../operations/08-material-topshirish.md#cr-request-004) | A1 → D1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-REQUEST-005](../operations/08-material-topshirish.md#cr-request-005) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REQUEST-006](../operations/08-material-topshirish.md#cr-request-006) | A1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REQUEST-007](../operations/08-material-topshirish.md#cr-request-007) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REQUEST-008](../operations/08-material-topshirish.md#cr-request-008) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REQUEST-009](../operations/08-material-topshirish.md#cr-request-009) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REQUEST-010](../operations/08-material-topshirish.md#cr-request-010) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REQUEST-011](../operations/08-material-topshirish.md#cr-request-011) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-REQUEST-012](../operations/08-material-topshirish.md#cr-request-012) | A1 → P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REQUEST-013](../operations/08-material-topshirish.md#cr-request-013) | A1 → D1 → P1 | CONDITIONAL | CONDITIONAL | CONDITIONAL | UNKNOWN | COVERED |
| [CR-REQUEST-014](../operations/08-material-topshirish.md#cr-request-014) | A1 → G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REQUEST-015](../operations/08-material-topshirish.md#cr-request-015) | A1 → P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REQUEST-016](../operations/08-material-topshirish.md#cr-request-016) | A1 → P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REQUEST-017](../operations/08-material-topshirish.md#cr-request-017) | A1 → D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REQUEST-018](../operations/08-material-topshirish.md#cr-request-018) | A1 → G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REQUEST-019](../operations/08-material-topshirish.md#cr-request-019) | A1 → P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REQUEST-020](../operations/08-material-topshirish.md#cr-request-020) | A1 → P1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REQUEST-021](../operations/08-material-topshirish.md#cr-request-021) | A1 → D1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-REQUEST-022](../operations/08-material-topshirish.md#cr-request-022) | A1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-REQUEST-001

**material_taminotchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. P1 State ga olib kelgan, A tanlagan barcode lar mos.

**When** aparatchi#1 create yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — So‘rov mover_ref bo‘yicha guruhlanadi. Har mover uchun pending va 1800 soniya muddat. Hali assignment emas. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** A1 · **Avval** requester va mover alohida · **Keyin** requester o‘sha, qaror yoki harakat A1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:103](../../../src/db/tests/material_link_requests.rs#L103).

#### CR-REQUEST-002

**aparatchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. A ning so‘rovida ayni P1 mover.

**When** material_taminotchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Tanlov, eligibility va status yana tekshiriladi. Pending va dolzarb bo‘lsa faqat tanlangan assignmentlar, approved, event_sequence hamda umumiy kartalar yangilanadi. Raddagi reject qarori cancelled yozadi. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** P1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat P1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:87](../../../src/db/tests/material_link_requests.rs#L87).

#### CR-REQUEST-003

**aparatchi#1 → material_taminotchi#2** · P0 · COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Mover P1, P2 ham shu omborda ishlaydi.

**When** P2 ning shu so‘rovga can_decide huquqi tekshiriladi. Bu yerda faqat qaror funksiyasi ajratilgan.

**Then** can_decide=false. Qoidaning o‘zi bazaga yozmaydi. HTTP qarori va rollback alohida sinov talab qiladi. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#request).

Aniq dalil — [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:88](../../../src/db/tests/material_link_requests.rs#L88). Vakolat can_decide funksiyasida bajarildi. POST integratsiyasi bajarilmadi. [Bajarildi · E07](../test-coverage/runs.md).

#### CR-REQUEST-004

**aparatchi#1 → admin#1** · P0 · COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. R1 va R2 nomzodlardan faqat R1 tanlandi.

**When** admin#1 tanlangan barcode larni tasdiqlaydi.

**Then** R2 ulanmaydi. Pending va dolzarb bo‘lsa faqat tanlangan assignmentlar, approved, event_sequence hamda umumiy kartalar yangilanadi. Raddagi reject qarori cancelled yozadi. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** D1 · **Avval** requester va mover alohida · **Keyin** requester o‘sha, qaror yoki harakat D1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#request).

Aniq dalil — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:309](../../../src/db/tests/material_link_requests.rs#L309).

#### CR-REQUEST-005

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. G vakolatli, nomzodlar hali amalda.

**When** brigader#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Brigader actor bilan saqlanadi. Pending va dolzarb bo‘lsa faqat tanlangan assignmentlar, approved, event_sequence hamda umumiy kartalar yangilanadi. Raddagi reject qarori cancelled yozadi. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** G1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat G1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:86](../../../src/db/tests/material_link_requests.rs#L86).

#### CR-REQUEST-006

**aparatchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Yuqori huquq yoki aynan mover emas.

**When** tayyorlov_masteri#1 tanlangan barcode larni tasdiqlaydi.

**Then** Yaratish qaror huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#request).

Yaqin test — [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:89](../../../src/db/tests/material_link_requests.rs#L89).

#### CR-REQUEST-007

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Yuqori huquq yoki aynan mover emas.

**When** rezka_master#1 tanlangan barcode larni tasdiqlaydi.

**Then** Yaratish qaror huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#request).

Yaqin test — [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:89](../../../src/db/tests/material_link_requests.rs#L89).

#### CR-REQUEST-008

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Yuqori huquq yoki aynan mover emas.

**When** aparatchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Yaratish qaror huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#request).

Yaqin test — [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:89](../../../src/db/tests/material_link_requests.rs#L89).

#### CR-REQUEST-009

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Yuqori huquq yoki aynan mover emas.

**When** aparatchi#2 tanlangan barcode larni tasdiqlaydi.

**Then** Yaratish qaror huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#request).

Yaqin test — [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:89](../../../src/db/tests/material_link_requests.rs#L89).

#### CR-REQUEST-010

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Bir apparat, boshqa requester.

**When** aparatchi#2 Cancel yuboradi.

**Then** Bekor qila olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#request).

Yaqin test — [`material_link_permissions_and_explicit_selection` · material_link_requests.rs:91](../../../src/db/tests/material_link_requests.rs#L91).

#### CR-REQUEST-011

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Aynan requester, pending.

**When** aparatchi#1 Cancel qiladi.

**Then** cancelled, yangi assignment yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** A1 · **Avval** requester va mover alohida · **Keyin** requester o‘sha, qaror yoki harakat A1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#request).

Aniq dalil — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:474](../../../src/db/tests/material_link_requests.rs#L474).

#### CR-REQUEST-012

**aparatchi#1 → material_taminotchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. P1 qaror qabul qilgan, A1 eski kartani ochdi.

**When** aparatchi#1 id bilan o‘qiydi, so‘ng Cancel ni takrorlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Terminal holat ko‘rinadi. Cancel allaqachon qabul qilingan qarorni qaytarmasin. Terminal status saqlanadi. Assignment dublikat emas. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** A1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat A1.

**So‘rov** · `GET /v1/mobile/material-link-requests` · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:317](../../../src/db/tests/material_link_requests.rs#L317). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REQUEST-013

**aparatchi#1 → admin#1 → material_taminotchi#1** · P0 · COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. D approve va P reject bir vaqtda.

**When** admin#1 va material_taminotchi#1 qarorlari parallel yuboriladi.

**Then** Ikkalasi bitta yakuniy javobni oladi. event_sequence=2. G‘olib approve bo‘lsa tanlangan assignment, reject bo‘lsa cancelled. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** D1+P1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat D1+P1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#request).

Aniq dalil — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:442](../../../src/db/tests/material_link_requests.rs#L442).

#### CR-REQUEST-014

**aparatchi#1 → brigader#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** material_taminotchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** P1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat P1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:442](../../../src/db/tests/material_link_requests.rs#L442). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REQUEST-015

**aparatchi#1 → material_taminotchi#1 → brigader#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** brigader#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** G1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat G1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:442](../../../src/db/tests/material_link_requests.rs#L442). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REQUEST-016

**aparatchi#1 → material_taminotchi#1 → admin#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** admin#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** D1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat D1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:442](../../../src/db/tests/material_link_requests.rs#L442). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REQUEST-017

**aparatchi#1 → admin#1 → admin#2** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** admin#2 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** D2 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat D2.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:442](../../../src/db/tests/material_link_requests.rs#L442). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REQUEST-018

**aparatchi#1 → brigader#1 → brigader#2** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** brigader#2 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** G2 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat G2.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:442](../../../src/db/tests/material_link_requests.rs#L442). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REQUEST-019

**aparatchi#1 → material_taminotchi#1 → admin#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Rulon boshqa manzilga ko‘chgan yoki boshqa orderga bog‘langan.

**When** admin#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — So‘rov stale bo‘lib saqlanishi mumkin. Bu ruxsat radidan farqli terminal o‘zgarish. Yangi assignment yaratilmaydi, karta yangi statusni oladi. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** D1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat D1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:485](../../../src/db/tests/material_link_requests.rs#L485). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REQUEST-020

**aparatchi#1 → material_taminotchi#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Rulon boshqa manzilga ko‘chgan yoki boshqa orderga bog‘langan.

**When** material_taminotchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — So‘rov stale bo‘lib saqlanishi mumkin. Bu ruxsat radidan farqli terminal o‘zgarish. Yangi assignment yaratilmaydi, karta yangi statusni oladi. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** P1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat P1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:485](../../../src/db/tests/material_link_requests.rs#L485). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REQUEST-021

**aparatchi#1 → admin#1** · P0 · COVERED

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Ikki barcode dan birini saqlashda DB xato.

**When** admin#1 tanlangan barcode larni tasdiqlaydi.

**Then** Transaction bekor. Status pending, assignments 0. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#request).

Aniq dalil — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:293](../../../src/db/tests/material_link_requests.rs#L293).

#### CR-REQUEST-022

**aparatchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. 1800 soniya o‘tgan.

**When** material_taminotchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Muddati tekshiriladi. Expired so‘rov tasdiqlanmaydi. Yangisini ochish kerak. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** P1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat P1.

**So‘rov** · `POST /v1/mobile/material-link-requests`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#request).

Yaqin test — [`postgres_material_link_selection_shared_cards_and_stale_recovery` · material_link_requests.rs:479](../../../src/db/tests/material_link_requests.rs#L479).


## SELFUSE

### Ishchining mustaqil material tanlashi

**Flutter va state** · [`_read` · worker_material_use_panel.dart:134](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/worker_material_use_panel.dart#L134) · [`_scan` · worker_material_use_panel.dart:199](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/worker_material_use_panel.dart#L199) · [`useWorkerMaterial` · mobile_api_worker_material_use.dart:53](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_material_use.dart#L53) · [`workerMaterialCandidates` · mobile_api_worker_material_use.dart:32](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_material_use.dart#L32)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/worker-material-use` · `POST /v1/mobile/worker-material-use`

**Router** · [`material_routes` · material.rs:6](../../../src/http/router/mobile/admin_route_parts/material.rs#L6)

**Ruxsat** · Faqat A, worker_scope, faol va mos runtime konfiguratsiyasi, worker_material_assignment_allowed, scope, map, queue, placement_version va stock.

**ERP, domen va saqlash** · [`worker_scope` · material_link_requests.rs:53](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L53) · [`use_worker_material` · worker_material_use.rs:174](../../../src/db/postgres_production_map/worker_material_use.rs#L174) · [`worker_material_use` · worker_material_use.rs:45](../../../src/http/handlers/admin/production_maps/worker_material_use.rs#L45) · [`worker_material_use` · worker_material_use.rs:71](../../../src/http/handlers/admin/production_maps/worker_material_use.rs#L71) · [`use_worker_material` · worker_material_use.rs:53](../../../src/db/postgres_production_map/worker_material_use.rs#L53) · [`use_worker_material` · worker_material_use.rs:120](../../../src/db/postgres_production_map/worker_material_use.rs#L120) · [`use_worker_material` · worker_material_use.rs:142](../../../src/db/postgres_production_map/worker_material_use.rs#L142)

**Yaqin testlar** · [`worker_material_use_rechecks_permission_placement_dimensions_and_commits_atomically` · worker_material_use.rs:36](../../../src/db/tests/worker_material_use.rs#L36) · [`test · no button without eligible material, permission=$enabled` · worker_material_use_panel_test.dart:50](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L50) · [`test · precomputed material scan: $scenario` · worker_material_use_panel_test.dart:71](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L71)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-SELFUSE-001](../operations/08-material-topshirish.md#cr-selfuse-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-SELFUSE-002](../operations/08-material-topshirish.md#cr-selfuse-002) | A1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SELFUSE-003](../operations/08-material-topshirish.md#cr-selfuse-003) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SELFUSE-004](../operations/08-material-topshirish.md#cr-selfuse-004) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SELFUSE-005](../operations/08-material-topshirish.md#cr-selfuse-005) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SELFUSE-006](../operations/08-material-topshirish.md#cr-selfuse-006) | A1 → P1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SELFUSE-007](../operations/08-material-topshirish.md#cr-selfuse-007) | A1 → D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SELFUSE-008](../operations/08-material-topshirish.md#cr-selfuse-008) | A1 → G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SELFUSE-009](../operations/08-material-topshirish.md#cr-selfuse-009) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SELFUSE-010](../operations/08-material-topshirish.md#cr-selfuse-010) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SELFUSE-011](../operations/08-material-topshirish.md#cr-selfuse-011) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SELFUSE-012](../operations/08-material-topshirish.md#cr-selfuse-012) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SELFUSE-013](../operations/08-material-topshirish.md#cr-selfuse-013) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SELFUSE-014](../operations/08-material-topshirish.md#cr-selfuse-014) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-SELFUSE-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. Faol intake va dolzarb placement. Javob yo‘qoldi va ayni actor takrorladi.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Bitta usage event. Pending yoki preflight da bog‘lanadi. Intake mumkin bo‘lsa bitta transactionda in_use ham yoziladi. A nomzodlarni qayta o‘qiydi. Oldingi actor retry si yangi use event bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#selfuse).

Aniq dalil — [`exercise` · worker_material_use.rs:310](../../../src/db/tests/worker_material_use.rs#L310).

#### CR-SELFUSE-002

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. Hali pending.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** In_use hali qo‘yilmaydi. Assignment saqlanadi. Start alohida. A nomzodlarni qayta o‘qiydi. Oldingi actor retry si yangi use event bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`exercise` · worker_material_use.rs:200](../../../src/db/tests/worker_material_use.rs#L200).

#### CR-SELFUSE-003

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. A1 ayni barcode ni ulagan. Order va apparat mos, actor boshqacha.

**When** aparatchi#2 worker-material-use POST qiladi.

**Then** Boshqa actor uchun retry emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`exercise` · worker_material_use.rs:310](../../../src/db/tests/worker_material_use.rs#L310).

#### CR-SELFUSE-004

**material_taminotchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 ishlayotgan order yoki State da mos rulon bor. State dagi rulon boshqa profiling ko‘chirishidan keyin tanlanadi.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ayni placement_version va dolzarb stock talab etiladi. Pending yoki preflight da bog‘lanadi. Intake mumkin bo‘lsa bitta transactionda in_use ham yoziladi. A nomzodlarni qayta o‘qiydi. Oldingi actor retry si yangi use event bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`exercise` · worker_material_use.rs:175](../../../src/db/tests/worker_material_use.rs#L175).

#### CR-SELFUSE-005

**tayyorlov_masteri#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 ishlayotgan order yoki State da mos rulon bor. State dagi rulon boshqa profiling ko‘chirishidan keyin tanlanadi.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ayni placement_version va dolzarb stock talab etiladi. Pending yoki preflight da bog‘lanadi. Intake mumkin bo‘lsa bitta transactionda in_use ham yoziladi. A nomzodlarni qayta o‘qiydi. Oldingi actor retry si yangi use event bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`exercise` · worker_material_use.rs:175](../../../src/db/tests/worker_material_use.rs#L175).

#### CR-SELFUSE-006

**aparatchi#1 → material_taminotchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. P1 tanlovdan keyin joyni o‘zgartirdi.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Eski placement bekor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`exercise` · worker_material_use.rs:175](../../../src/db/tests/worker_material_use.rs#L175).

#### CR-SELFUSE-007

**aparatchi#1 → admin#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. Runtime flag yoki revision almashgan.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Stale ruxsat o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`exercise` · worker_material_use.rs:127](../../../src/db/tests/worker_material_use.rs#L127).

#### CR-SELFUSE-008

**aparatchi#1 → brigader#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. Runtime flag yoki revision almashgan.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Stale ruxsat o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`exercise` · worker_material_use.rs:127](../../../src/db/tests/worker_material_use.rs#L127).

#### CR-SELFUSE-009

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** rezka_master#1 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`worker_material_use_rechecks_permission_placement_dimensions_and_commits_atomically` · worker_material_use.rs:36](../../../src/db/tests/worker_material_use.rs#L36) · [`test · no button without eligible material, permission=$enabled` · worker_material_use_panel_test.dart:50](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L50). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SELFUSE-010

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** rezka_master#1 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`worker_material_use_rechecks_permission_placement_dimensions_and_commits_atomically` · worker_material_use.rs:36](../../../src/db/tests/worker_material_use.rs#L36) · [`test · no button without eligible material, permission=$enabled` · worker_material_use_panel_test.dart:50](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L50). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SELFUSE-011

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** rezka_master#2 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`worker_material_use_rechecks_permission_placement_dimensions_and_commits_atomically` · worker_material_use.rs:36](../../../src/db/tests/worker_material_use.rs#L36) · [`test · no button without eligible material, permission=$enabled` · worker_material_use_panel_test.dart:50](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L50). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SELFUSE-012

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** brigader#1 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`worker_material_use_rechecks_permission_placement_dimensions_and_commits_atomically` · worker_material_use.rs:36](../../../src/db/tests/worker_material_use.rs#L36) · [`test · no button without eligible material, permission=$enabled` · worker_material_use_panel_test.dart:50](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L50). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SELFUSE-013

**aparatchi#1 → admin#1** · P0 · NOT_COVERED

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** admin#1 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`worker_material_use_rechecks_permission_placement_dimensions_and_commits_atomically` · worker_material_use.rs:36](../../../src/db/tests/worker_material_use.rs#L36) · [`test · no button without eligible material, permission=$enabled` · worker_material_use_panel_test.dart:50](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L50). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SELFUSE-014

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** rezka_master#1 ishlayotgan order yoki State da mos rulon bor. Master Cut kartasini ko‘rgan. A1 shu uskunaga haqiqatan biriktirilgan.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — A1 uchun joriy material rejimi va joylashuv tekshiriladi. R1 ko‘rgani ruxsat bermaydi. Pending yoki preflight da bog‘lanadi. Intake mumkin bo‘lsa bitta transactionda in_use ham yoziladi. A nomzodlarni qayta o‘qiydi. Oldingi actor retry si yangi use event bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/worker-material-use`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#selfuse).

Yaqin test — [`worker_material_use_rechecks_permission_placement_dimensions_and_commits_atomically` · worker_material_use.rs:36](../../../src/db/tests/worker_material_use.rs#L36) · [`test · no button without eligible material, permission=$enabled` · worker_material_use_panel_test.dart:50](../../../../accord_mobile_v2/test/worker_material_use_panel_test.dart#L50). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## LAYER

### Qatlam ruloni, hisoblagich va smena

**Flutter va state** · [`_load` · layer_roll_journal.dart:125](../../../../accord_mobile_v2/lib/src/features/material_link/presentation/layer_roll_journal.dart#L125) · [`layerRollJournal` · mobile_api_layer_roll_journal.dart:116](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_layer_roll_journal.dart#L116)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Router** · [`material_routes` · material.rs:3](../../../src/http/router/mobile/admin_route_parts/material.rs#L3)

**Ruxsat** · A amaldagi apparatda. can_mount uchun active, worker_ref va order/stage nazorati mos. can_close uchun joriy run va berilgan A. D/G faqat GET.

**ERP, domen va saqlash** · [`journal_tx` · layer_roll_readings.rs:279](../../../src/db/postgres_production_map/layer_roll_readings.rs#L279) · [`layer_roll_journal` · layer_roll_readings.rs:346](../../../src/db/postgres_production_map/layer_roll_readings.rs#L346) · [`layer_roll_readings` · layer_roll_readings.rs:21](../../../src/http/handlers/admin/production_maps/layer_roll_readings.rs#L21) · [`readings_tx` · layer_roll_readings.rs:161](../../../src/db/postgres_production_map/layer_roll_readings.rs#L161) · [`layer_roll_journal` · layer_roll_readings.rs:322](../../../src/db/postgres_production_map/layer_roll_readings.rs#L322) · [`layer_roll_journal` · layer_roll_readings.rs:395](../../../src/db/postgres_production_map/layer_roll_readings.rs#L395) · [`SQL · 0217_layer_roll_readings` · 0217_layer_roll_readings.sql:1](../../../migrations/postgres/0217_layer_roll_readings.sql#L1)

**Yaqin testlar** · [`mixed_roll_journal_postgres` · layer_roll_readings.rs:11](../../../src/http/admin_route_tests/layer_roll_readings.rs#L11) · [`test · mount, switch and close PET12 + ${second.$1}${second.$2}` · layer_roll_journal_test.dart:109](../../../../accord_mobile_v2/test/layer_roll_journal_test.dart#L109)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-LAYER-001](../operations/08-material-topshirish.md#cr-layer-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-LAYER-002](../operations/08-material-topshirish.md#cr-layer-002) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAYER-003](../operations/08-material-topshirish.md#cr-layer-003) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAYER-004](../operations/08-material-topshirish.md#cr-layer-004) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAYER-005](../operations/08-material-topshirish.md#cr-layer-005) | A1 → A2 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAYER-006](../operations/08-material-topshirish.md#cr-layer-006) | A1 → G1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAYER-007](../operations/08-material-topshirish.md#cr-layer-007) | A1 → D1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-LAYER-008](../operations/08-material-topshirish.md#cr-layer-008) | A1 → D1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-LAYER-009](../operations/08-material-topshirish.md#cr-layer-009) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAYER-010](../operations/08-material-topshirish.md#cr-layer-010) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAYER-011](../operations/08-material-topshirish.md#cr-layer-011) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAYER-012](../operations/08-material-topshirish.md#cr-layer-012) | A1 → D1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-LAYER-013](../operations/08-material-topshirish.md#cr-layer-013) | A1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-LAYER-014](../operations/08-material-topshirish.md#cr-layer-014) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-LAYER-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Faol egasi PET dan OPP ga o‘tdi, takroriy switch bir xil, keyin yopdi.

**When** aparatchi#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** 6000000 va 4000000 mm. Yangi revision va actor_ref yoziladi. Mount yoki switch uchun barcode, yopishda null. Sarflangan metr hisoblagich farqidan. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#layer).

Aniq dalil — [`exercise` · layer_roll_readings.rs:164](../../../src/http/admin_route_tests/layer_roll_readings.rs#L164).

#### CR-LAYER-002

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Ochiq rulon, bir xil apparatga biriktirilgan almashtiruvchi.

**When** aparatchi#2 oxirgi qiymat bilan barcode=null yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Kod izohida almashtiruvchi yakuniy hisobni kirita oladi. Yangi revision va actor_ref yoziladi. Mount yoki switch uchun barcode, yopishda null. Sarflangan metr hisoblagich farqidan. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`exercise` · layer_roll_readings.rs:164](../../../src/http/admin_route_tests/layer_roll_readings.rs#L164).

#### CR-LAYER-003

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. A1 aktiv egasi. A2 o‘rnatish yoki switch yuboradi.

**When** aparatchi#2 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** can_mount=false. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`exercise` · layer_roll_readings.rs:114](../../../src/http/admin_route_tests/layer_roll_readings.rs#L114).

#### CR-LAYER-004

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Ayni revision, barcode va qiymat, ammo actor_ref boshqa.

**When** aparatchi#2 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Retry tan olinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`exercise` · layer_roll_readings.rs:140](../../../src/http/admin_route_tests/layer_roll_readings.rs#L140).

#### CR-LAYER-005

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. A2 yakuniy hisobni yozgan. A1 eski observation ni aynan takrorlaydi.

**When** aparatchi#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Avvalgi revision dagi barcode, counter va actor_ref bir xil bo‘lsa faqat o‘qish. Tarix o‘zgarmaydi. Mos kelmasa stale. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`exercise` · layer_roll_readings.rs:140](../../../src/http/admin_route_tests/layer_roll_readings.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAYER-006

**aparatchi#1 → brigader#1 → aparatchi#2** · P0 · NOT_COVERED · [Q21](../open-questions/README.md#q21)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Run frozen, oldindan ochiq rulon. A2 ham biriktirilgan.

**When** aparatchi#2 null barcode bilan yopadi.

**Then** Biznes qarori ochiq (Q21). Tekshiriladigan kod natijasi — can_close da frozen taqiqlanmagan. Yangi revision va actor_ref yoziladi. Mount yoki switch uchun barcode, yopishda null. Sarflangan metr hisoblagich farqidan. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q21. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`mixed_roll_journal_postgres` · layer_roll_readings.rs:11](../../../src/http/admin_route_tests/layer_roll_readings.rs#L11) · [`test · mount, switch and close PET12 + ${second.$1}${second.$2}` · layer_roll_journal_test.dart:109](../../../../accord_mobile_v2/test/layer_roll_journal_test.dart#L109). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAYER-007

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · NOT_COVERED · [Q21](../open-questions/README.md#q21)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Run frozen, oldindan ochiq rulon. A2 ham biriktirilgan.

**When** aparatchi#2 null barcode bilan yopadi.

**Then** Biznes qarori ochiq (Q21). Tekshiriladigan kod natijasi — can_close da frozen taqiqlanmagan. Yangi revision va actor_ref yoziladi. Mount yoki switch uchun barcode, yopishda null. Sarflangan metr hisoblagich farqidan. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q21. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`mixed_roll_journal_postgres` · layer_roll_readings.rs:11](../../../src/http/admin_route_tests/layer_roll_readings.rs#L11) · [`test · mount, switch and close PET12 + ${second.$1}${second.$2}` · layer_roll_journal_test.dart:109](../../../../accord_mobile_v2/test/layer_roll_journal_test.dart#L109). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-LAYER-008

**aparatchi#1 → admin#1** · P0 · COVERED

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Admin yozmoqchi.

**When** admin#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#layer).

Aniq dalil — [`exercise` · layer_roll_readings.rs:117](../../../src/http/admin_route_tests/layer_roll_readings.rs#L117).

#### CR-LAYER-009

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. G/R yozuvchi emas yoki A tegishli apparatga biriktirilmagan.

**When** brigader#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Uskuna va rol to‘siqlari. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`exercise` · layer_roll_readings.rs:125](../../../src/http/admin_route_tests/layer_roll_readings.rs#L125).

#### CR-LAYER-010

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. G/R yozuvchi emas yoki A tegishli apparatga biriktirilmagan.

**When** rezka_master#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Uskuna va rol to‘siqlari. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`exercise` · layer_roll_readings.rs:125](../../../src/http/admin_route_tests/layer_roll_readings.rs#L125).

#### CR-LAYER-011

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 hisoblagichli run da qatlamga rulon o‘rnatgan. G/R yozuvchi emas yoki A tegishli apparatga biriktirilmagan.

**When** aparatchi#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Uskuna va rol to‘siqlari. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`exercise` · layer_roll_readings.rs:125](../../../src/http/admin_route_tests/layer_roll_readings.rs#L125).

#### CR-LAYER-012

**aparatchi#1 → admin#1** · P0 · COVERED

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. History rejimi.

**When** admin#1 tarixni o‘qiydi.

**Then** can_mount=false. Read-only, o‘lchovlar, mikron va sarflangan mm qaytadi. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#layer).

Aniq dalil — [`exercise` · layer_roll_readings.rs:175](../../../src/http/admin_route_tests/layer_roll_readings.rs#L175).

#### CR-LAYER-013

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. History rejimi.

**When** brigader#1 tarixni o‘qiydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — G uchun GET ruxsatli. Read-only. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q45. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`exercise` · layer_roll_readings.rs:175](../../../src/http/admin_route_tests/layer_roll_readings.rs#L175).

#### CR-LAYER-014

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Rulon ochiq, session ni tugatish.

**When** aparatchi#1 hisoblagichni yopmasdan run ni yakunlaydi.

**Then** mini_layer_roll_counter_open DB cheklovi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#layer).

Yaqin test — [`exercise` · layer_roll_readings.rs:157](../../../src/http/admin_route_tests/layer_roll_readings.rs#L157).
