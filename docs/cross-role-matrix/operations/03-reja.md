# Reja

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Kutilayotgan orderni ochish va ishlab chiqarishga uzatish](../operations/03-reja.md#order) | 21 | 1 | 0 | 20 | 0 | 0 | 1 |
| [Production Map saqlash va tahrir](../operations/03-reja.md#map) | 24 | 1 | 6 | 17 | 0 | 0 | 1 |
| [Pending Move va batch ko‘chirish](../operations/03-reja.md#move) | 18 | 0 | 6 | 12 | 0 | 0 | 0 |
| [Navbatni tartiblash va siyosat](../operations/03-reja.md#queue) | 27 | 2 | 13 | 12 | 0 | 0 | 2 |
| [Quvvat, tanaffus va band vaqt](../operations/03-reja.md#capacity) | 26 | 0 | 6 | 20 | 0 | 0 | 0 |
| [Rezka yorlig‘i, tara rejimi va bosma tomoni](../operations/03-reja.md#rezset) | 12 | 2 | 2 | 8 | 0 | 0 | 2 |
| [Rezka kadrini o‘qish, yozish va qayta yuklash](../operations/03-reja.md#rezframe) | 16 | 0 | 0 | 16 | 0 | 0 | 0 |
| [Roll Complete va waste chegarasi](../operations/03-reja.md#roll) | 8 | 0 | 1 | 7 | 0 | 0 | 0 |
| [Rezka astatka va hisobot takrori](../operations/03-reja.md#astatka) | 15 | 2 | 0 | 13 | 0 | 0 | 2 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## ORDER

### Kutilayotgan orderni ochish va ishlab chiqarishga uzatish

**Flutter va state** · [`_saveMap` · map_definition.dart:148](../../../../accord_mobile_v2/lib/src/features/production/presentation/map_editor/map_definition.dart#L148) · [`_openOrderFromSavedMap` · order_actions.dart:84](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/order_actions.dart#L84) · [`adminSaveProductionMapWithOrder` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart:399](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L399) · [`pendingOrders` · mobile_api_pending_orders.dart:34](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_pending_orders.dart#L34) · [`adminAutoOpenProductionMap` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart:486](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L486) · [`pendingOrderDetail` · mobile_api_admin_order_page.dart:772](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_page.dart#L772) · [`pendingOrderImage` · mobile_api_pending_orders.dart:46](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_pending_orders.dart#L46) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77)

**Amal va bog‘liq API yo‘llari** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open` · `GET /v1/mobile/admin/pending-orders` · `GET /v1/mobile/admin/pending-orders/image` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:54](../../../src/http/router/mobile/admin_route_parts/production.rs#L54) · [`production_routes` · production.rs:58](../../../src/http/router/mobile/admin_route_parts/production.rs#L58) · [`production_routes` · production.rs:20](../../../src/http/router/mobile/admin_route_parts/production.rs#L20) · [`production_routes` · production.rs:24](../../../src/http/router/mobile/admin_route_parts/production.rs#L24) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · D, G yoki S uchun tegishli production.order.create/edit yoki production.map.edit. Har birida usul va marshrut alohida tekshiriladi.

**ERP, domen va saqlash** · [`allows` · sales.rs:119](../../../src/http/router/mobile/sales.rs#L119) · [`production_map_save_with_order` · part_01.rs:370](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L370) · [`production_map_save_with_order` · part_01.rs:364](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L364) · [`production_map_auto_open` · part_01.rs:389](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L389) · [`save_production_map_with_order` · save_production_map_with_order.rs:14](../../../src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs#L14) · [`save_production_map_with_order` · save_production_map_with_order.rs:252](../../../src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs#L252) · [`save_production_map_with_order` · save_production_map_with_order.rs:302](../../../src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs#L302) · [`pending_orders` · pending_orders.rs:26](../../../src/http/handlers/admin/pending_orders.rs#L26) · [`save_production_map_with_order` · save_production_map_with_order.rs:37](../../../src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs#L37) · [`complete_pending_order` · production_maps_pending_order.rs:13](../../../src/http/handlers/admin/production_maps_pending_order.rs#L13) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139) · [`list` · pending_orders.rs:52](../../../src/db/postgres_production_map/pending_orders.rs#L52) · [`complete` · pending_orders.rs:88](../../../src/db/postgres_production_map/pending_orders.rs#L88)

**Yaqin testlar** · [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139) · [`production_map_auto_open_reuses_automatic_routing_and_saves_order` · production_map_save_order.rs:298](../../../src/http/admin_route_tests/production_map_save_order.rs#L298) · [`production_map_save_with_order_rolls_back_map_when_template_store_fails` · production_map_save_order.rs:1368](../../../src/http/admin_route_tests/production_map_save_order.rs#L1368) · [`pending_orders_deny_workers_list_image_and_completion` · pending_orders.rs:13](../../../src/http/admin_route_tests/pending_orders.rs#L13) · [`pending_orders_postgres_atomic_completion_and_worker_isolation` · pending_orders.rs:49](../../../src/http/admin_route_tests/pending_orders.rs#L49) · [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:31](../../../src/http/admin_route_tests/sales_permissions.rs#L31)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Start va bandlik](../operations/01-sessiya.md#start)

**Obyektlar** · map va revision, order_id, sequence, scheduling, Cut cycle va kadrlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-ORDER-001](../operations/03-reja.md#cr-order-001) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-002](../operations/03-reja.md#cr-order-002) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-003](../operations/03-reja.md#cr-order-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-004](../operations/03-reja.md#cr-order-004) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-005](../operations/03-reja.md#cr-order-005) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-006](../operations/03-reja.md#cr-order-006) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-007](../operations/03-reja.md#cr-order-007) | S1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-008](../operations/03-reja.md#cr-order-008) | S1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-009](../operations/03-reja.md#cr-order-009) | D1 → S1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-010](../operations/03-reja.md#cr-order-010) | G1 → S1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-011](../operations/03-reja.md#cr-order-011) | S1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-012](../operations/03-reja.md#cr-order-012) | S1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-013](../operations/03-reja.md#cr-order-013) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-014](../operations/03-reja.md#cr-order-014) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-015](../operations/03-reja.md#cr-order-015) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-016](../operations/03-reja.md#cr-order-016) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-017](../operations/03-reja.md#cr-order-017) | S1 → D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-018](../operations/03-reja.md#cr-order-018) | S1 → G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-019](../operations/03-reja.md#cr-order-019) | D1 → G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-020](../operations/03-reja.md#cr-order-020) | G1 → D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ORDER-021](../operations/03-reja.md#cr-order-021) | S1 → S1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |

#### CR-ORDER-001

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** admin#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-002

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** admin#2 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-003

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** brigader#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-004

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** admin#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-005

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** brigader#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-006

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** brigader#2 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-007

**sales_manager#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** brigader#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-008

**sales_manager#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** admin#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-009

**admin#1 → sales_manager#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** sales_manager#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-010

**brigader#1 → sales_manager#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 da tasdiqlangan hisob yoki pending order mavjud. Kirish yozuvi joriy, template va order doirasi mos bo‘lishi shart.

**When** sales_manager#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ko‘rinadigan hisobning o‘zi yozish yoki boshqa muallifning pending yozuvini tahrirlash vakolatini isbotlamaydi. Yangi order va xarita bog‘lanadi. Pending manbasi qayta tekshiriladi. Navbatga kirgan order hali faol ish emas. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-011

**sales_manager#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** sales_manager#1 da tasdiqlangan hisob yoki pending order mavjud. Standart operator pending yozuvni mustaqil ochmoqchi.

**When** aparatchi#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Apparatus queue huquqi order yaratishga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-012

**sales_manager#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** sales_manager#1 da tasdiqlangan hisob yoki pending order mavjud. Standart operator pending yozuvni mustaqil ochmoqchi.

**When** rezka_master#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Apparatus queue huquqi order yaratishga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-013

**admin#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** admin#1 da tasdiqlangan hisob yoki pending order mavjud. Standart operator pending yozuvni mustaqil ochmoqchi.

**When** aparatchi#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Apparatus queue huquqi order yaratishga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-014

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 da tasdiqlangan hisob yoki pending order mavjud. Standart operator pending yozuvni mustaqil ochmoqchi.

**When** rezka_master#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Apparatus queue huquqi order yaratishga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-015

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** brigader#1 da tasdiqlangan hisob yoki pending order mavjud. Standart operator pending yozuvni mustaqil ochmoqchi.

**When** aparatchi#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Apparatus queue huquqi order yaratishga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-016

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** brigader#1 da tasdiqlangan hisob yoki pending order mavjud. Standart operator pending yozuvni mustaqil ochmoqchi.

**When** rezka_master#1 shu yozuvdan with-order yoki yaroqli auto-open orqali ishlab chiqarish buyurtmasini ochadi.

**Then** Apparatus queue huquqi order yaratishga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-017

**sales_manager#1 → admin#1 → aparatchi#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 da tasdiqlangan hisob yoki pending order mavjud. Birinchi bosqich haqiqatan shu operatorga tegishli, R faqat Cut.

**When** admin#1 order ochadi, aparatchi#1 yangi navbatdan ishni boshlaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Order ochish va Start ikki mustaqil amal. Order muallifi va operator ajratiladi. Scope va resurslar mos bo‘lsa yangi session aparatchi#1 da. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-018

**sales_manager#1 → brigader#1 → rezka_master#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 da tasdiqlangan hisob yoki pending order mavjud. Birinchi bosqich haqiqatan shu operatorga tegishli, R faqat Cut.

**When** brigader#1 order ochadi, rezka_master#1 yangi navbatdan ishni boshlaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Order ochish va Start ikki mustaqil amal. Order muallifi va operator ajratiladi. Scope va resurslar mos bo‘lsa yangi session rezka_master#1 da. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-019

**admin#1 → brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 da tasdiqlangan hisob yoki pending order mavjud. Birinchi bosqich haqiqatan shu operatorga tegishli, R faqat Cut.

**When** brigader#1 order ochadi, aparatchi#1 yangi navbatdan ishni boshlaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Order ochish va Start ikki mustaqil amal. Order muallifi va operator ajratiladi. Scope va resurslar mos bo‘lsa yangi session aparatchi#1 da. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-020

**brigader#1 → admin#1 → rezka_master#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 da tasdiqlangan hisob yoki pending order mavjud. Birinchi bosqich haqiqatan shu operatorga tegishli, R faqat Cut.

**When** admin#1 order ochadi, rezka_master#1 yangi navbatdan ishni boshlaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Order ochish va Start ikki mustaqil amal. Order muallifi va operator ajratiladi. Scope va resurslar mos bo‘lsa yangi session rezka_master#1 da. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order` · `POST /v1/mobile/admin/production-maps/auto-open` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#order).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`production_map_save_with_order_saves_map_and_template` · production_map_save_order.rs:139](../../../src/http/admin_route_tests/production_map_save_order.rs#L139). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ORDER-021

**sales_manager#1 → sales_manager#1** · P1 · COVERED

**Given** sales_manager#1 da tasdiqlangan hisob yoki pending order mavjud. S1 ishlab chiqarishga uzatiladigan yangi zakazni xarita bilan birga yaratadi.

**When** S1 with-order PUT qiladi.

**Then** Javobda saqlangan xarita qaytadi. Buyurtma va map saqlanadi. S1 shu yozuvni GET bilan ko‘radi. Navbat ijrosi alohida vakolat. Biriktirilgan operator faqat amaldagi navbat va materiallar ruxsat bersa Start qiladi.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/with-order`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#order).

Aniq dalil — [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:31](../../../src/http/admin_route_tests/sales_permissions.rs#L31). [Bajarildi · E18](../test-coverage/runs.md).


## MAP

### Production Map saqlash va tahrir

**Flutter va state** · [`_saveMap` · map_definition.dart:180](../../../../accord_mobile_v2/lib/src/features/production/presentation/map_editor/map_definition.dart#L180) · [`_saveOpenedOrder` · order_calculator_screen.dart:254](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/order_calculator_screen.dart#L254) · [`route_capabilities` · route_capabilities.dart:159](../../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L159) · [`adminEditMapFlexoLak` · mobile_api_opened_order_edit.dart:173](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L173) · [`adminProductionMaps` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart:61](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L61) · [`adminProductionMap` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart:124](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L124) · [`adminOpenedOrderEditSource` · mobile_api_opened_order_edit.dart:216](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L216)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps` · `PUT /v1/mobile/admin/production-maps` · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Router** · [`production_routes` · production.rs:26](../../../src/http/router/mobile/admin_route_parts/production.rs#L26) · [`production_routes` · production.rs:21](../../../src/http/router/mobile/admin_route_parts/production.rs#L21)

**Ruxsat** · D, G yoki S uchun tegishli production.order.create/edit yoki production.map.edit. Har birida usul va marshrut alohida tekshiriladi.

**ERP, domen va saqlash** · [`allows` · sales.rs:127](../../../src/http/router/mobile/sales.rs#L127) · [`production_maps` · part_01.rs:290](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L290) · [`production_map_order_edit` · production_maps_order_edit.rs:198](../../../src/http/handlers/admin/production_maps_order_edit.rs#L198) · [`production_maps` · part_01.rs:193](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L193) · [`production_maps` · part_01.rs:273](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L273) · [`save_map_edit` · next_order_number.rs:337](../../../src/core/production_map/catalog/service_parts/next_order_number.rs#L337) · [`validate_locked_stages` · map_edit.rs:157](../../../src/core/production_map/map_edit.rs#L157) · [`production_map_order_edit` · production_maps_order_edit.rs:112](../../../src/http/handlers/admin/production_maps_order_edit.rs#L112) · [`production_map_order_edit` · production_maps_order_edit.rs:192](../../../src/http/handlers/admin/production_maps_order_edit.rs#L192) · [`production_map_order_edit` · production_maps_order_edit.rs:268](../../../src/http/handlers/admin/production_maps_order_edit.rs#L268) · [`validate_material_edit` · order_edit.rs:100](../../../src/core/order_edit.rs#L100) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139)

**Yaqin testlar** · [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140) · [`completed_session_locks_stage_even_without_queue_state` · map_edit.rs:192](../../../src/core/production_map/tests/map_edit.rs#L192) · [`order_edit_route_authorization_stale_form_and_existing_order_update` · order_edit.rs:142](../../../src/http/admin_route_tests/order_edit.rs#L142) · [`sales_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:147](../../../src/http/admin_route_tests/order_edit.rs#L147) · [`brigader_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:152](../../../src/http/admin_route_tests/order_edit.rs#L152) · [`test · opened order material restrictions round trip with the exact snapshot` · opened_order_edit_api_test.dart:75](../../../../accord_mobile_v2/test/opened_order_edit_api_test.dart#L75) · [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:31](../../../src/http/admin_route_tests/sales_permissions.rs#L31)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · map va revision, order_id, sequence, scheduling, Cut cycle va kadrlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-MAP-001](../operations/03-reja.md#cr-map-001) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-002](../operations/03-reja.md#cr-map-002) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-003](../operations/03-reja.md#cr-map-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-004](../operations/03-reja.md#cr-map-004) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-005](../operations/03-reja.md#cr-map-005) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-006](../operations/03-reja.md#cr-map-006) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-007](../operations/03-reja.md#cr-map-007) | S1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-008](../operations/03-reja.md#cr-map-008) | S1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-009](../operations/03-reja.md#cr-map-009) | D1 → S1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-010](../operations/03-reja.md#cr-map-010) | G1 → S1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-011](../operations/03-reja.md#cr-map-011) | A1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MAP-012](../operations/03-reja.md#cr-map-012) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MAP-013](../operations/03-reja.md#cr-map-013) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MAP-014](../operations/03-reja.md#cr-map-014) | R1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MAP-015](../operations/03-reja.md#cr-map-015) | R1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MAP-016](../operations/03-reja.md#cr-map-016) | R1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MAP-017](../operations/03-reja.md#cr-map-017) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-018](../operations/03-reja.md#cr-map-018) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-019](../operations/03-reja.md#cr-map-019) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-020](../operations/03-reja.md#cr-map-020) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-021](../operations/03-reja.md#cr-map-021) | D1 → G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-022](../operations/03-reja.md#cr-map-022) | G1 → D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-023](../operations/03-reja.md#cr-map-023) | S1 → D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MAP-024](../operations/03-reja.md#cr-map-024) | S1 → S1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |

#### CR-MAP-001

**admin#1 → admin#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** admin#1 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-002

**admin#1 → admin#2** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** admin#2 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-003

**admin#1 → brigader#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** brigader#1 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-004

**brigader#1 → admin#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** admin#1 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-005

**brigader#1 → brigader#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** brigader#1 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-006

**brigader#1 → brigader#2** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** brigader#2 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-007

**sales_manager#1 → brigader#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** brigader#1 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-008

**sales_manager#1 → admin#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** admin#1 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-009

**admin#1 → sales_manager#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** sales_manager#1 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-010

**brigader#1 → sales_manager#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Kelajakdagi hali boshlanmagan bosqich. S uchun mavjud combo va ruxsat shart.

**When** sales_manager#1 tahrirni PUT qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Faqat o‘zgartirishga ochiq occurrence va mos versiya. Faqat ruxsat etilgan qismlar saqlanadi. Tarixiy bosqich va WIP yo‘li saqlanishi tekshiriladi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-011

**aparatchi#1 → sales_manager#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Operator bu stage’ni boshlagan yoki Completed yozuvi saqlangan, hatto queue satri yo‘q.

**When** sales_manager#1 tahrirni PUT qiladi.

**Then** Aynan shu bosqichni almashtirish bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`completed_session_locks_stage_even_without_queue_state` · map_edit.rs:192](../../../src/core/production_map/tests/map_edit.rs#L192).

#### CR-MAP-012

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Operator bu stage’ni boshlagan yoki Completed yozuvi saqlangan, hatto queue satri yo‘q.

**When** admin#1 tahrirni PUT qiladi.

**Then** Aynan shu bosqichni almashtirish bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`completed_session_locks_stage_even_without_queue_state` · map_edit.rs:192](../../../src/core/production_map/tests/map_edit.rs#L192).

#### CR-MAP-013

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Operator bu stage’ni boshlagan yoki Completed yozuvi saqlangan, hatto queue satri yo‘q.

**When** brigader#1 tahrirni PUT qiladi.

**Then** Aynan shu bosqichni almashtirish bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`completed_session_locks_stage_even_without_queue_state` · map_edit.rs:192](../../../src/core/production_map/tests/map_edit.rs#L192).

#### CR-MAP-014

**rezka_master#1 → sales_manager#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Operator bu stage’ni boshlagan yoki Completed yozuvi saqlangan, hatto queue satri yo‘q.

**When** sales_manager#1 tahrirni PUT qiladi.

**Then** Aynan shu bosqichni almashtirish bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`completed_session_locks_stage_even_without_queue_state` · map_edit.rs:192](../../../src/core/production_map/tests/map_edit.rs#L192).

#### CR-MAP-015

**rezka_master#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Operator bu stage’ni boshlagan yoki Completed yozuvi saqlangan, hatto queue satri yo‘q.

**When** admin#1 tahrirni PUT qiladi.

**Then** Aynan shu bosqichni almashtirish bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`completed_session_locks_stage_even_without_queue_state` · map_edit.rs:192](../../../src/core/production_map/tests/map_edit.rs#L192).

#### CR-MAP-016

**rezka_master#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Operator bu stage’ni boshlagan yoki Completed yozuvi saqlangan, hatto queue satri yo‘q.

**When** brigader#1 tahrirni PUT qiladi.

**Then** Aynan shu bosqichni almashtirish bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`completed_session_locks_stage_even_without_queue_state` · map_edit.rs:192](../../../src/core/production_map/tests/map_edit.rs#L192).

#### CR-MAP-017

**admin#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** admin#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Oddiy operator xaritani PUT qilmoqchi.

**When** aparatchi#1 tahrirni PUT qiladi.

**Then** Ijro huquqi xaritani saqlash huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-018

**admin#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** admin#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Oddiy operator xaritani PUT qilmoqchi.

**When** rezka_master#1 tahrirni PUT qiladi.

**Then** Ijro huquqi xaritani saqlash huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-019

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** brigader#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Oddiy operator xaritani PUT qilmoqchi.

**When** aparatchi#1 tahrirni PUT qiladi.

**Then** Ijro huquqi xaritani saqlash huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-020

**brigader#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** brigader#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Oddiy operator xaritani PUT qilmoqchi.

**When** rezka_master#1 tahrirni PUT qiladi.

**Then** Ijro huquqi xaritani saqlash huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-021

**admin#1 → brigader#1 → admin#1** · P0 · NOT_COVERED

**Given** admin#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Ikkinchi shaxs order-edit yozgan, eski revision va oldingi combo qolgan.

**When** admin#1 eski order-edit bazasi bilan PUT qiladi.

**Then** Stale tahrir keyingi holatni bosmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-022

**brigader#1 → admin#1 → brigader#1** · P0 · NOT_COVERED

**Given** brigader#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Ikkinchi shaxs order-edit yozgan, eski revision va oldingi combo qolgan.

**When** brigader#1 eski order-edit bazasi bilan PUT qiladi.

**Then** Stale tahrir keyingi holatni bosmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-023

**sales_manager#1 → admin#1 → brigader#1** · P0 · NOT_COVERED

**Given** sales_manager#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. Ikkinchi shaxs order-edit yozgan, eski revision va oldingi combo qolgan.

**When** brigader#1 eski order-edit bazasi bilan PUT qiladi.

**Then** Stale tahrir keyingi holatni bosmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#map).

Yaqin test — [`started_stage_is_immutable_but_future_stage_can_be_replaced` · map_edit.rs:75](../../../src/core/production_map/tests/map_edit.rs#L75) · [`map_edit_locks_a_started_occurrence_and_keeps_legacy_fallback` · map_edit.rs:140](../../../src/core/production_map/tests/map_edit.rs#L140). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MAP-024

**sales_manager#1 → sales_manager#1** · P0 · COVERED

**Given** sales_manager#1 ochgan xarita, uskuna occurrence va oldingi versiya ma’lum. S1 o‘zi yaratgan xaritada ruxsatli reja maydonini yangilaydi.

**When** sales_manager#1 tahrirni PUT qiladi.

**Then** Yangi GET ham ochiq. O‘zgargan xarita saqlanadi. S1 ga Start huquqi qo‘shilmaydi. Yangi revision bilan navbat va material yo‘nalishini qayta o‘qish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#map).

Aniq dalil — [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:45](../../../src/http/admin_route_tests/sales_permissions.rs#L45). [Bajarildi · E18](../test-coverage/runs.md).


## MOVE

### Pending Move va batch ko‘chirish

**Flutter va state** · [`_performOrdersBetweenApparatusMove` · move_state.dart:713](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/transfer/move_state.dart#L713) · [`_drainSequenceMoves` · move_state.dart:386](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/transfer/move_state.dart#L386) · [`adminMoveProductionMapOrder` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:404](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L404) · [`adminMoveProductionMapOrdersBatch` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart:609](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart#L609)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Router** · [`production_routes` · production.rs:118](../../../src/http/router/mobile/admin_route_parts/production.rs#L118) · [`production_routes` · production.rs:122](../../../src/http/router/mobile/admin_route_parts/production.rs#L122)

**Ruxsat** · AdminAccess yoki ProductionMapManage. Standart D va G. S xaritani ko‘rishi bilan boshqaruvni olmaydi.

**ERP, domen va saqlash** · [`production_map_move_batch` · move_run.rs:3](../../../src/http/handlers/admin/production_maps/move_run.rs#L3) · [`production_map_move` · move_run.rs:73](../../../src/http/handlers/admin/production_maps/move_run.rs#L73) · [`ensure_normal_map_move_is_pending` · service.rs:410](../../../src/core/production_map/transfer/service.rs#L410) · [`move_apparatus_batch` · validate_and_normalize_map_apparatus.rs:82](../../../src/core/production_map/catalog/service_parts/validate_and_normalize_map_apparatus.rs#L82) · [`persist_pending_move_maps` · validate_and_normalize_map_apparatus.rs:230](../../../src/core/production_map/catalog/service_parts/validate_and_normalize_map_apparatus.rs#L230) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139)

**Yaqin testlar** · [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206) · [`pending_move_rejects_live_session_even_if_queue_row_is_missing` · pending_move.rs:227](../../../src/core/production_map/tests/pending_move.rs#L227) · [`pending_move_rejects_stale_queue_without_changing_maps_or_sequences` · pending_move.rs:256](../../../src/core/production_map/tests/pending_move.rs#L256) · [`pending_move_persists_tail_after_all_existing_target_orders` · pending_move.rs:159](../../../src/core/production_map/tests/pending_move.rs#L159) · [`production_map_batch_move_is_all_or_nothing` · batch_move_advanced.rs:123](../../../src/http/admin_route_tests/batch_move_advanced.rs#L123) · [`test · pending move: HTTP sends only the selected order and canonical apparatus` · production_map_pending_move_test.dart:126](../../../../accord_mobile_v2/test/production_map_pending_move_test.dart#L126)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · map va revision, order_id, sequence, scheduling, Cut cycle va kadrlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-MOVE-001](../operations/03-reja.md#cr-move-001) | D1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-002](../operations/03-reja.md#cr-move-002) | D1 → D2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-003](../operations/03-reja.md#cr-move-003) | D1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-004](../operations/03-reja.md#cr-move-004) | G1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-005](../operations/03-reja.md#cr-move-005) | G1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-006](../operations/03-reja.md#cr-move-006) | G1 → G2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-007](../operations/03-reja.md#cr-move-007) | S1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-008](../operations/03-reja.md#cr-move-008) | S1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-009](../operations/03-reja.md#cr-move-009) | A1 → D1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-010](../operations/03-reja.md#cr-move-010) | A1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-011](../operations/03-reja.md#cr-move-011) | R1 → D1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-012](../operations/03-reja.md#cr-move-012) | R1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-MOVE-013](../operations/03-reja.md#cr-move-013) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MOVE-014](../operations/03-reja.md#cr-move-014) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MOVE-015](../operations/03-reja.md#cr-move-015) | D1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MOVE-016](../operations/03-reja.md#cr-move-016) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MOVE-017](../operations/03-reja.md#cr-move-017) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MOVE-018](../operations/03-reja.md#cr-move-018) | G1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-MOVE-001

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 orderni navbatga qo‘ygan. Pending, mos apparat va yaroqli navbat.

**When** admin#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Har bir order alohida tekshiriladi. Xarita va sequence birga yangilanadi. Mos bo‘lmagan bitta yozuv butun batchni to‘xtatadi. Yangi uskunaga biriktirilgan operator Start qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-002

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 orderni navbatga qo‘ygan. Pending, mos apparat va yaroqli navbat.

**When** admin#2 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Har bir order alohida tekshiriladi. Xarita va sequence birga yangilanadi. Mos bo‘lmagan bitta yozuv butun batchni to‘xtatadi. Yangi uskunaga biriktirilgan operator Start qiladi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-003

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 orderni navbatga qo‘ygan. Pending, mos apparat va yaroqli navbat.

**When** brigader#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Har bir order alohida tekshiriladi. Xarita va sequence birga yangilanadi. Mos bo‘lmagan bitta yozuv butun batchni to‘xtatadi. Yangi uskunaga biriktirilgan operator Start qiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-004

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 orderni navbatga qo‘ygan. Pending, mos apparat va yaroqli navbat.

**When** admin#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Har bir order alohida tekshiriladi. Xarita va sequence birga yangilanadi. Mos bo‘lmagan bitta yozuv butun batchni to‘xtatadi. Yangi uskunaga biriktirilgan operator Start qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-005

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 orderni navbatga qo‘ygan. Pending, mos apparat va yaroqli navbat.

**When** brigader#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Har bir order alohida tekshiriladi. Xarita va sequence birga yangilanadi. Mos bo‘lmagan bitta yozuv butun batchni to‘xtatadi. Yangi uskunaga biriktirilgan operator Start qiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-006

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 orderni navbatga qo‘ygan. Pending, mos apparat va yaroqli navbat.

**When** brigader#2 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Har bir order alohida tekshiriladi. Xarita va sequence birga yangilanadi. Mos bo‘lmagan bitta yozuv butun batchni to‘xtatadi. Yangi uskunaga biriktirilgan operator Start qiladi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-007

**sales_manager#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 orderni navbatga qo‘ygan. Pending, mos apparat va yaroqli navbat.

**When** admin#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Har bir order alohida tekshiriladi. Xarita va sequence birga yangilanadi. Mos bo‘lmagan bitta yozuv butun batchni to‘xtatadi. Yangi uskunaga biriktirilgan operator Start qiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-008

**sales_manager#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 orderni navbatga qo‘ygan. Pending, mos apparat va yaroqli navbat.

**When** brigader#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Har bir order alohida tekshiriladi. Xarita va sequence birga yangilanadi. Mos bo‘lmagan bitta yozuv butun batchni to‘xtatadi. Yangi uskunaga biriktirilgan operator Start qiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-009

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 orderni navbatga qo‘ygan. Paused, faol yoki oldin tugagan ish. Queue satri yo‘qligida ham sessiya bor.

**When** admin#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oddiy move aktiv ishni ko‘chirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-010

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 orderni navbatga qo‘ygan. Paused, faol yoki oldin tugagan ish. Queue satri yo‘qligida ham sessiya bor.

**When** brigader#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oddiy move aktiv ishni ko‘chirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-011

**rezka_master#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 orderni navbatga qo‘ygan. Paused, faol yoki oldin tugagan ish. Queue satri yo‘qligida ham sessiya bor.

**When** admin#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oddiy move aktiv ishni ko‘chirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-012

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 orderni navbatga qo‘ygan. Paused, faol yoki oldin tugagan ish. Queue satri yo‘qligida ham sessiya bor.

**When** brigader#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oddiy move aktiv ishni ko‘chirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#move).

Yaqin test — [`pending_move_preserves_own_preflight_and_batch_atomicity` · pending_move.rs:173](../../../src/core/production_map/tests/pending_move.rs#L173) · [`pending_move_still_rejects_started_paused_frozen_and_completed_orders` · pending_move.rs:206](../../../src/core/production_map/tests/pending_move.rs#L206). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-MOVE-013

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 orderni navbatga qo‘ygan. Operatsion move so‘rovi.

**When** aparatchi#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Savdo yo‘li harakatga ruxsat bermaydi. A va R da manage yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#move).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136).

#### CR-MOVE-014

**admin#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 orderni navbatga qo‘ygan. Operatsion move so‘rovi.

**When** rezka_master#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Savdo yo‘li harakatga ruxsat bermaydi. A va R da manage yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#move).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136).

#### CR-MOVE-015

**admin#1 → sales_manager#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 orderni navbatga qo‘ygan. Operatsion move so‘rovi.

**When** sales_manager#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Savdo yo‘li harakatga ruxsat bermaydi. A va R da manage yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#move).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136).

#### CR-MOVE-016

**brigader#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 orderni navbatga qo‘ygan. Operatsion move so‘rovi.

**When** aparatchi#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Savdo yo‘li harakatga ruxsat bermaydi. A va R da manage yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#move).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136).

#### CR-MOVE-017

**brigader#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 orderni navbatga qo‘ygan. Operatsion move so‘rovi.

**When** rezka_master#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Savdo yo‘li harakatga ruxsat bermaydi. A va R da manage yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#move).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136).

#### CR-MOVE-018

**brigader#1 → sales_manager#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 orderni navbatga qo‘ygan. Operatsion move so‘rovi.

**When** sales_manager#1 pending orderni mos apparatga move yoki move-batch bilan o‘tkazadi.

**Then** Savdo yo‘li harakatga ruxsat bermaydi. A va R da manage yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/move` · `POST /v1/mobile/admin/production-maps/move-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#move).

Yaqin test — [`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136).


## QUEUE

### Navbatni tartiblash va siyosat

**Flutter va state** · [`_drainSequenceMoves` · move_state.dart:386](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/transfer/move_state.dart#L386) · [`_settleAdminSequenceWrite` · live_orders.dart:78](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/management/live_orders.dart#L78) · [`allows` · mobile_api_admin_queue_models_declarations_part_01.dart:274](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_models_declarations_part_01.dart#L274) · [`adminUpdateApparatusQueuePolicy` · mobile_api_admin_queue_state_models_part_02.dart:261](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L261) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:21](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L21) · [`adminSaveProductionMapSequence` · mobile_api_admin_queue_state_models_part_02.dart:423](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L423) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348) · [`adminEarlyCloseProductionOrder` · mobile_api_admin_queue_state_models_part_02.dart:250](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L250) · [`adminUpdateApparatusQueuePolicy` · mobile_api_admin_queue_state_models_part_02.dart:291](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart#L291)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/sequence` · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence` · `GET /v1/mobile/admin/production-maps/queue-policies` · `PUT /v1/mobile/admin/production-maps/queue-policies`

**Router** · [`production_routes` · production.rs:138](../../../src/http/router/mobile/admin_route_parts/production.rs#L138) · [`production_routes` · production.rs:146](../../../src/http/router/mobile/admin_route_parts/production.rs#L146)

**Ruxsat** · AdminAccess yoki ProductionMapManage. Standart D va G. S xaritani ko‘rishi bilan boshqaruvni olmaydi.

**ERP, domen va saqlash** · [`production_map_sequence` · part_02.rs:263](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L263) · [`production_map_sequence` · part_02.rs:318](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L318) · [`allowed_actions_for_control` · policy.rs:40](../../../src/core/production_map/queue/policy.rs#L40) · [`first_actionable_order_id` · sequence.rs:50](../../../src/core/production_map/queue/sequence.rs#L50) · [`apply_queue_action` · actions.rs:7](../../../src/core/production_map/queue/actions.rs#L7) · [`apply_unordered_queue_action` · actions.rs:30](../../../src/core/production_map/queue/actions.rs#L30) · [`is_active` · state.rs:47](../../../src/core/production_map/queue/state.rs#L47) · [`production_map_queue_policies` · production_map_queue_policies.rs:35](../../../src/http/handlers/admin/production_maps_parts/production_map_queue_policies.rs#L35) · [`apparatus_queue_policy_records` · apparatus_sequences.rs:449](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L449) · [`apply` · sequence_move.rs:195](../../../src/core/production_map/sequence_move.rs#L195) · [`save_apparatus_sequence` · apparatus_sequences.rs:184](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L184) · [`save_apparatus_sequence` · apparatus_sequences.rs:114](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L114) · [`save_apparatus_sequence` · apparatus_sequences.rs:246](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L246) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:259](../../../migrations/postgres/0001_mini_erp_foundation.sql#L259) · [`commit_once` · sequence_move.rs:75](../../../src/db/postgres_production_map/sequence_move.rs#L75) · [`commit_once` · sequence_move.rs:156](../../../src/db/postgres_production_map/sequence_move.rs#L156) · [`commit_once` · sequence_move.rs:196](../../../src/db/postgres_production_map/sequence_move.rs#L196)

**Yaqin testlar** · [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75) · [`reorder_command_retry_is_durable_and_does_not_undo_a_later_move` · queue_reorder.rs:286](../../../src/core/production_map/tests/queue_reorder.rs#L286) · [`reorder_two_clients_with_same_version_only_one_wins` · queue_reorder.rs:320](../../../src/core/production_map/tests/queue_reorder.rs#L320) · [`strict_queue_start_and_resume_follow_the_current_sequence` · tests.rs:104](../../../src/core/production_map/queue_state/tests.rs#L104) · [`free_pick_resume_cannot_create_two_active_orders` · tests.rs:144](../../../src/core/production_map/queue_state/tests.rs#L144) · [`unordered_action_blocks_second_start_while_order_in_progress` · tests.rs:289](../../../src/core/production_map/queue_state/tests.rs#L289) · [`strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders` · temporary_pause.rs:307](../../../tests/temporary_pause.rs#L307) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487) · [`canonical_delta_when_clamped_by_active_order_never_violates_barrier` · sequence_move.rs:382](../../../src/core/production_map/sequence_move.rs#L382) · [`paused_order_moves_around_a_running_neighbor_without_crossing_its_barrier` · temporary_pause.rs:404](../../../tests/temporary_pause.rs#L404) · [`oversized_events_fall_back_and_receipt_only_moves_remain_silent` · sequence_move.rs:252](../../../src/db/postgres_production_map/sequence_move.rs#L252) · [`print_preflight_is_a_persisted_active_state_without_starting_work` · tests.rs:75](../../../src/core/production_map/queue_state/tests.rs#L75) · [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:31](../../../src/http/admin_route_tests/sales_permissions.rs#L31)

**Yozma asos** · [`temporary-order-pause` · temporary-order-pause.md:18](../../../docs/temporary-order-pause.md#L18)

**Obyektlar** · map va revision, order_id, sequence, scheduling, Cut cycle va kadrlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-QUEUE-001](../operations/03-reja.md#cr-queue-001) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-002](../operations/03-reja.md#cr-queue-002) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-003](../operations/03-reja.md#cr-queue-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-004](../operations/03-reja.md#cr-queue-004) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-005](../operations/03-reja.md#cr-queue-005) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-006](../operations/03-reja.md#cr-queue-006) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-007](../operations/03-reja.md#cr-queue-007) | D1 → D1 | CONDITIONAL | CONDITIONAL | CONDITIONAL | CONDITIONAL | COVERED |
| [CR-QUEUE-008](../operations/03-reja.md#cr-queue-008) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-009](../operations/03-reja.md#cr-queue-009) | G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-010](../operations/03-reja.md#cr-queue-010) | D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-011](../operations/03-reja.md#cr-queue-011) | G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-012](../operations/03-reja.md#cr-queue-012) | A1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-013](../operations/03-reja.md#cr-queue-013) | A1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-014](../operations/03-reja.md#cr-queue-014) | R1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-015](../operations/03-reja.md#cr-queue-015) | R1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-016](../operations/03-reja.md#cr-queue-016) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-017](../operations/03-reja.md#cr-queue-017) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-018](../operations/03-reja.md#cr-queue-018) | D1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-019](../operations/03-reja.md#cr-queue-019) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-020](../operations/03-reja.md#cr-queue-020) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-021](../operations/03-reja.md#cr-queue-021) | G1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-QUEUE-022](../operations/03-reja.md#cr-queue-022) | D1 → A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-023](../operations/03-reja.md#cr-queue-023) | G1 → A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-024](../operations/03-reja.md#cr-queue-024) | D1 → R1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-025](../operations/03-reja.md#cr-queue-025) | S1 → S1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-QUEUE-026](../operations/03-reja.md#cr-queue-026) | S1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-QUEUE-027](../operations/03-reja.md#cr-queue-027) | S1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-QUEUE-001

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. To‘siqsiz yaroqli joylar uchun.

**When** admin#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bitta o‘rin, to‘liq PUT va queue policy so‘rovlari boshqa payload oladi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-002

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. To‘siqsiz yaroqli joylar uchun.

**When** admin#2 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bitta o‘rin, to‘liq PUT va queue policy so‘rovlari boshqa payload oladi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-003

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. To‘siqsiz yaroqli joylar uchun.

**When** brigader#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bitta o‘rin, to‘liq PUT va queue policy so‘rovlari boshqa payload oladi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-004

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. To‘siqsiz yaroqli joylar uchun.

**When** admin#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bitta o‘rin, to‘liq PUT va queue policy so‘rovlari boshqa payload oladi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-005

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. To‘siqsiz yaroqli joylar uchun.

**When** brigader#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bitta o‘rin, to‘liq PUT va queue policy so‘rovlari boshqa payload oladi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-006

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. To‘siqsiz yaroqli joylar uchun.

**When** brigader#2 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bitta o‘rin, to‘liq PUT va queue policy so‘rovlari boshqa payload oladi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-007

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Ikki mijoz bir xil admin actor va bitta versiya.

**When** Ikki qurilma boshqa idempotency key bilan parallel move qiladi.

**Then** Faqat bitta buyruq commit bo‘ladi. Bittasi QueueReorderConflict. To‘rtta order saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#queue).

Aniq dalil — [`reorder_two_clients_with_same_version_only_one_wins` · queue_reorder.rs:320](../../../src/core/production_map/tests/queue_reorder.rs#L320). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-QUEUE-008

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Birinchi shaxs revisionni o‘zgartirgan. Ikkinchining move versiyasi eski.

**When** brigader#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Ikkinchi yozuv birinchi tartibni bekor qilmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_two_clients_with_same_version_only_one_wins` · queue_reorder.rs:320](../../../src/core/production_map/tests/queue_reorder.rs#L320).

#### CR-QUEUE-009

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Birinchi shaxs revisionni o‘zgartirgan. Ikkinchining move versiyasi eski.

**When** admin#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Ikkinchi yozuv birinchi tartibni bekor qilmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_two_clients_with_same_version_only_one_wins` · queue_reorder.rs:320](../../../src/core/production_map/tests/queue_reorder.rs#L320).

#### CR-QUEUE-010

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Birinchi shaxs revisionni o‘zgartirgan. Ikkinchining move versiyasi eski.

**When** admin#2 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Ikkinchi yozuv birinchi tartibni bekor qilmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_two_clients_with_same_version_only_one_wins` · queue_reorder.rs:320](../../../src/core/production_map/tests/queue_reorder.rs#L320).

#### CR-QUEUE-011

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED

**Given** brigader#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Birinchi shaxs revisionni o‘zgartirgan. Ikkinchining move versiyasi eski.

**When** brigader#2 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Ikkinchi yozuv birinchi tartibni bekor qilmasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_two_clients_with_same_version_only_one_wins` · queue_reorder.rs:320](../../../src/core/production_map/tests/queue_reorder.rs#L320).

#### CR-QUEUE-012

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Temporary paused ish pastga siljitildi.

**When** admin#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ilovadagi control yangilangach ishchi endi oldinga sakramaydi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`moved_paused_order_resumes_the_same_roll_and_invalidates_a_prepared_move` · temporary_pause.rs:375](../../../tests/temporary_pause.rs#L375) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75).

#### CR-QUEUE-013

**aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Temporary paused ish pastga siljitildi.

**When** brigader#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ilovadagi control yangilangach ishchi endi oldinga sakramaydi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`moved_paused_order_resumes_the_same_roll_and_invalidates_a_prepared_move` · temporary_pause.rs:375](../../../tests/temporary_pause.rs#L375) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75).

#### CR-QUEUE-014

**rezka_master#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Temporary paused ish pastga siljitildi.

**When** admin#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ilovadagi control yangilangach ishchi endi oldinga sakramaydi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`moved_paused_order_resumes_the_same_roll_and_invalidates_a_prepared_move` · temporary_pause.rs:375](../../../tests/temporary_pause.rs#L375) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75).

#### CR-QUEUE-015

**rezka_master#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Temporary paused ish pastga siljitildi.

**When** brigader#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ilovadagi control yangilangach ishchi endi oldinga sakramaydi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`moved_paused_order_resumes_the_same_roll_and_invalidates_a_prepared_move` · temporary_pause.rs:375](../../../tests/temporary_pause.rs#L375) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75).

#### CR-QUEUE-016

**admin#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Amaldagi profilda faqat ko‘rish yoki ijro roli.

**When** aparatchi#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Standart A, R va S sequence POST yoki PUT qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-017

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Amaldagi profilda faqat ko‘rish yoki ijro roli.

**When** rezka_master#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Standart A, R va S sequence POST yoki PUT qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-018

**admin#1 → sales_manager#1** · P1 · NOT_COVERED

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Amaldagi profilda faqat ko‘rish yoki ijro roli.

**When** sales_manager#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Standart A, R va S sequence POST yoki PUT qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-019

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** brigader#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Amaldagi profilda faqat ko‘rish yoki ijro roli.

**When** aparatchi#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Standart A, R va S sequence POST yoki PUT qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-020

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** brigader#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Amaldagi profilda faqat ko‘rish yoki ijro roli.

**When** rezka_master#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Standart A, R va S sequence POST yoki PUT qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-021

**brigader#1 → sales_manager#1** · P1 · NOT_COVERED

**Given** brigader#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Amaldagi profilda faqat ko‘rish yoki ijro roli.

**When** sales_manager#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Standart A, R va S sequence POST yoki PUT qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_respects_running_and_preflight_barriers_but_not_paused_work` · queue_reorder.rs:31](../../../src/core/production_map/tests/queue_reorder.rs#L31) · [`legacy_sequence_save_can_move_paused_print_work_without_changing_its_state` · queue_reorder.rs:75](../../../src/core/production_map/tests/queue_reorder.rs#L75). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-QUEUE-022

**admin#1 → aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Reja o‘qilgach aparatchi#1 Start qilgan.

**When** admin#1 eski versiyada o‘sha ishni siljitadi.

**Then** Aktiv bo‘lib qolgan qatordagi eski move rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_version_is_apparatus_scoped_and_freeze_or_start_invalidates_it` · queue_reorder.rs:338](../../../src/core/production_map/tests/queue_reorder.rs#L338).

#### CR-QUEUE-023

**brigader#1 → aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Reja o‘qilgach aparatchi#1 Start qilgan.

**When** brigader#1 eski versiyada o‘sha ishni siljitadi.

**Then** Aktiv bo‘lib qolgan qatordagi eski move rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_version_is_apparatus_scoped_and_freeze_or_start_invalidates_it` · queue_reorder.rs:338](../../../src/core/production_map/tests/queue_reorder.rs#L338).

#### CR-QUEUE-024

**admin#1 → rezka_master#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. Reja o‘qilgach rezka_master#1 Start qilgan.

**When** brigader#1 eski versiyada o‘sha ishni siljitadi.

**Then** Aktiv bo‘lib qolgan qatordagi eski move rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`reorder_version_is_apparatus_scoped_and_freeze_or_start_invalidates_it` · queue_reorder.rs:338](../../../src/core/production_map/tests/queue_reorder.rs#L338).

#### CR-QUEUE-025

**sales_manager#1 → sales_manager#1** · P1 · COVERED

**Given** sales_manager#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. S1 o‘z orderiga GET sequence bilan kirgan.

**When** S1 ishlar ketma-ketligini PUT orqali o‘zgartiradi.

**Then** PUT sequence 403. Bevosita queue-action ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#queue).

Aniq dalil — [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:92](../../../src/http/admin_route_tests/sales_permissions.rs#L92). [Bajarildi · E18](../test-coverage/runs.md).

#### CR-QUEUE-026

**sales_manager#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. S1 with-order yaratgan. Pending, o‘zgartiriladigan navbat.

**When** admin#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — S1 xarita muallifi bo‘lishi boshqaruvchidan queue huquqini olib qo‘ymaydi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:31](../../../src/http/admin_route_tests/sales_permissions.rs#L31).

#### CR-QUEUE-027

**sales_manager#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q40](../open-questions/README.md#q40)

**Given** sales_manager#1 ish rejasini yoki ketma-ketlikni o‘rnatgan. S1 with-order yaratgan. Pending, o‘zgartiriladigan navbat.

**When** brigader#1 sequence bo‘yicha bitta joyni yoki saqlanadigan ro‘yxatni yangilaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — S1 xarita muallifi bo‘lishi boshqaruvchidan queue huquqini olib qo‘ymaydi. Stale versiya tekshiriladi. Running va sinovdagi ish to‘siq bo‘lib qoladi. Paused ustuvorligi o‘zgaradi, rulon va owner saqlanadi. Strict sequence birinchi tugallanmagan ishni, free pick boshqa yaroqli ishni tanlashga ruxsat beradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/sequence` · `PUT /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#queue).

Yaqin test — [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:31](../../../src/http/admin_route_tests/sales_permissions.rs#L31).


## CAPACITY

### Quvvat, tanaffus va band vaqt

**Flutter va state** · [`_scheduleOrder` · admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart:247](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart#L247) · [`_cancelReservation` · admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart:279](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart#L279) · [`_addDowntime` · admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart:323](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart#L323) · [`adminSaveApparatusDowntime` · mobile_api_admin_capacity_schedule_declarations_part_02.dart:104](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L104) · [`adminScheduleApparatusOrder` · mobile_api_admin_capacity_schedule_declarations_part_02.dart:147](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L147) · [`adminScheduleApparatusOrder` · mobile_api_admin_capacity_schedule_declarations_part_02.dart:226](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L226) · [`MobileApiAdminCapacitySchedule` · mobile_api_admin_capacity_schedule_declarations_part_02.dart:23](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L23) · [`adminSaveApparatusCapacityProfile` · mobile_api_admin_capacity_schedule_declarations_part_02.dart:62](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L62) · [`adminSaveApparatusDowntime` · mobile_api_admin_capacity_schedule_declarations_part_02.dart:127](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L127) · [`adminScheduleApparatusOrder` · mobile_api_admin_capacity_schedule_declarations_part_02.dart:187](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L187) · [`adminScheduleApparatusOrder` · mobile_api_admin_capacity_schedule_declarations_part_02.dart:272](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart#L272) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/capacity` · `PUT /v1/mobile/admin/production-maps/capacity` · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:38](../../../src/http/router/mobile/admin_route_parts/production.rs#L38) · [`production_routes` · production.rs:42](../../../src/http/router/mobile/admin_route_parts/production.rs#L42) · [`production_routes` · production.rs:46](../../../src/http/router/mobile/admin_route_parts/production.rs#L46) · [`production_routes` · production.rs:50](../../../src/http/router/mobile/admin_route_parts/production.rs#L50) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · AdminAccess yoki ProductionMapManage. Standart D va G. S xaritani ko‘rishi bilan boshqaruvni olmaydi. Capacity GET uchun o‘qish huquqi ham bor.

**ERP, domen va saqlash** · [`production_map_capacity` · part_01.rs:70](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L70) · [`production_map_schedule` · part_01.rs:145](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L145) · [`production_map_schedule_cancel` · part_01.rs:174](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L174) · [`production_map_capacity` · part_01.rs:34](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L34) · [`production_map_capacity_downtime` · part_01.rs:108](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L108) · [`normalize_downtime` · service.rs:360](../../../src/core/production_map/capacity/service.rs#L360) · [`ensure_apparatus_execution_capacity` · service.rs:15](../../../src/core/production_map/capacity/service.rs#L15) · [`production_map_schedule` · part_01.rs:136](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L136) · [`schedule_apparatus_order` · service.rs:114](../../../src/core/production_map/capacity/service.rs#L114) · [`normalize_schedule_request` · service.rs:382](../../../src/core/production_map/capacity/service.rs#L382) · [`production_map_schedule_cancel` · part_01.rs:165](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L165) · [`cancel_apparatus_schedule_reservation` · service.rs:272](../../../src/core/production_map/capacity/service.rs#L272) · [`put_apparatus_downtime` · helpers.rs:51](../../../src/db/postgres_production_map/capacity/helpers.rs#L51) · [`reservations` · helpers.rs:102](../../../src/db/postgres_production_map/capacity/helpers.rs#L102)

**Yaqin testlar** · [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132) · [`queue_start_rejects_an_apparatus_during_active_downtime` · tests.rs:587](../../../src/core/production_map/capacity/tests.rs#L587) · [`active_unscheduled_execution_blocks_capacity_until_pause` · tests.rs:502](../../../src/core/production_map/capacity/tests.rs#L502) · [`scheduler_respects_setup_cleanup_finite_capacity_and_idempotency` · tests.rs:348](../../../src/core/production_map/capacity/tests.rs#L348) · [`scheduler_allows_parallel_reservations_when_capacity_is_unlimited` · tests.rs:620](../../../src/core/production_map/capacity/tests.rs#L620) · [`scheduler_selects_the_earliest_compatible_alternative_apparatus` · tests.rs:659](../../../src/core/production_map/capacity/tests.rs#L659) · [`scheduler_rejects_an_apparatus_outside_the_order_route` · tests.rs:714](../../../src/core/production_map/capacity/tests.rs#L714) · [`cancelled_reservation_releases_capacity` · tests.rs:774](../../../src/core/production_map/capacity/tests.rs#L774)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Oddiy Resume](../operations/01-sessiya.md#resume)

**Obyektlar** · map va revision, order_id, sequence, scheduling, Cut cycle va kadrlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-CAPACITY-001](../operations/03-reja.md#cr-capacity-001) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-002](../operations/03-reja.md#cr-capacity-002) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-003](../operations/03-reja.md#cr-capacity-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-004](../operations/03-reja.md#cr-capacity-004) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-005](../operations/03-reja.md#cr-capacity-005) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-006](../operations/03-reja.md#cr-capacity-006) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-007](../operations/03-reja.md#cr-capacity-007) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CAPACITY-008](../operations/03-reja.md#cr-capacity-008) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CAPACITY-009](../operations/03-reja.md#cr-capacity-009) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CAPACITY-010](../operations/03-reja.md#cr-capacity-010) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CAPACITY-011](../operations/03-reja.md#cr-capacity-011) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CAPACITY-012](../operations/03-reja.md#cr-capacity-012) | A1 → D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-013](../operations/03-reja.md#cr-capacity-013) | A1 → D1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-014](../operations/03-reja.md#cr-capacity-014) | A1 → D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-015](../operations/03-reja.md#cr-capacity-015) | A1 → G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-016](../operations/03-reja.md#cr-capacity-016) | A1 → G1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-017](../operations/03-reja.md#cr-capacity-017) | A1 → G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-018](../operations/03-reja.md#cr-capacity-018) | R1 → D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-019](../operations/03-reja.md#cr-capacity-019) | R1 → D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-020](../operations/03-reja.md#cr-capacity-020) | R1 → D1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-021](../operations/03-reja.md#cr-capacity-021) | R1 → G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-022](../operations/03-reja.md#cr-capacity-022) | R1 → G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-023](../operations/03-reja.md#cr-capacity-023) | R1 → G1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-024](../operations/03-reja.md#cr-capacity-024) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-CAPACITY-025](../operations/03-reja.md#cr-capacity-025) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-CAPACITY-026](../operations/03-reja.md#cr-capacity-026) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-CAPACITY-001

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 bilan bog‘liq uskunada rejalangan interval bor. Vaqt mos, takrorlanish va mavjud bandlik tekshiriladi.

**When** admin#1 downtime, schedule yoki schedule/cancel bilan reja holatini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bir apparatdagi ziddiyat boshqasini avtomatik band qilmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-002

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 bilan bog‘liq uskunada rejalangan interval bor. Vaqt mos, takrorlanish va mavjud bandlik tekshiriladi.

**When** admin#2 downtime, schedule yoki schedule/cancel bilan reja holatini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bir apparatdagi ziddiyat boshqasini avtomatik band qilmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-003

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** admin#1 bilan bog‘liq uskunada rejalangan interval bor. Vaqt mos, takrorlanish va mavjud bandlik tekshiriladi.

**When** brigader#1 downtime, schedule yoki schedule/cancel bilan reja holatini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bir apparatdagi ziddiyat boshqasini avtomatik band qilmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-004

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 bilan bog‘liq uskunada rejalangan interval bor. Vaqt mos, takrorlanish va mavjud bandlik tekshiriladi.

**When** admin#1 downtime, schedule yoki schedule/cancel bilan reja holatini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bir apparatdagi ziddiyat boshqasini avtomatik band qilmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-005

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 bilan bog‘liq uskunada rejalangan interval bor. Vaqt mos, takrorlanish va mavjud bandlik tekshiriladi.

**When** brigader#1 downtime, schedule yoki schedule/cancel bilan reja holatini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bir apparatdagi ziddiyat boshqasini avtomatik band qilmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-006

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** brigader#1 bilan bog‘liq uskunada rejalangan interval bor. Vaqt mos, takrorlanish va mavjud bandlik tekshiriladi.

**When** brigader#2 downtime, schedule yoki schedule/cancel bilan reja holatini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Bir apparatdagi ziddiyat boshqasini avtomatik band qilmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-007

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 bilan bog‘liq uskunada rejalangan interval bor. Tanaffus hozir faol.

**When** aparatchi#1 Start so‘raydi.

**Then** Band vaqtda claim rad, vaqt tugaganda qayta baholanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132).

#### CR-CAPACITY-008

**admin#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 bilan bog‘liq uskunada rejalangan interval bor. Tanaffus hozir faol.

**When** rezka_master#1 Start so‘raydi.

**Then** Band vaqtda claim rad, vaqt tugaganda qayta baholanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132).

#### CR-CAPACITY-009

**brigader#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 bilan bog‘liq uskunada rejalangan interval bor. Tanaffus hozir faol.

**When** aparatchi#1 Start so‘raydi.

**Then** Band vaqtda claim rad, vaqt tugaganda qayta baholanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132).

#### CR-CAPACITY-010

**brigader#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 bilan bog‘liq uskunada rejalangan interval bor. Tanaffus hozir faol.

**When** rezka_master#1 Start so‘raydi.

**Then** Band vaqtda claim rad, vaqt tugaganda qayta baholanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132).

#### CR-CAPACITY-011

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. Pauza orasida interval boshqa buyurtmaga qayta berilgan.

**When** aparatchi#1 oldingi rezerv bilan Resume qiladi.

**Then** Qayta band qilingan intervalni tiklash mumkin emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84).

#### CR-CAPACITY-012

**aparatchi#1 → admin#1 → aparatchi#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** admin#1 schedule ni o‘zgartiradi. aparatchi#1 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-013

**aparatchi#1 → admin#1 → aparatchi#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** admin#1 schedule ni o‘zgartiradi. aparatchi#2 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-014

**aparatchi#1 → admin#1 → rezka_master#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** admin#1 schedule ni o‘zgartiradi. rezka_master#1 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-015

**aparatchi#1 → brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** brigader#1 schedule ni o‘zgartiradi. aparatchi#1 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-016

**aparatchi#1 → brigader#1 → aparatchi#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** brigader#1 schedule ni o‘zgartiradi. aparatchi#2 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-017

**aparatchi#1 → brigader#1 → rezka_master#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** brigader#1 schedule ni o‘zgartiradi. rezka_master#1 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-018

**rezka_master#1 → admin#1 → aparatchi#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** admin#1 schedule ni o‘zgartiradi. aparatchi#1 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-019

**rezka_master#1 → admin#1 → rezka_master#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** admin#1 schedule ni o‘zgartiradi. rezka_master#1 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-020

**rezka_master#1 → admin#1 → rezka_master#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** admin#1 schedule ni o‘zgartiradi. rezka_master#2 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-021

**rezka_master#1 → brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** brigader#1 schedule ni o‘zgartiradi. aparatchi#1 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-022

**rezka_master#1 → brigader#1 → rezka_master#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** brigader#1 schedule ni o‘zgartiradi. rezka_master#1 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-023

**rezka_master#1 → brigader#1 → rezka_master#2** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 bilan bog‘liq uskunada rejalangan interval bor. Birinchi operator pauza qilgan, boshqaruvchi rezervni o‘zgartirgan.

**When** brigader#1 schedule ni o‘zgartiradi. rezka_master#2 Resume so‘raydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Oxirgi actor eski ekran bilan bandlikni chetlab o‘tmaydi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-024

**aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. A1 vaqtinchalik pauzadan keyin interval boshqa orderga band. A2 biriktirilgan.

**When** A2 eski intervalni aynan shu holida tiklashni so‘raydi.

**Then** Rezerv boshqa orderda qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84).

#### CR-CAPACITY-025

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. Operator hali band interval bilan ishlayapti. Rahbar shu vaqtni rejalaydi.

**When** admin#1 downtime, schedule yoki schedule/cancel bilan reja holatini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Yangi interval amaldagi bandlik va vaqt bilan tekshiriladi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-CAPACITY-026

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 bilan bog‘liq uskunada rejalangan interval bor. Operator hali band interval bilan ishlayapti. Rahbar shu vaqtni rejalaydi.

**When** brigader#1 downtime, schedule yoki schedule/cancel bilan reja holatini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Yangi interval amaldagi bandlik va vaqt bilan tekshiriladi. Resurs kalendari va rezerv mos bo‘lsa yangilanadi. Rezerv qo‘yish hali worker session yaratmaydi. Amaldagi bandlik bo‘yicha Start yoki Resume qayta hisoblanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/capacity/downtime` · `PUT /v1/mobile/admin/production-maps/capacity/downtime` · `POST /v1/mobile/admin/production-maps/schedule` · `POST /v1/mobile/admin/production-maps/schedule/cancel`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#capacity).

Yaqin test — [`resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer` · capacity.rs:84](../../../tests/temporary_pause/capacity.rs#L84) · [`active_downtime_blocks_claims_in_controls_and_commands_only_while_active` · capacity.rs:132](../../../tests/temporary_pause/capacity.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## REZSET

### Rezka yorlig‘i, tara rejimi va bosma tomoni

**Flutter va state** · [`rezkaMasterSaveOrderSettings` · mobile_api_rezka_master.dart:52](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L52) · [`_saveRezkaOrderOptions` · order_helpers.dart:35](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/order_helpers.dart#L35) · [`rezkaMasterSavePrintSide` · mobile_api_rezka_master.dart:4](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L4) · [`_confirmChange` · module_pages.dart:1296](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/module_pages.dart#L1296) · [`rezkaMasterSaveOrderSettings` · mobile_api_rezka_master.dart:74](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_rezka_master.dart#L74)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Router** · [`routes` · rezka_master.rs:22](../../../src/http/router/mobile/rezka_master.rs#L22) · [`routes` · rezka_master.rs:25](../../../src/http/router/mobile/rezka_master.rs#L25)

**Ruxsat** · R + rezka.master.access, yaroqli order doirasi. Sozlamalar uchun oldingi qiymatlar tekshiriladi.

**ERP, domen va saqlash** · [`order_settings` · rezka_master.rs:90](../../../src/http/handlers/admin/rezka_master.rs#L90) · [`print_side` · rezka_master.rs:131](../../../src/http/handlers/admin/rezka_master.rs#L131) · [`correct_progress_batch` · service_progress_correction.rs:165](../../../src/core/production_map/progress_session/service_progress_correction.rs#L165) · [`require_order_scope` · rezka_master.rs:21](../../../src/http/handlers/admin/rezka_master.rs#L21) · [`includes_bobina_in_output_net` · definition.rs:78](../../../src/core/production_map/catalog/definition.rs#L78) · [`validate_print_side_update` · definition.rs:60](../../../src/core/production_map/catalog/definition.rs#L60) · [`set_order_print_side` · next_order_number.rs:303](../../../src/core/production_map/catalog/service_parts/next_order_number.rs#L303) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139) · [`set_order_print_side` · postgres_map_catalog.rs:5](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L5)

**Yaqin testlar** · [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · map va revision, order_id, sequence, scheduling, Cut cycle va kadrlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REZSET-001](../operations/03-reja.md#cr-rezset-001) | R1 → R1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-REZSET-002](../operations/03-reja.md#cr-rezset-002) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZSET-003](../operations/03-reja.md#cr-rezset-003) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZSET-004](../operations/03-reja.md#cr-rezset-004) | R1 → R1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-REZSET-005](../operations/03-reja.md#cr-rezset-005) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REZSET-006](../operations/03-reja.md#cr-rezset-006) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-REZSET-007](../operations/03-reja.md#cr-rezset-007) | R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZSET-008](../operations/03-reja.md#cr-rezset-008) | R1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZSET-009](../operations/03-reja.md#cr-rezset-009) | R1 → D1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZSET-010](../operations/03-reja.md#cr-rezset-010) | A1 → R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZSET-011](../operations/03-reja.md#cr-rezset-011) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZSET-012](../operations/03-reja.md#cr-rezset-012) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-REZSET-001

**rezka_master#1 → rezka_master#1** · P0 · COVERED

**Given** rezka_master#1 Cut orderi bilan ishlayapti. Bitta master Start va Complete orasida parametrlarni almashtiradi.

**When** rezka_master#1 duplicate_rezka_labels, include_bobina_in_net yoki print-side ni oldingi qiymatlar bilan saqlaydi.

**Then** Ikkala flag javobda yangilanadi. Xarita yoki tegishli sozlama yangilanadi. Oldin chiqqan kadrning o‘lchov rejimi tarixda qolishi kerak. Yangi kadr yangi rejim bilan, tuzatish esa batchga yozilgan tarixiy rejim bilan.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rezset).

Aniq dalil — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-REZSET-002

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 Cut orderi bilan ishlayapti. Yangi sozlama, mos scope. Ishni boshqa operator boshlagan.

**When** rezka_master#1 duplicate_rezka_labels, include_bobina_in_net yoki print-side ni oldingi qiymatlar bilan saqlaydi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Order doirasi muhim, ish muallifi bo‘yicha alohida tenglik topilmadi. Xarita yoki tegishli sozlama yangilanadi. Oldin chiqqan kadrning o‘lchov rejimi tarixda qolishi kerak. Yangi kadr yangi rejim bilan, tuzatish esa batchga yozilgan tarixiy rejim bilan.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZSET-003

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 Cut orderi bilan ishlayapti. Yangi sozlama, mos scope. Ishni boshqa operator boshlagan.

**When** rezka_master#2 duplicate_rezka_labels, include_bobina_in_net yoki print-side ni oldingi qiymatlar bilan saqlaydi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Order doirasi muhim, ish muallifi bo‘yicha alohida tenglik topilmadi. Xarita yoki tegishli sozlama yangilanadi. Oldin chiqqan kadrning o‘lchov rejimi tarixda qolishi kerak. Yangi kadr yangi rejim bilan, tuzatish esa batchga yozilgan tarixiy rejim bilan.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZSET-004

**rezka_master#1 → rezka_master#1** · P0 · COVERED

**Given** rezka_master#1 Cut orderi bilan ishlayapti. Order production_completed.

**When** rezka_master#1 order-settings PUT yuboradi.

**Then** Ish yopilganidan keyin order-settings yangilanmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rezset).

Aniq dalil — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477). [Bajarildi · E03](../test-coverage/runs.md).

#### CR-REZSET-005

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 Cut orderi bilan ishlayapti. Boshqa oynada bosma tomoni o‘zgargan. Oldingi tanlov stale.

**When** rezka_master#2 eskirgan print-side yuboradi.

**Then** Sozlamaning avvalgi qiymati shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477).

#### CR-REZSET-006

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 Cut orderi bilan ishlayapti. Boshqa oynada bosma tomoni o‘zgargan. Oldingi tanlov stale.

**When** rezka_master#1 eskirgan print-side yuboradi.

**Then** Sozlamaning avvalgi qiymati shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477).

#### CR-REZSET-007

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 Cut orderi bilan ishlayapti. Aynan rezka-master endpointi.

**When** aparatchi#1 duplicate_rezka_labels, include_bobina_in_net yoki print-side ni oldingi qiymatlar bilan saqlaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Umumiy boshqaruv menyusi maxsus rolni almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZSET-008

**rezka_master#1 → brigader#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 Cut orderi bilan ishlayapti. Aynan rezka-master endpointi.

**When** brigader#1 duplicate_rezka_labels, include_bobina_in_net yoki print-side ni oldingi qiymatlar bilan saqlaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Umumiy boshqaruv menyusi maxsus rolni almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZSET-009

**rezka_master#1 → admin#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 Cut orderi bilan ishlayapti. Aynan rezka-master endpointi.

**When** admin#1 duplicate_rezka_labels, include_bobina_in_net yoki print-side ni oldingi qiymatlar bilan saqlaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Umumiy boshqaruv menyusi maxsus rolni almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZSET-010

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 Cut orderi bilan ishlayapti. A1 ishlatmagan kirimni olgan, rezka_master#1 faqat yorliq qoidasini almashtirdi.

**When** aparatchi#1 Cancel Start va alohida nusxada skan tarixidan qaytarishni sinaydi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Tovar yo‘li o‘zgarmagan bo‘lsa bekor qilishga to‘sqinlik qilmasligi kerak. Eski QR tiklanadi. Yangi label sozlamasi saqlanadi. Yangi kadr yangi rejim bilan, tuzatish esa batchga yozilgan tarixiy rejim bilan.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZSET-011

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut orderi bilan ishlayapti. A pozitsiyasi o‘z Cut orderini ko‘radi.

**When** aparatchi#1 rezka-master/order-settings ni PUT qiladi.

**Then** Master endpointidagi PUT A uchun yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZSET-012

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut orderi bilan ishlayapti. A pozitsiyasi o‘z Cut orderini ko‘radi.

**When** aparatchi#2 rezka-master/order-settings ni PUT qiladi.

**Then** Master endpointidagi PUT A uchun yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/rezka-master/order-settings` · `PUT /v1/mobile/rezka-master/print-side`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezset).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`rezka_settings_changes_allow_both_unused_start_rollbacks` · scanned_wip.rs:96](../../../tests/cancel_start/scanned_wip.rs#L96). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## REZFRAME

### Rezka kadrini o‘qish, yozish va qayta yuklash

**Flutter va state** · [`_reportRezkaFrameIssue` · rezka_frame_print.dart:354](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_frame_print.dart#L354) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`adminRezkaOutputReport` · mobile_api_admin_rezka_output_report.dart:67](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_rezka_output_report.dart#L67) · [`_confirmFreshRezkaFrame` · rezka_deviation.dart:292](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_deviation.dart#L292) · [`_reportRezkaFrameIssue` · rezka_frame_print.dart:350](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_frame_print.dart#L350) · [`rezkaOutputDeviationPercent` · rezka_output_deviation.dart:5](../../../../accord_mobile_v2/lib/src/core/production/rezka_output_deviation.dart#L5) · [`_rezkaOutputDeviations` · rezka_deviation.dart:132](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_deviation.dart#L132)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:134](../../../src/http/router/mobile/admin_route_parts/production.rs#L134) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · GET uchun bootstrap scope. Yozish queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`authorization_scope` · order_scan_bootstrap.rs:387](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L387) · [`production_map_queue_action` · queue_actions.rs:86](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L86) · [`build_output_progress` · build_output_progress.rs:188](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L188) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`read_report` · rezka_output_report.rs:43](../../../src/http/handlers/admin/production_maps/rezka_output_report.rs#L43) · [`current_rezka_output_report` · rezka_output_report.rs:27](../../../src/core/production_map/queue/rezka_output_report.rs#L27) · [`current_rezka_output_report` · rezka_output_report.rs:82](../../../src/core/production_map/queue/rezka_output_report.rs#L82) · [`prepare` · rezka_output_report.rs:45](../../../src/core/production_map/progress_session/rezka_output_report.rs#L45) · [`prepare` · rezka_output_report.rs:64](../../../src/core/production_map/progress_session/rezka_output_report.rs#L64) · [`build_output_progress` · build_output_progress.rs:98](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L98) · [`build_output_progress` · build_output_progress.rs:387](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L387) · [`rezka_reference_frame_index` · service_progress_correction.rs:6](../../../src/core/production_map/progress_session/service_progress_correction.rs#L6) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:322](../../../migrations/postgres/0001_mini_erp_foundation.sql#L322) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17) · [`rezka_output_report_reads_only_the_active_card_and_preserves_saved_slots` · rezka_output_report.rs:216](../../../src/http/admin_route_tests/rezka_output_report.rs#L216) · [`rezka_output_report_rejects_unassigned_workers_before_card_reads` · rezka_output_report.rs:281](../../../src/http/admin_route_tests/rezka_output_report.rs#L281) · [`rezka_output_report_rejects_paused_frozen_missing_and_changed_cycles_as_conflicts` · rezka_output_report.rs:304](../../../src/http/admin_route_tests/rezka_output_report.rs#L304) · [`rezka_output_report_reads_one_legacy_input_for_missing_contained_kadr_count` · rezka_output_report.rs:362](../../../src/http/admin_route_tests/rezka_output_report.rs#L362) · [`single_rezka_frame_prints_without_paddon_and_replay_creates_nothing` · rezka_prepared_label.rs:219](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L219) · [`single_rezka_frame_local_issue_produces_neither_label_nor_wip` · rezka_prepared_label.rs:300](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L300) · [`single_rezka_frame_failed_commit_returns_no_prepared_label_or_saved_roll` · rezka_prepared_label.rs:318](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L318) · [`test · individual issue sends only note and restores a locked slot without QR` · rezka_output_report_api_test.dart:74](../../../../accord_mobile_v2/test/rezka_output_report_api_test.dart#L74) · [`test · reports omitted decimal and both deviation directions` · rezka_output_deviation_test.dart:6](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L6) · [`test · warns immediately outside either boundary at stored precision` · rezka_output_deviation_test.dart:37](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L37) · [`test · leaves invalid and missing measurements to form validation` · rezka_output_deviation_test.dart:48](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L48) · [`test · keeps extreme positive deviations finite for the warning display` · rezka_output_deviation_test.dart:68](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L68) · [`reference_ignores_peremotka_even_when_previously_saved` · service_progress_correction.rs:324](../../../src/core/production_map/progress_session/service_progress_correction.rs#L324)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Roll Complete va waste chegarasi](../operations/03-reja.md#roll)

**Obyektlar** · map va revision, order_id, sequence, scheduling, Cut cycle va kadrlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-REZFRAME-001](../operations/03-reja.md#cr-rezframe-001) | A1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-002](../operations/03-reja.md#cr-rezframe-002) | R1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-003](../operations/03-reja.md#cr-rezframe-003) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-004](../operations/03-reja.md#cr-rezframe-004) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-005](../operations/03-reja.md#cr-rezframe-005) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-006](../operations/03-reja.md#cr-rezframe-006) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-007](../operations/03-reja.md#cr-rezframe-007) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-008](../operations/03-reja.md#cr-rezframe-008) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-009](../operations/03-reja.md#cr-rezframe-009) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-010](../operations/03-reja.md#cr-rezframe-010) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-011](../operations/03-reja.md#cr-rezframe-011) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-012](../operations/03-reja.md#cr-rezframe-012) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-013](../operations/03-reja.md#cr-rezframe-013) | A1 → A2 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-014](../operations/03-reja.md#cr-rezframe-014) | A1 → R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-015](../operations/03-reja.md#cr-rezframe-015) | R1 → A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-REZFRAME-016](../operations/03-reja.md#cr-rezframe-016) | R1 → R2 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-REZFRAME-001

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 Cut siklida birinchi kadrni saqlagan. Ochiq sikl va mos order.

**When** aparatchi#1 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Mavjud natija, issue holati va majburiy qiymatlar tekshiriladi. Server kadrni mavjud siklga qo‘shadi. Og‘ish ogohlantirishi V2 da, saqlash alohida server qarori. Oldingi kadrni qayta chiqarmaslik kerak. Yangi reportni o‘qish, yetishmagan frame yoki Roll Complete.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-002

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 Cut siklida birinchi kadrni saqlagan. Ochiq sikl va mos order.

**When** rezka_master#1 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Mavjud natija, issue holati va majburiy qiymatlar tekshiriladi. Server kadrni mavjud siklga qo‘shadi. Og‘ish ogohlantirishi V2 da, saqlash alohida server qarori. Oldingi kadrni qayta chiqarmaslik kerak. Yangi reportni o‘qish, yetishmagan frame yoki Roll Complete.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-003

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 Cut siklida birinchi kadrni saqlagan. Ikkinchi operator biriktirilgan. Qayta yuklangan qiymatlar mos.

**When** aparatchi#2 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — GET imkoniyati va aynan o‘sha ishda yangi frame yozish ikkita alohida shart. Mehnat taqsimoti ochiq. Server kadrni mavjud siklga qo‘shadi. Og‘ish ogohlantirishi V2 da, saqlash alohida server qarori. Oldingi kadrni qayta chiqarmaslik kerak. Yangi reportni o‘qish, yetishmagan frame yoki Roll Complete.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-004

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 Cut siklida birinchi kadrni saqlagan. Ikkinchi operator biriktirilgan. Qayta yuklangan qiymatlar mos.

**When** rezka_master#1 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — GET imkoniyati va aynan o‘sha ishda yangi frame yozish ikkita alohida shart. Mehnat taqsimoti ochiq. Server kadrni mavjud siklga qo‘shadi. Og‘ish ogohlantirishi V2 da, saqlash alohida server qarori. Oldingi kadrni qayta chiqarmaslik kerak. Yangi reportni o‘qish, yetishmagan frame yoki Roll Complete.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-005

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 Cut siklida birinchi kadrni saqlagan. Ikkinchi operator biriktirilgan. Qayta yuklangan qiymatlar mos.

**When** aparatchi#1 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — GET imkoniyati va aynan o‘sha ishda yangi frame yozish ikkita alohida shart. Mehnat taqsimoti ochiq. Server kadrni mavjud siklga qo‘shadi. Og‘ish ogohlantirishi V2 da, saqlash alohida server qarori. Oldingi kadrni qayta chiqarmaslik kerak. Yangi reportni o‘qish, yetishmagan frame yoki Roll Complete.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 Cut siklida birinchi kadrni saqlagan. Ikkinchi operator biriktirilgan. Qayta yuklangan qiymatlar mos.

**When** rezka_master#2 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — GET imkoniyati va aynan o‘sha ishda yangi frame yozish ikkita alohida shart. Mehnat taqsimoti ochiq. Server kadrni mavjud siklga qo‘shadi. Og‘ish ogohlantirishi V2 da, saqlash alohida server qarori. Oldingi kadrni qayta chiqarmaslik kerak. Yangi reportni o‘qish, yetishmagan frame yoki Roll Complete.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R2, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-007

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut siklida birinchi kadrni saqlagan. Sikl almashgan yoki kutilgan epoch eskirgan.

**When** aparatchi#1 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** 409 rezka_output_cycle_conflict. Qayta o‘qish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-008

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut siklida birinchi kadrni saqlagan. Sikl almashgan yoki kutilgan epoch eskirgan.

**When** aparatchi#2 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** 409 rezka_output_cycle_conflict. Qayta o‘qish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-009

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut siklida birinchi kadrni saqlagan. Sikl almashgan yoki kutilgan epoch eskirgan.

**When** rezka_master#1 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** 409 rezka_output_cycle_conflict. Qayta o‘qish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-010

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 Cut siklida birinchi kadrni saqlagan. Sikl almashgan yoki kutilgan epoch eskirgan.

**When** aparatchi#1 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** 409 rezka_output_cycle_conflict. Qayta o‘qish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-011

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 Cut siklida birinchi kadrni saqlagan. Sikl almashgan yoki kutilgan epoch eskirgan.

**When** rezka_master#1 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** 409 rezka_output_cycle_conflict. Qayta o‘qish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-012

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 Cut siklida birinchi kadrni saqlagan. Sikl almashgan yoki kutilgan epoch eskirgan.

**When** rezka_master#2 reportni oladi va boshqa kadrni shu cycle, snapshot epoch, kadr soni va indeks bilan yozadi.

**Then** 409 rezka_output_cycle_conflict. Qayta o‘qish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-013

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 Cut siklida birinchi kadrni saqlagan. Ikkinchi operator siklni yopgan, birinchida eski frame oynasi bor.

**When** aparatchi#1 o‘zining eski kadr so‘rovini yuboradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Eski cycle yangi rulonni qayta ishlamasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-014

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 Cut siklida birinchi kadrni saqlagan. Ikkinchi operator siklni yopgan, birinchida eski frame oynasi bor.

**When** aparatchi#1 o‘zining eski kadr so‘rovini yuboradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Eski cycle yangi rulonni qayta ishlamasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-015

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 Cut siklida birinchi kadrni saqlagan. Ikkinchi operator siklni yopgan, birinchida eski frame oynasi bor.

**When** rezka_master#1 o‘zining eski kadr so‘rovini yuboradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Eski cycle yangi rulonni qayta ishlamasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-REZFRAME-016

**rezka_master#1 → rezka_master#2 → rezka_master#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 Cut siklida birinchi kadrni saqlagan. Ikkinchi operator siklni yopgan, birinchida eski frame oynasi bor.

**When** rezka_master#1 o‘zining eski kadr so‘rovini yuboradi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Eski cycle yangi rulonni qayta ishlamasligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-output-report` · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rezframe).

Yaqin test — [`wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later` · rezka_wip_completion_waste.rs:365](../../../tests/rezka_wip_completion_waste.rs#L365) · [`test · accepts equal measurements and inclusive ten percent boundaries` · rezka_output_deviation_test.dart:17](../../../../accord_mobile_v2/test/rezka_output_deviation_test.dart#L17). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## ROLL

### Roll Complete va waste chegarasi

**Flutter va state** · [`_performRezkaFramePrint` · rezka_frame_print.dart:626](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_frame_print.dart#L626) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:111](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L111)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`build_output_progress` · build_output_progress.rs:465](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L465) · [`next_queue_state` · state.rs:146](../../../src/core/production_map/queue/state.rs#L146) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`allowed_actions_for_control` · policy.rs:69](../../../src/core/production_map/queue/policy.rs#L69) · [`next_queue_state` · state.rs:145](../../../src/core/production_map/queue/state.rs#L145) · [`build_output_progress` · build_output_progress.rs:17](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L17) · [`build_output_progress` · build_output_progress.rs:394](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L394) · [`validated_progress_metrics` · service_progress_metrics.rs:119](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L119) · [`validate_progress_metrics` · service_progress_metrics.rs:302](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L302) · [`rezka_progress_metrics_are_complete` · service_progress_metrics.rs:371](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L371) · [`build_output_progress` · build_output_progress.rs:143](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L143) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:339](../../../migrations/postgres/0001_mini_erp_foundation.sql#L339)

**Yaqin testlar** · [`intermediate_rezka_defers_waste_until_its_last_wip` · rezka_wip_completion_waste.rs:531](../../../tests/rezka_wip_completion_waste.rs#L531) · [`final_rezka_preserves_its_last_wip_waste_report` · rezka_wip_completion_waste.rs:536](../../../tests/rezka_wip_completion_waste.rs#L536) · [`next_roll_does_not_erase_or_repeat_issue_cycle_waste` · rezka_wip_completion_waste.rs:593](../../../tests/rezka_wip_completion_waste.rs#L593) · [`rezka_roll_complete_skips_issue_frame_qr_and_persists_issue` · rezka.rs:404](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L404) · [`roll_complete_final_output_can_be_received_as_finished_goods` · service_flow.rs:5496](../../../src/core/production_map/tests/service_flow.rs#L5496) · [`intermediate_rezka_defers_waste_while_upstream_is_open` · rezka_wip_completion_waste.rs:541](../../../tests/rezka_wip_completion_waste.rs#L541) · [`rezka_pause_records_quantities_without_waste_and_fans_out_frames` · rezka.rs:585](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L585)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · map va revision, order_id, sequence, scheduling, Cut cycle va kadrlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-ROLL-001](../operations/03-reja.md#cr-roll-001) | A1 → A1 | CONDITIONAL | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ROLL-002](../operations/03-reja.md#cr-roll-002) | R1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ROLL-003](../operations/03-reja.md#cr-roll-003) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ROLL-004](../operations/03-reja.md#cr-roll-004) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ROLL-005](../operations/03-reja.md#cr-roll-005) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ROLL-006](../operations/03-reja.md#cr-roll-006) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ROLL-007](../operations/03-reja.md#cr-roll-007) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ROLL-008](../operations/03-reja.md#cr-roll-008) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-ROLL-001

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 Cut ishini ochgan, joriy kadrlar va kirim tayyor. Kadrlar va waste yakun holatiga mos.

**When** aparatchi#1 roll_complete qiladi.

**Then** Berilgan shartlarda ruxsat. Issue sikli yo‘qolmaydi. Navbat in_progress qoladi. Chiqarilgan haqiqiy WIP va issue tarixi saqlanadi. Oraliq bosqichda chiqindi oxirgi WIP yoki manba yopilishiga bog‘liq. Keyingi rulon yoki alohida Complete. Avval yozilgan waste takror hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#roll).

Yaqin test — [`next_roll_does_not_erase_or_repeat_issue_cycle_waste` · rezka_wip_completion_waste.rs:593](../../../tests/rezka_wip_completion_waste.rs#L593).

#### CR-ROLL-002

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 Cut ishini ochgan, joriy kadrlar va kirim tayyor. Haqiqiy Cut va yangi cycle.

**When** rezka_master#1 roll_complete qiladi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Kadrlar va issue sonlari tekshiriladi. Navbat in_progress qoladi. Chiqarilgan haqiqiy WIP va issue tarixi saqlanadi. Oraliq bosqichda chiqindi oxirgi WIP yoki manba yopilishiga bog‘liq. Keyingi rulon yoki alohida Complete. Avval yozilgan waste takror hisoblanmaydi.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#roll).

Yaqin test — [`intermediate_rezka_defers_waste_until_its_last_wip` · rezka_wip_completion_waste.rs:531](../../../tests/rezka_wip_completion_waste.rs#L531) · [`final_rezka_preserves_its_last_wip_waste_report` · rezka_wip_completion_waste.rs:536](../../../tests/rezka_wip_completion_waste.rs#L536). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ROLL-003

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 Cut ishini ochgan, joriy kadrlar va kirim tayyor. Kadrni bir shaxs yozgan, rulonni boshqa xodim yopadi.

**When** aparatchi#2 roll_complete qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Sikl va resurslar tekshiriladi. Ish haqi yoki chiqindini qaysi ijrochiga yozish bo‘yicha talab topilmadi. Navbat in_progress qoladi. Chiqarilgan haqiqiy WIP va issue tarixi saqlanadi. Oraliq bosqichda chiqindi oxirgi WIP yoki manba yopilishiga bog‘liq. Keyingi rulon yoki alohida Complete. Avval yozilgan waste takror hisoblanmaydi.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#roll).

Yaqin test — [`intermediate_rezka_defers_waste_until_its_last_wip` · rezka_wip_completion_waste.rs:531](../../../tests/rezka_wip_completion_waste.rs#L531) · [`final_rezka_preserves_its_last_wip_waste_report` · rezka_wip_completion_waste.rs:536](../../../tests/rezka_wip_completion_waste.rs#L536). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ROLL-004

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 Cut ishini ochgan, joriy kadrlar va kirim tayyor. Kadrni bir shaxs yozgan, rulonni boshqa xodim yopadi.

**When** rezka_master#1 roll_complete qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Sikl va resurslar tekshiriladi. Ish haqi yoki chiqindini qaysi ijrochiga yozish bo‘yicha talab topilmadi. Navbat in_progress qoladi. Chiqarilgan haqiqiy WIP va issue tarixi saqlanadi. Oraliq bosqichda chiqindi oxirgi WIP yoki manba yopilishiga bog‘liq. Keyingi rulon yoki alohida Complete. Avval yozilgan waste takror hisoblanmaydi.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#roll).

Yaqin test — [`intermediate_rezka_defers_waste_until_its_last_wip` · rezka_wip_completion_waste.rs:531](../../../tests/rezka_wip_completion_waste.rs#L531) · [`final_rezka_preserves_its_last_wip_waste_report` · rezka_wip_completion_waste.rs:536](../../../tests/rezka_wip_completion_waste.rs#L536). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ROLL-005

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 Cut ishini ochgan, joriy kadrlar va kirim tayyor. Kadrni bir shaxs yozgan, rulonni boshqa xodim yopadi.

**When** aparatchi#1 roll_complete qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Sikl va resurslar tekshiriladi. Ish haqi yoki chiqindini qaysi ijrochiga yozish bo‘yicha talab topilmadi. Navbat in_progress qoladi. Chiqarilgan haqiqiy WIP va issue tarixi saqlanadi. Oraliq bosqichda chiqindi oxirgi WIP yoki manba yopilishiga bog‘liq. Keyingi rulon yoki alohida Complete. Avval yozilgan waste takror hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#roll).

Yaqin test — [`intermediate_rezka_defers_waste_until_its_last_wip` · rezka_wip_completion_waste.rs:531](../../../tests/rezka_wip_completion_waste.rs#L531) · [`final_rezka_preserves_its_last_wip_waste_report` · rezka_wip_completion_waste.rs:536](../../../tests/rezka_wip_completion_waste.rs#L536). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ROLL-006

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 Cut ishini ochgan, joriy kadrlar va kirim tayyor. Kadrni bir shaxs yozgan, rulonni boshqa xodim yopadi.

**When** rezka_master#2 roll_complete qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Sikl va resurslar tekshiriladi. Ish haqi yoki chiqindini qaysi ijrochiga yozish bo‘yicha talab topilmadi. Navbat in_progress qoladi. Chiqarilgan haqiqiy WIP va issue tarixi saqlanadi. Oraliq bosqichda chiqindi oxirgi WIP yoki manba yopilishiga bog‘liq. Keyingi rulon yoki alohida Complete. Avval yozilgan waste takror hisoblanmaydi.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R2, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q1. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#roll).

Yaqin test — [`intermediate_rezka_defers_waste_until_its_last_wip` · rezka_wip_completion_waste.rs:531](../../../tests/rezka_wip_completion_waste.rs#L531) · [`final_rezka_preserves_its_last_wip_waste_report` · rezka_wip_completion_waste.rs:536](../../../tests/rezka_wip_completion_waste.rs#L536). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ROLL-007

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut ishini ochgan, joriy kadrlar va kirim tayyor. Oddiy bosma apparatida Cut’ga xos amal yuborildi.

**When** aparatchi#1 roll_complete qiladi.

**Then** Live policy bo‘yicha RollComplete faqat Rezka. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#roll).

Yaqin test — [`intermediate_rezka_defers_waste_until_its_last_wip` · rezka_wip_completion_waste.rs:531](../../../tests/rezka_wip_completion_waste.rs#L531) · [`final_rezka_preserves_its_last_wip_waste_report` · rezka_wip_completion_waste.rs:536](../../../tests/rezka_wip_completion_waste.rs#L536). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ROLL-008

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 Cut ishini ochgan, joriy kadrlar va kirim tayyor. Oddiy bosma apparatida Cut’ga xos amal yuborildi.

**When** aparatchi#2 roll_complete qiladi.

**Then** Live policy bo‘yicha RollComplete faqat Rezka. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#roll).

Yaqin test — [`intermediate_rezka_defers_waste_until_its_last_wip` · rezka_wip_completion_waste.rs:531](../../../tests/rezka_wip_completion_waste.rs#L531) · [`final_rezka_preserves_its_last_wip_waste_report` · rezka_wip_completion_waste.rs:536](../../../tests/rezka_wip_completion_waste.rs#L536). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## ASTATKA

### Rezka astatka va hisobot takrori

**Flutter va state** · [`_runRezkaAstatkaReport` · read_only_sheet.dart:2935](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L2935) · [`_runRezkaAstatkaReport` · read_only_sheet.dart:3022](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3022) · [`adminRezkaAstatkaReport` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart:90](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L90) · [`adminRezkaAstatkaReport` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart:118](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L118) · [`adminRezkaAstatkaReport` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart:170](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L170) · [`adminRezkaAstatkaSnapshot` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart:40](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L40)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Router** · [`production_routes` · production.rs:206](../../../src/http/router/mobile/admin_route_parts/production.rs#L206)

**Ruxsat** · D/G yoki apparatga vakolatli A/R. Actor, session_id va request_id majburiy.

**ERP, domen va saqlash** · [`production_map_rezka_astatka` · astatka.rs:372](../../../src/http/handlers/admin/production_maps/astatka.rs#L372) · [`record_rezka_astatka` · service.rs:176](../../../src/core/production_map/astatka/service.rs#L176) · [`record_rezka_astatka` · service.rs:253](../../../src/core/production_map/astatka/service.rs#L253) · [`put_rezka_astatka_report_tx` · helpers.rs:245](../../../src/db/postgres_production_map/astatka/helpers.rs#L245) · [`production_map_rezka_astatka` · astatka.rs:340](../../../src/http/handlers/admin/production_maps/astatka.rs#L340) · [`record_rezka_astatka` · service.rs:149](../../../src/core/production_map/astatka/service.rs#L149) · [`record_rezka_astatka` · service.rs:202](../../../src/core/production_map/astatka/service.rs#L202) · [`record_rezka_astatka` · service.rs:166](../../../src/core/production_map/astatka/service.rs#L166) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84)

**Yaqin testlar** · [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337) · [`postgres_rezka_astatka_atomic_retry_session_guard_and_restart` · rezka_astatka_idempotency.rs:55](../../../tests/rezka_astatka_idempotency.rs#L55) · [`rezka_astatka_uses_the_execution_stage_in_every_work_state` · service_flow_rezka_astatka.rs:4](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L4) · [`rezka_astatka_http_captures_session_and_replays_request` · rezka.rs:1942](../../../src/http/admin_route_tests/queue_progress/rezka.rs#L1942) · [`test · full rezka report still requires all waste categories` · rezka_astatka_api_test.dart:186](../../../../accord_mobile_v2/test/rezka_astatka_api_test.dart#L186) · [`test · rezka astatka snapshot binds session and reconciles saved receipt` · rezka_astatka_api_test.dart:115](../../../../accord_mobile_v2/test/rezka_astatka_api_test.dart#L115)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · map va revision, order_id, sequence, scheduling, Cut cycle va kadrlar.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-ASTATKA-001](../operations/03-reja.md#cr-astatka-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ASTATKA-002](../operations/03-reja.md#cr-astatka-002) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-ASTATKA-003](../operations/03-reja.md#cr-astatka-003) | R1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-004](../operations/03-reja.md#cr-astatka-004) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-005](../operations/03-reja.md#cr-astatka-005) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-006](../operations/03-reja.md#cr-astatka-006) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-007](../operations/03-reja.md#cr-astatka-007) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-008](../operations/03-reja.md#cr-astatka-008) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-009](../operations/03-reja.md#cr-astatka-009) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-010](../operations/03-reja.md#cr-astatka-010) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-011](../operations/03-reja.md#cr-astatka-011) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-012](../operations/03-reja.md#cr-astatka-012) | A1 → A2 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-013](../operations/03-reja.md#cr-astatka-013) | A1 → R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-014](../operations/03-reja.md#cr-astatka-014) | R1 → A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ASTATKA-015](../operations/03-reja.md#cr-astatka-015) | R1 → R2 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-ASTATKA-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Bir xil request va payload ikki marta.

**When** aparatchi#1 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Bir hisobot. Haqiqiy ikkinchi request alohida qo‘shiladi. Aynan execution occurrence bo‘yicha talablar. Hisobot aparatchi#1 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#astatka).

Aniq dalil — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-ASTATKA-002

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Sessiya qayta ochilganidan so‘ng eski forma, yangi request_id.

**When** aparatchi#1 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Mos kelmagan session rad. Avval yozilgan request qayta tasdiqlanishi mumkin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#astatka).

Aniq dalil — [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). [Bajarildi · E01](../test-coverage/runs.md).

#### CR-ASTATKA-003

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Faol Cut, to‘liq raqamlar.

**When** rezka_master#1 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Expected stage va joriy session mos bo‘lishi shart. Aynan execution occurrence bo‘yicha talablar. Hisobot rezka_master#1 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-004

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Boshqa actor, ayni fizik ish.

**When** aparatchi#2 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Receipt actor bo‘yicha qidiriladi. Boshqa actor bir xil raqamni kiritsa avtomatik deduplikatsiya tasdiqlanmagan. Aynan execution occurrence bo‘yicha talablar. Hisobot aparatchi#2 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-005

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Boshqa actor, ayni fizik ish.

**When** rezka_master#1 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Receipt actor bo‘yicha qidiriladi. Boshqa actor bir xil raqamni kiritsa avtomatik deduplikatsiya tasdiqlanmagan. Aynan execution occurrence bo‘yicha talablar. Hisobot rezka_master#1 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-006

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Boshqa actor, ayni fizik ish.

**When** aparatchi#1 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Receipt actor bo‘yicha qidiriladi. Boshqa actor bir xil raqamni kiritsa avtomatik deduplikatsiya tasdiqlanmagan. Aynan execution occurrence bo‘yicha talablar. Hisobot aparatchi#1 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-007

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Boshqa actor, ayni fizik ish.

**When** rezka_master#2 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Receipt actor bo‘yicha qidiriladi. Boshqa actor bir xil raqamni kiritsa avtomatik deduplikatsiya tasdiqlanmagan. Aynan execution occurrence bo‘yicha talablar. Hisobot rezka_master#2 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R2, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-008

**aparatchi#1 → admin#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Boshqa actor, ayni fizik ish.

**When** admin#1 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Receipt actor bo‘yicha qidiriladi. Boshqa actor bir xil raqamni kiritsa avtomatik deduplikatsiya tasdiqlanmagan. Aynan execution occurrence bo‘yicha talablar. Hisobot admin#1 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot D1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-009

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Boshqa actor, ayni fizik ish.

**When** brigader#1 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Receipt actor bo‘yicha qidiriladi. Boshqa actor bir xil raqamni kiritsa avtomatik deduplikatsiya tasdiqlanmagan. Aynan execution occurrence bo‘yicha talablar. Hisobot brigader#1 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot G1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-010

**rezka_master#1 → admin#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Boshqa actor, ayni fizik ish.

**When** admin#1 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Receipt actor bo‘yicha qidiriladi. Boshqa actor bir xil raqamni kiritsa avtomatik deduplikatsiya tasdiqlanmagan. Aynan execution occurrence bo‘yicha talablar. Hisobot admin#1 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** D1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot D1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-011

**rezka_master#1 → brigader#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Boshqa actor, ayni fizik ish.

**When** brigader#1 snapshotdan keyin kg, metr, bobina, waste va stage bilan astatka yozadi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Receipt actor bo‘yicha qidiriladi. Boshqa actor bir xil raqamni kiritsa avtomatik deduplikatsiya tasdiqlanmagan. Aynan execution occurrence bo‘yicha talablar. Hisobot brigader#1 nomida, takror actor va request_id bo‘yicha tekshiriladi. Bir xil so‘rovga asl natija. Boshqa id va boshqa actor uchun alohida jami tekshiriladi.

**Amal ijrochisi** G1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot G1, oldingi muallif saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-012

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Ikkinchi shaxs yangi sessiyani boshlagan. Birinchi xodim eski session_id bilan qolgan.

**When** aparatchi#1 eski qiymatlarni yangi request_id bilan jo‘natadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ayni apparat bo‘lsa ham eski anketa mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-013

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** aparatchi#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Ikkinchi shaxs yangi sessiyani boshlagan. Birinchi xodim eski session_id bilan qolgan.

**When** aparatchi#1 eski qiymatlarni yangi request_id bilan jo‘natadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ayni apparat bo‘lsa ham eski anketa mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-014

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Ikkinchi shaxs yangi sessiyani boshlagan. Birinchi xodim eski session_id bilan qolgan.

**When** rezka_master#1 eski qiymatlarni yangi request_id bilan jo‘natadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ayni apparat bo‘lsa ham eski anketa mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ASTATKA-015

**rezka_master#1 → rezka_master#2 → rezka_master#1** · P0 · NOT_COVERED · [Q40](../open-questions/README.md#q40)

**Given** rezka_master#1 ishlagan Cut sessiyasi tanlangan. Bitta apparat bir nechta bosqichda uchrashi mumkin. Ikkinchi shaxs yangi sessiyani boshlagan. Birinchi xodim eski session_id bilan qolgan.

**When** rezka_master#1 eski qiymatlarni yangi request_id bilan jo‘natadi.

**Then** Biznes qarori ochiq (Q40). Tekshiriladigan kod natijasi — Ayni apparat bo‘lsa ham eski anketa mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q40. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#astatka).

Yaqin test — [`rezka_astatka_retry_is_one_report_and_distinct_reports_still_add` · service_flow_rezka_astatka.rs:282](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L282) · [`rezka_astatka_stale_form_rejected_but_committed_receipt_survives_reactivation` · service_flow_rezka_astatka.rs:337](../../../src/core/production_map/tests/service_flow_rezka_astatka.rs#L337). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.
