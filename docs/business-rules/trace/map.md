# Xarita va buyurtma · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-map) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/map.md) · [Kirish va SQL](../trace/map.md) · [Sinovlar](../coverage/map.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-MAP-001

[BR-MAP-001](../rules/map.md#br-map-001) Xarita saqlash · ERP asosiy · [Test](../coverage/map.md#br-map-001)

- **Ijrochi va qaytarish** Xaritani tahrirlash keyingi ishchining uskunasini almashtirishi mumkin. Boshlangan bosqichni boshqa operator ko‘rayotgani unga tegishli sessiyani ko‘chirmaydi. Asl hisob tahriri [BR-MAP-002](../rules/map.md#br-map-002) da.
- **Takror va parallel amal** Versiyali yo‘l kutilgan qiymatni avval servisda, so‘ng order qulfi ostida WIP yo‘li bilan tekshiradi. Versiyasiz takror uchun avvalgi forma hali dolzarb ekaniga kafolat yo‘q.
- **V2 konteksti** [`AppRoutes.adminProductionMapTest`](../navigation.md#route-adminproductionmaptest)
- **So‘rov va qabul** [API-068](../http/part-03.md#api-068) `GET /v1/mobile/admin/production-maps` · [API-069](../http/part-03.md#api-069) `PUT /v1/mobile/admin/production-maps`
- **ERP tekshiruvi** [`save_map_edit`:337](../../../src/core/production_map/catalog/service_parts/next_order_number.rs#L337) · [`validate_locked_stages`:157](../../../src/core/production_map/map_edit.rs#L157)
- **Tranzaksiya belgilari** [`ON CONFLICT`:66](../../../src/db/postgres_production_map/catalog/maps.rs#L66) · [`BEGIN`:19](../../../src/db/postgres_production_map/catalog/maps.rs#L19) · [`Buyurtma qulfi`:54](../../../src/db/postgres_production_map/catalog/maps.rs#L54) · [`COMMIT`:34](../../../src/db/postgres_production_map/catalog/maps.rs#L34)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_production_map_edges`](../db/part-07.md#db-091) | [`DELETE`:202](../../../src/db/postgres_production_map/catalog/maps.rs#L202) · [`INSERT`:255](../../../src/db/postgres_production_map/catalog/maps.rs#L255) |
| [`mini_production_map_nodes`](../db/part-08.md#db-092) | [`DELETE`:207](../../../src/db/postgres_production_map/catalog/maps.rs#L207) · [`INSERT`:235](../../../src/db/postgres_production_map/catalog/maps.rs#L235) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`DDL`:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139) · [`INSERT`:61](../../../src/db/postgres_production_map/catalog/maps.rs#L61) |

**Boshqa murojaatlar** [BR-ACCESS-003](../rules/access.md#br-access-003) · [BR-MACHINE-004](../rules/machine.md#br-machine-004) · [BR-MAP-006](../rules/map.md#br-map-006) · [BR-PLAN-008](../rules/plan.md#br-plan-008)

## BR-MAP-002

[BR-MAP-002](../rules/map.md#br-map-002) Buyurtmani tahrirlash · ERP asosiy · [Test](../coverage/map.md#br-map-002)

- **Ijrochi va qaytarish** Saqlagan shaxs tahrir jurnaliga yoziladi. Buyurtmani avval ochgan xodim bilan sinov qarorini qaytadan beruvchi operator boshqa bo‘lishi mumkin. Rang sinovini yangilash [BR-RUN-003](../rules/run.md#br-run-003) ga ta’sir qiladi.
- **Takror va parallel amal** Asl revision, xarita yoki andoza o‘zgargan bo‘lsa eski forma rad. O‘zgargan texnik parametrlar bilan avvalgi Passed dan foydalanish bloklanadi. [PostgreSQL misollari](../../../src/db/postgres_mini_order/order_edit/tests.rs#L846) va [eskirgan qaror](../../../src/db/postgres_mini_order/order_edit/tests.rs#L882) bajarilmagan.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-106](../http/part-05.md#api-106) `GET /v1/mobile/admin/production-maps/order-edit` · [API-107](../http/part-05.md#api-107) `PUT /v1/mobile/admin/production-maps/order-edit`
- **ERP tekshiruvi** [`validate_material_edit`:100](../../../src/core/order_edit.rs#L100) · [`print_preflight_requires_recheck`:357](../../../src/core/order_edit.rs#L357)
- **Tranzaksiya belgilari** [`ON CONFLICT`:66](../../../src/db/postgres_production_map/catalog/maps.rs#L66) · [`BEGIN`:406](../../../src/db/postgres_mini_order/order_edit.rs#L406) · [`COMMIT`:499](../../../src/db/postgres_mini_order/order_edit.rs#L499)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_orders`](../db/part-05.md#db-059) | [`UPDATE`:485](../../../src/db/postgres_mini_order/order_edit.rs#L485) |
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`UPDATE`:469](../../../src/db/postgres_mini_order/order_edit.rs#L469) |
| [`mini_production_map_edges`](../db/part-07.md#db-091) | [`DELETE`:202](../../../src/db/postgres_production_map/catalog/maps.rs#L202) · [`INSERT`:255](../../../src/db/postgres_production_map/catalog/maps.rs#L255) |
| [`mini_production_map_nodes`](../db/part-08.md#db-092) | [`DELETE`:207](../../../src/db/postgres_production_map/catalog/maps.rs#L207) · [`INSERT`:235](../../../src/db/postgres_production_map/catalog/maps.rs#L235) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`DDL`:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139) · [`INSERT`:61](../../../src/db/postgres_production_map/catalog/maps.rs#L61) · [`SELECT`:458](../../../src/db/postgres_mini_order/order_edit.rs#L458) · [`UPDATE`:491](../../../src/db/postgres_mini_order/order_edit.rs#L491) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:473](../../../src/db/postgres_mini_order/order_edit.rs#L473) |

**Boshqa murojaatlar** [BR-MAP-008](../rules/map.md#br-map-008)

## BR-MAP-003

[BR-MAP-003](../rules/map.md#br-map-003) Freeze so‘rovi · ERP asosiy · [Test](../coverage/map.md#br-map-003)

- **Ijrochi va qaytarish** Boshqaruvchi so‘rov yuboradi, amaldagi xodim yoki mos o‘rinbosar xavfsiz to‘xtatadi. Global so‘rovni yechish va bir bosqichni ozod qilish [BR-MAP-004](../rules/map.md#br-map-004) da ajraladi.
- **Takror va parallel amal** Takroriy oddiy so‘rov uchun boshqaruv yana Active bo‘lishi kerak. Oldingi muzlatish ochiq paytida himoyalangan ishni yopish istisnosi [BR-MAP-005](../rules/map.md#br-map-005) da.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-103](../http/part-05.md#api-103) `POST /v1/mobile/admin/production-maps/order-control` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`request_stage_freeze`:11](../../../src/core/production_map/order_control/scoped.rs#L11) · [`request_order_stop`:110](../../../src/core/production_map/order_control/service.rs#L110) · [`queue_action_intent`:36](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L36) · [`request_order_stop`:62](../../../src/core/production_map/order_control/service.rs#L62)
- **Tranzaksiya belgilari** [`FOR UPDATE`:21](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L21) · [`ON CONFLICT`:70](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:226](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L226) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`DDL`:1](../../../migrations/postgres/0025_order_control_state.sql#L1) · [`SELECT`:46](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L46) · [`INSERT`:66](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L66) |
| [`mini_order_freeze_chat_outbox`](../db/part-04.md#db-052) | [`INSERT`:263](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L263) |
| [`mini_order_freeze_requests`](../db/part-05.md#db-053) | [`SELECT`:192](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L192) · [`INSERT`:218](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L218) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:13](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L13) |
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`SELECT`:15](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L15) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:21](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L21) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:14](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L14) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`DDL`:17](../../../migrations/postgres/0162_stage_order_controls.sql#L17) · [`SELECT`:190](../../../src/db/postgres_production_map/order_control/helpers.rs#L190) · [`INSERT`:199](../../../src/db/postgres_production_map/order_control/helpers.rs#L199) |

**Boshqa murojaatlar** [BR-RUN-001](../rules/run.md#br-run-001) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-PAUSE-005](../rules/pause.md#br-pause-005) · [BR-PAUSE-008](../rules/pause.md#br-pause-008) · [BR-CLOSE-006](../rules/close.md#br-close-006) · [BR-CUT-007](../rules/cut.md#br-cut-007) · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005)

## BR-MAP-004

[BR-MAP-004](../rules/map.md#br-map-004) Freeze ni bekor qilish va Unfreeze · ERP asosiy · [Test](../coverage/map.md#br-map-004)

- **Ijrochi va qaytarish** Yechish qarorining o‘z ijrochisi yoziladi. Global muzlatish bekor qilinganda to‘xtab ulgurgan uskunalar qaytishi mumkin, alohida mahalliy to‘siqlar esa saqlanadi.
- **Takror va parallel amal** Birinchi o‘tishdan so‘ng Active holati buyruq kutgan FreezeRequested yoki Frozen ga mos emas. Kechikkan ikkinchi amal avvalgi muzlatish holatini tiklamaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-103](../http/part-05.md#api-103) `POST /v1/mobile/admin/production-maps/order-control`
- **ERP tekshiruvi** [`cancel_stage_freeze_request`:122](../../../src/core/production_map/order_control/scoped.rs#L122) · [`cancel_order_freeze_request`:266](../../../src/core/production_map/order_control/service.rs#L266) · [`restore_frozen_queue_after_unfreeze`:345](../../../src/core/production_map/order_control/service_parts/required_existing_order_id.rs#L345) · [`transition_stage_control`:164](../../../src/core/production_map/order_control/scoped.rs#L164)
- **Tranzaksiya belgilari** [`FOR UPDATE`:21](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L21) · [`ON CONFLICT`:70](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:226](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L226) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:46](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L46) · [`INSERT`:66](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L66) |
| [`mini_order_freeze_chat_outbox`](../db/part-04.md#db-052) | [`INSERT`:263](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L263) |
| [`mini_order_freeze_requests`](../db/part-05.md#db-053) | [`SELECT`:192](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L192) · [`INSERT`:218](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L218) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:13](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L13) |
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`SELECT`:15](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L15) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:21](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L21) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:14](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L14) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:190](../../../src/db/postgres_production_map/order_control/helpers.rs#L190) · [`INSERT`:199](../../../src/db/postgres_production_map/order_control/helpers.rs#L199) |

**Boshqa murojaatlar** [BR-MAP-005](../rules/map.md#br-map-005) · [BR-QOLIP-003](../rules/qolip.md#br-qolip-003)

## BR-MAP-005

[BR-MAP-005](../rules/map.md#br-map-005) Muddatidan avval yopish · ERP + V2 · [Test](../coverage/map.md#br-map-005)

- **Ijrochi va qaytarish** Oldingi freeze so‘rovidagi nishon va xodim saqlanishi mumkin. Erta yopish sababi va tashabbuskori alohida. Oddiy qayta ochish bilan bu yakunni orqaga qaytarib bo‘lmaydi.
- **Takror va parallel amal** Ushbu tekshiruvda eski sabab bilan yangi izoh solishtiriladi. Ayni matn boshqa vakolatli xodimdan kelsa ham mavjud holat qaytadi. Boshqa sabab bilan yozuv almashtirilmaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-103](../http/part-05.md#api-103) `POST /v1/mobile/admin/production-maps/order-control`
- **ERP tekshiruvi** [`request_order_early_close`:43](../../../src/core/production_map/order_control/service.rs#L43) · [`transition_order_control`:304](../../../src/core/production_map/order_control/service.rs#L304) · [`request_order_stop`:66](../../../src/core/production_map/order_control/service.rs#L66) · [`request_order_stop`:77](../../../src/core/production_map/order_control/service.rs#L77)
- **Tranzaksiya belgilari** [`FOR UPDATE`:111](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L111) · [`ON CONFLICT`:122](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L122)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:46](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L46) · [`INSERT`:66](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L66) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:13](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L13) |
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`SELECT`:15](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L15) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:110](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L110) · [`UPDATE`:113](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L113) |
| [`mini_production_order_lifecycle_events`](../db/part-08.md#db-095) | [`INSERT`:117](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L117) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`UPDATE`:128](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L128) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:14](../../../src/db/postgres_production_map/order_control/helpers_parts/save_order_control_state_tx.rs#L14) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:190](../../../src/db/postgres_production_map/order_control/helpers.rs#L190) · [`INSERT`:199](../../../src/db/postgres_production_map/order_control/helpers.rs#L199) |

**Boshqa murojaatlar** [BR-MAP-003](../rules/map.md#br-map-003) · [BR-MAP-017](../rules/map.md#br-map-017)

## BR-MAP-006

[BR-MAP-006](../rules/map.md#br-map-006) Buyurtma ochish · ERP asosiy · [Test](../coverage/map.md#br-map-006)

- **Ijrochi va qaytarish** Takrorni topish yozuv egasi va yaratish kalitiga bog‘liq. Boshqa xodimning andoza ko‘rish huquqi o‘sha natijani o‘z nomidan olishni kafolatlamaydi. Keraksiz yangi orderga [BR-MAP-017](../rules/map.md#br-map-017) shartlari amal qiladi.
- **Takror va parallel amal** Saqlangan fingerprint nomos bo‘lsa order_creation_idempotency_conflict. Kalitsiz yo‘l uchun bu himoya yo‘q. Fork nusxa ID si variantdan tuziladi. Tashqi jadval yozuvi [BR-MAP-016](../rules/map.md#br-map-016) da alohida.
- **V2 konteksti** [`AppRoutes.adminCalculate`](../navigation.md#route-admincalculate) · [`AppRoutes.adminProductionMapTest`](../navigation.md#route-adminproductionmaptest)
- **So‘rov va qabul** [API-162](../http/part-07.md#api-162) `PUT /v1/mobile/admin/production-maps/with-order` · [API-072](../http/part-03.md#api-072) `POST /v1/mobile/admin/production-maps/auto-open`
- **ERP tekshiruvi** [`production_map_save_with_order`:364](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L364) · [`production_map_auto_open`:389](../../../src/http/handlers/admin/production_maps_parts/part_01.rs#L389) · [`save_production_map_with_order`:14](../../../src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs#L14) · [`save_production_map_with_order`:252](../../../src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs#L252)
- **Tranzaksiya belgilari** [`ON CONFLICT`:66](../../../src/db/postgres_production_map/catalog/maps.rs#L66)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_production_map_edges`](../db/part-07.md#db-091) | [`DELETE`:202](../../../src/db/postgres_production_map/catalog/maps.rs#L202) · [`INSERT`:255](../../../src/db/postgres_production_map/catalog/maps.rs#L255) |
| [`mini_production_map_nodes`](../db/part-08.md#db-092) | [`DELETE`:207](../../../src/db/postgres_production_map/catalog/maps.rs#L207) · [`INSERT`:235](../../../src/db/postgres_production_map/catalog/maps.rs#L235) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`DDL`:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139) · [`INSERT`:61](../../../src/db/postgres_production_map/catalog/maps.rs#L61) |

**Boshqa murojaatlar** [BR-MAP-008](../rules/map.md#br-map-008) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-CALC-004](../rules/calc.md#br-calc-004) · [BR-HISTORY-013](../rules/history.md#br-history-013) · [BR-TRAIN-002](../rules/train.md#br-train-002) · [BR-PLAN-002](../rules/plan.md#br-plan-002) · [BR-PLAN-009](../rules/plan.md#br-plan-009) · [BR-CATALOG-009](../rules/catalog.md#br-catalog-009)

## BR-MAP-007

[BR-MAP-007](../rules/map.md#br-map-007) Kutilayotgan buyurtmani ochish · ERP asosiy · [Test](../coverage/map.md#br-map-007)

- **Ijrochi va qaytarish** Ro‘yxatni ko‘rgan operator pending yozuvni ochgan shaxs bo‘lishi shart emas. Ochish huquqi alohida. Tayyor xaritani o‘chirish pendingni qayta yaratishi tasdiqlanmagan.
- **Takror va parallel amal** Qo‘lda ochish va avtomatik urinish bir xil pending ID ga tegsa yakuniy yozuv FOR UPDATE bilan ko‘riladi. Oldingi completion mavjud bo‘lsa ikkinchi buyurtma yaratilmaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-060](../http/part-03.md#api-060) `GET /v1/mobile/admin/pending-orders` · [API-061](../http/part-03.md#api-061) `GET /v1/mobile/admin/pending-orders/image` · [API-162](../http/part-07.md#api-162) `PUT /v1/mobile/admin/production-maps/with-order`
- **ERP tekshiruvi** [`pending_orders`:26](../../../src/http/handlers/admin/pending_orders.rs#L26) · [`save_production_map_with_order`:37](../../../src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs#L37) · [`complete_pending_order`:13](../../../src/http/handlers/admin/production_maps_pending_order.rs#L13)
- **Tranzaksiya belgilari** [`BEGIN`:96](../../../src/db/postgres_production_map/pending_orders.rs#L96) · [`FOR UPDATE`:97](../../../src/db/postgres_production_map/pending_orders.rs#L97) · [`COMMIT`:169](../../../src/db/postgres_production_map/pending_orders.rs#L169) · [`ON CONFLICT`:66](../../../src/db/postgres_production_map/catalog/maps.rs#L66)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_pending_orders`](../db/part-06.md#db-066) | [`SELECT`:53](../../../src/db/postgres_production_map/pending_orders.rs#L53) · [`UPDATE`:162](../../../src/db/postgres_production_map/pending_orders.rs#L162) |
| [`mini_production_map_edges`](../db/part-07.md#db-091) | [`DELETE`:202](../../../src/db/postgres_production_map/catalog/maps.rs#L202) · [`INSERT`:255](../../../src/db/postgres_production_map/catalog/maps.rs#L255) |
| [`mini_production_map_nodes`](../db/part-08.md#db-092) | [`DELETE`:207](../../../src/db/postgres_production_map/catalog/maps.rs#L207) · [`INSERT`:235](../../../src/db/postgres_production_map/catalog/maps.rs#L235) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:109](../../../src/db/postgres_production_map/pending_orders.rs#L109) · [`INSERT`:61](../../../src/db/postgres_production_map/catalog/maps.rs#L61) |
| [`mini_quick_order_images`](../db/part-10.md#db-128) | [`INSERT`:142](../../../src/db/postgres_production_map/pending_orders.rs#L142) |
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`INSERT`:133](../../../src/db/postgres_production_map/pending_orders.rs#L133) |

**Boshqa murojaatlar** [BR-SYNC-010](../rules/sync.md#br-sync-010)

## BR-MAP-008

[BR-MAP-008](../rules/map.md#br-map-008) Hujjat raqami · ERP asosiy · [Test](../coverage/map.md#br-map-008)

- **Ijrochi va qaytarish** Raqamni bergan xodim hujjat yozuvida qoladi. Raqamni qayta tahrirlash buyurtmaning to‘rt xonali order_number qiymatini o‘zgartirmaydi.
- **Takror va parallel amal** Ikki tahrir bitta revision bilan kelsa birinchi saqlashdan keyin ikkinchisining eski versiyasi mos kelmaydi. Oldingi qiymatga qaytish ham yangi revision bilan amalga oshadi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-104](../http/part-05.md#api-104) `GET /v1/mobile/admin/production-maps/order-document-number` · [API-105](../http/part-05.md#api-105) `PUT /v1/mobile/admin/production-maps/order-document-number`
- **ERP tekshiruvi** [`production_map_order_document_number`:30](../../../src/http/handlers/admin/production_maps_order_edit.rs#L30)
- **Tranzaksiya belgilari** [`BEGIN`:31](../../../src/db/postgres_mini_order/document_number.rs#L31) · [`FOR UPDATE`:36](../../../src/db/postgres_mini_order/document_number.rs#L36) · [`COMMIT`:53](../../../src/db/postgres_mini_order/document_number.rs#L53) · [`ON CONFLICT`:69](../../../src/db/postgres_mini_order/document_number.rs#L69)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_document_numbers`](../db/part-04.md#db-051) | [`SELECT`:14](../../../src/db/postgres_mini_order/document_number.rs#L14) · [`INSERT`:67](../../../src/db/postgres_mini_order/document_number.rs#L67) · [`DDL`:1](../../../migrations/postgres/0237_order_document_numbers.sql#L1) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:13](../../../src/db/postgres_mini_order/document_number.rs#L13) |

**Boshqa murojaatlar** [BR-MAP-007](../rules/map.md#br-map-007) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-HISTORY-004](../rules/history.md#br-history-004) · [BR-HISTORY-012](../rules/history.md#br-history-012) · [BR-SYNC-012](../rules/sync.md#br-sync-012)

## BR-MAP-009

[BR-MAP-009](../rules/map.md#br-map-009) Xaritani hisoblab ko‘rish · ERP asosiy · [Test](../coverage/map.md#br-map-009)

- **Ijrochi va qaytarish** Hisoblash natijasidagi vazifa loyihasi apparatchiga ish tayinlamaydi. Noma’lum o‘zgaruvchi aniqlangach hisobni qayta chaqirish mumkin.
- **Takror va parallel amal** Hisoblash buyurtmaning amaliy navbatini egallamaydi. Ikki hisob orasida xarita tahrirlansa natijalarni bir xil dastur bo‘yicha olingan deb bo‘lmaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapTest`](../navigation.md#route-adminproductionmaptest)
- **So‘rov va qabul** [API-151](../http/part-07.md#api-151) `POST /v1/mobile/admin/production-maps/run`
- **ERP tekshiruvi** [`validate_map`:11](../../../src/core/production_map/compiler/validation.rs#L11) · [`validate_rezka_frame_groups`:126](../../../src/core/production_map/compiler/validation.rs#L126) · [`run_map_with_variables`:17](../../../src/core/production_map/compiler/runner.rs#L17)

## BR-MAP-010

[BR-MAP-010](../rules/map.md#br-map-010) Pending Move · ERP asosiy · [Test](../coverage/map.md#br-map-010)

- **Ijrochi va qaytarish** Boshqaruvchi hali boshlanmagan ishni suradi. Operator tayinlovi bunga ergashmaydi. Boshlangan, pauzadagi ish uchun [BR-MAP-011](../rules/map.md#br-map-011) kerak.
- **Takror va parallel amal** Xaritalar bilan ketma-ketliklar birga yozilganda order va apparatlar qulflanadi. Oldingi navbat nomosligi QueueReorderConflict beradi. Bir qismini yozib, qolganini tashlab ketish yo‘li yo‘q.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-094](../http/part-04.md#api-094) `POST /v1/mobile/admin/production-maps/move` · [API-095](../http/part-04.md#api-095) `POST /v1/mobile/admin/production-maps/move-batch`
- **ERP tekshiruvi** [`move_apparatus_batch`:82](../../../src/core/production_map/catalog/service_parts/validate_and_normalize_map_apparatus.rs#L82) · [`persist_pending_move_maps`:230](../../../src/core/production_map/catalog/service_parts/validate_and_normalize_map_apparatus.rs#L230) · [`ensure_normal_map_move_is_pending`:410](../../../src/core/production_map/transfer/service.rs#L410)
- **Tranzaksiya belgilari** [`ON CONFLICT`:66](../../../src/db/postgres_production_map/catalog/maps.rs#L66) · [`BEGIN`:73](../../../src/db/postgres_production_map_parts/maps.rs#L73) · [`Buyurtma va apparat qulfi`:78](../../../src/db/postgres_production_map_parts/maps.rs#L78) · [`COMMIT`:104](../../../src/db/postgres_production_map_parts/maps.rs#L104)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:446](../../../src/db/postgres_production_map/catalog/catalog.rs#L446) |
| [`mini_production_map_edges`](../db/part-07.md#db-091) | [`DELETE`:202](../../../src/db/postgres_production_map/catalog/maps.rs#L202) · [`INSERT`:255](../../../src/db/postgres_production_map/catalog/maps.rs#L255) |
| [`mini_production_map_nodes`](../db/part-08.md#db-092) | [`DELETE`:207](../../../src/db/postgres_production_map/catalog/maps.rs#L207) · [`INSERT`:235](../../../src/db/postgres_production_map/catalog/maps.rs#L235) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`DDL`:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139) · [`INSERT`:61](../../../src/db/postgres_production_map/catalog/maps.rs#L61) |
| [`mini_queue_events`](../db/part-10.md#db-124) | [`INSERT`:454](../../../src/db/postgres_production_map/catalog/catalog.rs#L454) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`INSERT`:444](../../../src/db/postgres_production_map/catalog/catalog.rs#L444) · [`SELECT`:81](../../../src/db/postgres_production_map_parts/maps.rs#L81) |

## BR-MAP-011

[BR-MAP-011](../rules/map.md#br-map-011) Apparatus Transfer · ERP asosiy · [Test](../coverage/map.md#br-map-011)

- **Ijrochi va qaytarish** A dan B ga o‘tkazish asl xodimga B da ishlash huquqini bermaydi. Orqaga o‘tkazish uchun B dan A ga yangi buyruq va tegishli holat kerak. Yangi output va avvalgi tarix alohida.
- **Takror va parallel amal** Kalit bo‘yicha qulf, so‘ng tegishli rezervatsiya, order va apparat qulflari olinadi. Takrorni tanish uchun order va yo‘nalish tekshiriladi. Avvalgi kvitansiya keyinroq ko‘chgan ishni ortga qaytarmaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-070](../http/part-03.md#api-070) `POST /v1/mobile/admin/production-maps/apparatus-transfer`
- **ERP tekshiruvi** [`transfer_apparatus_order`:14](../../../src/core/production_map/transfer/service.rs#L14) · [`transfer_apparatus_order`:97](../../../src/core/production_map/transfer/service.rs#L97) · [`transfer_apparatus_order`:139](../../../src/core/production_map/transfer/service.rs#L139) · [`transfer_apparatus_order`:44](../../../src/core/production_map/transfer/service.rs#L44)
- **Tranzaksiya belgilari** [`BEGIN`:100](../../../src/db/postgres_production_map/transfer/helpers.rs#L100) · [`ON CONFLICT`:141](../../../src/db/postgres_production_map/transfer/helpers.rs#L141) · [`COMMIT`:174](../../../src/db/postgres_production_map/transfer/helpers.rs#L174) · [`FOR SHARE`:188](../../../src/db/postgres_production_map/transfer/helpers.rs#L188) · [`FOR UPDATE`:381](../../../src/db/postgres_production_map/transfer/helpers.rs#L381)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:137](../../../src/db/postgres_production_map/transfer/helpers.rs#L137) |
| [`mini_apparatus_order_transfers`](../db/part-01.md#db-008) | [`INSERT`:130](../../../src/db/postgres_production_map/transfer/helpers.rs#L130) |
| [`mini_apparatus_schedule_reservations`](../db/part-01.md#db-010) | [`SELECT`:106](../../../src/db/postgres_production_map/transfer/helpers.rs#L106) · [`UPDATE`:252](../../../src/db/postgres_production_map/transfer/helpers.rs#L252) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`UPDATE`:243](../../../src/db/postgres_production_map/transfer/helpers.rs#L243) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:207](../../../src/db/postgres_production_map/transfer/helpers.rs#L207) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:379](../../../src/db/postgres_production_map/transfer/helpers.rs#L379) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`SELECT`:395](../../../src/db/postgres_production_map/transfer/helpers.rs#L395) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:204](../../../src/db/postgres_production_map/transfer/helpers.rs#L204) |

**Boshqa murojaatlar** [BR-PAUSE-003](../rules/pause.md#br-pause-003) · [BR-MAP-010](../rules/map.md#br-map-010)

## BR-MAP-012

[BR-MAP-012](../rules/map.md#br-map-012) Stage yakuni · ERP asosiy · [Test](../coverage/map.md#br-map-012)

- **Ijrochi va qaytarish** Bir ijrochi o‘z bosqichini yopgani bilan ikkinchi apparatning hisoboti berilgan bo‘lmaydi. Davom uchun [BR-CLOSE-001](../rules/close.md#br-close-001) yoki qoldiq uchun [BR-WIP-006](../rules/wip.md#br-wip-006) ni tekshiring.
- **Takror va parallel amal** Parallel yakunlar birlashganda oxirgi bosqichning mahalliy holatidan tashqari boshqa faol sessiyalar va kirimlar qayta baholanadi. Eski hisobotdan keyingi yangi ish tarixda saqlanadi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue) · [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence` · [API-159](../http/part-07.md#api-159) `GET /v1/mobile/admin/production-maps/stage-participants`
- **ERP tekshiruvi** [`work_control_projected`:127](../../../src/core/production_map/stage_execution.rs#L127) · [`stage_work_statuses_projected`:196](../../../src/core/production_map/stage_execution.rs#L196) · [`stage_work_statuses_projected`:392](../../../src/core/production_map/stage_execution.rs#L392) · [`work_lifecycle`:407](../../../src/core/production_map/stage_execution.rs#L407)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_layer_remainder_operations`](../db/part-04.md#db-043) | [`SELECT`:49](../../../src/db/postgres_production_map/stage_execution.rs#L49) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`SELECT`:72](../../../src/db/postgres_production_map/stage_execution.rs#L72) |
| [`mini_opening_wip_intakes`](../db/part-04.md#db-048) | [`SELECT`:72](../../../src/db/postgres_production_map/stage_execution.rs#L72) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:35](../../../src/db/postgres_production_map/stage_execution.rs#L35) |
| [`mini_progress_batch_work_inputs`](../db/part-08.md#db-098) | [`SELECT`:45](../../../src/db/postgres_production_map/stage_execution.rs#L45) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:50](../../../src/db/postgres_production_map/stage_execution.rs#L50) |

**Boshqa murojaatlar** [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-HISTORY-003](../rules/history.md#br-history-003) · [BR-HISTORY-012](../rules/history.md#br-history-012)

## BR-MAP-013

[BR-MAP-013](../rules/map.md#br-map-013) Barcha buyurtmalarni favqulodda tozalash · ERP asosiy · [Test](../coverage/map.md#br-map-013)

- **Ijrochi va qaytarish** Alohida ishchi, uskuna yoki smena bilan chegaralanmagan. Oddiy ishni qaytarish boshqaruvlari zaxiradan tiklashni bajarmaydi. Auditda tozalash chaqirilmadi.
- **Takror va parallel amal** Bu yerda qayta yuborish ham yangi zaxira bosqichiga kiradi. PostgreSQL ichidagi qulf zaxira olish bilan barcha tashqi amallarni yagona tranzaksiyaga birlashtirmaydi.
- **V2 konteksti** [`AppRoutes.adminEmergencyReset`](../navigation.md#route-adminemergencyreset)
- **So‘rov va qabul** [API-026](../http/part-02.md#api-026) `POST /v1/mobile/admin/emergency-reset/orders`
- **ERP tekshiruvi** [`reset_orders`:25](../../../src/http/handlers/admin/system/emergency_reset.rs#L25) · [`verified_order_reset_backup`:69](../../../src/http/handlers/admin/system/emergency_reset.rs#L69)
- **Tranzaksiya belgilari** [`BEGIN`:55](../../../src/db/postgres_order_reset_parts/part_01.rs#L55) · [`PG_ADVISORY_XACT_LOCK`:60](../../../src/db/postgres_order_reset_parts/part_01.rs#L60) · [`ON CONFLICT`:164](../../../src/db/postgres_order_reset_parts/part_01.rs#L164) · [`COMMIT`:410](../../../src/db/postgres_order_reset_parts/part_01.rs#L410)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus_order_transfers`](../db/part-01.md#db-008) | [`DELETE`:209](../../../src/db/postgres_order_reset_parts/part_01.rs#L209) · [`SELECT`:394](../../../src/db/postgres_order_reset_parts/part_01.rs#L394) |
| [`mini_apparatus_schedule_reservations`](../db/part-01.md#db-010) | [`DELETE`:215](../../../src/db/postgres_order_reset_parts/part_01.rs#L215) · [`SELECT`:396](../../../src/db/postgres_order_reset_parts/part_01.rs#L396) |
| [`mini_engine_events`](../db/part-02.md#db-024) | [`DELETE`:340](../../../src/db/postgres_order_reset_parts/part_01.rs#L340) · [`SELECT`:400](../../../src/db/postgres_order_reset_parts/part_01.rs#L400) |
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`DELETE`:221](../../../src/db/postgres_order_reset_parts/part_01.rs#L221) · [`SELECT`:398](../../../src/db/postgres_order_reset_parts/part_01.rs#L398) |
| [`mini_idempotency_keys`](../db/part-03.md#db-029) | [`DELETE`:346](../../../src/db/postgres_order_reset_parts/part_01.rs#L346) · [`SELECT`:402](../../../src/db/postgres_order_reset_parts/part_01.rs#L402) |
| [`mini_laminatsiya_astatka_reports`](../db/part-04.md#db-042) | [`DELETE`:227](../../../src/db/postgres_order_reset_parts/part_01.rs#L227) · [`SELECT`:73](../../../src/db/postgres_order_reset_parts/part_02.rs#L73) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`DELETE`:308](../../../src/db/postgres_order_reset_parts/part_01.rs#L308) · [`SELECT`:378](../../../src/db/postgres_order_reset_parts/part_01.rs#L378) |
| [`mini_opening_wip_intakes`](../db/part-04.md#db-048) | [`DELETE`:314](../../../src/db/postgres_order_reset_parts/part_01.rs#L314) · [`SELECT`:380](../../../src/db/postgres_order_reset_parts/part_01.rs#L380) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:79](../../../src/db/postgres_order_reset_parts/part_02.rs#L79) |
| [`mini_order_freeze_requests`](../db/part-05.md#db-053) | [`SELECT`:81](../../../src/db/postgres_order_reset_parts/part_02.rs#L81) |
| [`mini_order_products`](../db/part-05.md#db-056) | [`DELETE`:320](../../../src/db/postgres_order_reset_parts/part_01.rs#L320) · [`SELECT`:364](../../../src/db/postgres_order_reset_parts/part_01.rs#L364) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`DELETE`:284](../../../src/db/postgres_order_reset_parts/part_01.rs#L284) · [`SELECT`:374](../../../src/db/postgres_order_reset_parts/part_01.rs#L374) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`DELETE`:278](../../../src/db/postgres_order_reset_parts/part_01.rs#L278) · [`SELECT`:372](../../../src/db/postgres_order_reset_parts/part_01.rs#L372) |
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:73](../../../src/db/postgres_order_reset_parts/part_01.rs#L73) · [`DELETE`:334](../../../src/db/postgres_order_reset_parts/part_01.rs#L334) |
| [`mini_paddon_items`](../db/part-05.md#db-060) | [`DELETE`:290](../../../src/db/postgres_order_reset_parts/part_01.rs#L290) · [`SELECT`:116](../../../src/db/postgres_order_reset_parts/part_02.rs#L116) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`DELETE`:296](../../../src/db/postgres_order_reset_parts/part_01.rs#L296) |
| [`mini_pending_orders`](../db/part-06.md#db-066) | [`DELETE`:331](../../../src/db/postgres_order_reset_parts/part_01.rs#L331) · [`SELECT`:363](../../../src/db/postgres_order_reset_parts/part_01.rs#L363) |
| [`mini_preparation_production_order_notes`](../db/part-07.md#db-083) | [`DELETE`:186](../../../src/db/postgres_order_reset_parts/part_01.rs#L186) · [`SELECT`:388](../../../src/db/postgres_order_reset_parts/part_01.rs#L388) |
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`DELETE`:265](../../../src/db/postgres_order_reset_parts/part_01.rs#L265) · [`SELECT`:370](../../../src/db/postgres_order_reset_parts/part_01.rs#L370) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:79](../../../src/db/postgres_order_reset_parts/part_01.rs#L79) · [`DELETE`:326](../../../src/db/postgres_order_reset_parts/part_01.rs#L326) |
| [`mini_progress_batch_corrections`](../db/part-08.md#db-096) | [`DELETE`:174](../../../src/db/postgres_order_reset_parts/part_01.rs#L174) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`DELETE`:302](../../../src/db/postgres_order_reset_parts/part_01.rs#L302) · [`SELECT`:376](../../../src/db/postgres_order_reset_parts/part_01.rs#L376) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:160](../../../src/db/postgres_order_reset_parts/part_01.rs#L160) · [`DELETE`:191](../../../src/db/postgres_order_reset_parts/part_01.rs#L191) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`INSERT`:137](../../../src/db/postgres_order_reset_parts/part_01.rs#L137) |
| [`mini_qolip_order_notes`](../db/part-09.md#db-108) | [`DELETE`:180](../../../src/db/postgres_order_reset_parts/part_01.rs#L180) · [`SELECT`:386](../../../src/db/postgres_order_reset_parts/part_01.rs#L386) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`DELETE`:251](../../../src/db/postgres_order_reset_parts/part_01.rs#L251) · [`SELECT`:368](../../../src/db/postgres_order_reset_parts/part_01.rs#L368) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`UPDATE`:270](../../../src/db/postgres_order_reset_parts/part_01.rs#L270) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`DELETE`:257](../../../src/db/postgres_order_reset_parts/part_01.rs#L257) · [`SELECT`:366](../../../src/db/postgres_order_reset_parts/part_01.rs#L366) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`DELETE`:239](../../../src/db/postgres_order_reset_parts/part_01.rs#L239) · [`SELECT`:382](../../../src/db/postgres_order_reset_parts/part_01.rs#L382) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:384](../../../src/db/postgres_order_reset_parts/part_01.rs#L384) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:104](../../../src/db/postgres_order_reset_parts/part_01.rs#L104) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`UPDATE`:89](../../../src/db/postgres_order_reset_parts/part_01.rs#L89) · [`SELECT`:83](../../../src/db/postgres_order_reset_parts/part_02.rs#L83) |
| [`mini_returned_paint_images`](../db/part-11.md#db-142) | [`DELETE`:203](../../../src/db/postgres_order_reset_parts/part_01.rs#L203) · [`SELECT`:392](../../../src/db/postgres_order_reset_parts/part_01.rs#L392) |
| [`mini_returned_paint_requests`](../db/part-11.md#db-143) | [`DELETE`:197](../../../src/db/postgres_order_reset_parts/part_01.rs#L197) · [`SELECT`:390](../../../src/db/postgres_order_reset_parts/part_01.rs#L390) |
| [`mini_rezka_astatka_reports`](../db/part-12.md#db-145) | [`DELETE`:233](../../../src/db/postgres_order_reset_parts/part_01.rs#L233) · [`SELECT`:75](../../../src/db/postgres_order_reset_parts/part_02.rs#L75) |

**Boshqa murojaatlar** [BR-MAP-017](../rules/map.md#br-map-017) · [BR-TRAIN-007](../rules/train.md#br-train-007)

## BR-MAP-014

[BR-MAP-014](../rules/map.md#br-map-014) Telegramdan pending qabul qilish · ERP alohida · [Test](../coverage/map.md#br-map-014)

- **Ijrochi va qaytarish** Telegram foydalanuvchisi draft egasi. Ishlab chiqarish uchun pendingni ochish [BR-MAP-007](../rules/map.md#br-map-007) orqali boshqa vakolatli shaxsga o‘tishi mumkin. Katalogda avval yaratilgan mijozni rad etilgan draft o‘chirmaydi.
- **Takror va parallel amal** Ayni pending kalitidagi raqobatli yozuvdan so‘ng saqlangan qator olinadi. Boshqa Telegram egasi uning ma’lumotini o‘z nomidan qayta yozolmaydi.
- **Kirish** Ichki integratsiya.
- **ERP tekshiruvi** [`validate`:39](../../../src/core/pending_orders.rs#L39)
- **Tranzaksiya belgilari** [`ON CONFLICT`:41](../../../src/db/postgres_production_map/pending_orders.rs#L41)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_pending_orders`](../db/part-06.md#db-066) | [`INSERT`:40](../../../src/db/postgres_production_map/pending_orders.rs#L40) · [`DDL`:1](../../../migrations/postgres/0111_telegram_pending_orders.sql#L1) |

## BR-MAP-015

[BR-MAP-015](../rules/map.md#br-map-015) Pendingdan avtomatik xarita ochish · ERP asosiy · [Test](../coverage/map.md#br-map-015)

- **Ijrochi va qaytarish** Botdagi yaratuvchi va qo‘lda tugatuvchi alohida. Avtomatik yaratish ishlamagan yozuvni ro‘yxatda topish mumkin. Qayta tasdiq xabari yangi order ochishini anglatmaydi.
- **Takror va parallel amal** Ikkinchi urinish saqlangan completionni tekshiradi. Yangi natija bo‘lmasa jadval va jonli xabarni yana yozish shartini [BR-MAP-007](../rules/map.md#br-map-007) · [BR-MAP-016](../rules/map.md#br-map-016) bilan solishtiring.
- **Kirish** Ichki integratsiya.
- **ERP tekshiruvi** [`persist_pending_order`:107](../../../src/telegram/service_parts/part_02.rs#L107) · [`complete`:50](../../../src/telegram/automatic_orders.rs#L50) · [`complete`:85](../../../src/telegram/automatic_orders.rs#L85) · [`confirm_order`:34](../../../src/telegram/bot/parts/confirm_order.rs#L34)
- **Tranzaksiya belgilari** [`BEGIN`:96](../../../src/db/postgres_production_map/pending_orders.rs#L96) · [`FOR UPDATE`:97](../../../src/db/postgres_production_map/pending_orders.rs#L97) · [`COMMIT`:169](../../../src/db/postgres_production_map/pending_orders.rs#L169) · [`ON CONFLICT`:66](../../../src/db/postgres_production_map/catalog/maps.rs#L66)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_pending_orders`](../db/part-06.md#db-066) | [`SELECT`:97](../../../src/db/postgres_production_map/pending_orders.rs#L97) · [`UPDATE`:162](../../../src/db/postgres_production_map/pending_orders.rs#L162) |
| [`mini_production_map_edges`](../db/part-07.md#db-091) | [`DELETE`:202](../../../src/db/postgres_production_map/catalog/maps.rs#L202) · [`INSERT`:255](../../../src/db/postgres_production_map/catalog/maps.rs#L255) |
| [`mini_production_map_nodes`](../db/part-08.md#db-092) | [`DELETE`:207](../../../src/db/postgres_production_map/catalog/maps.rs#L207) · [`INSERT`:235](../../../src/db/postgres_production_map/catalog/maps.rs#L235) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:109](../../../src/db/postgres_production_map/pending_orders.rs#L109) · [`INSERT`:61](../../../src/db/postgres_production_map/catalog/maps.rs#L61) |
| [`mini_quick_order_images`](../db/part-10.md#db-128) | [`INSERT`:142](../../../src/db/postgres_production_map/pending_orders.rs#L142) |
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`INSERT`:133](../../../src/db/postgres_production_map/pending_orders.rs#L133) |

## BR-MAP-016

[BR-MAP-016](../rules/map.md#br-map-016) Buyurtmani tashqi jadvalga chiqarish · ERP alohida · [Test](../coverage/map.md#br-map-016)

- **Ijrochi va qaytarish** Jadvalga yozuvchi integratsiya orderni yaratuvchi xodimdan alohida. Order tahriri yoki o‘chirilishi tashqi qatorni avtomatik tuzatishini tasdiqlovchi dalil topilmadi.
- **Takror va parallel amal** Oldindan mavjud kod qayta qo‘shilmaydi. Ikki yuboruvchi kod hali yo‘qligini bir vaqtda o‘qisa bir martalik append kafolati aniqlanmadi.
- **So‘rov va qabul** [API-162](../http/part-07.md#api-162) `PUT /v1/mobile/admin/production-maps/with-order` · [API-072](../http/part-03.md#api-072) `POST /v1/mobile/admin/production-maps/auto-open`
- **ERP tekshiruvi** [`save_production_map_with_order`:234](../../../src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs#L234) · [`save_production_map_with_order`:334](../../../src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs#L334) · [`spawn_order_sheet_append`:388](../../../src/http/handlers/admin/production_maps_save_helpers.rs#L388) · [`complete_pending_order`:98](../../../src/http/handlers/admin/production_maps_pending_order.rs#L98)

## BR-MAP-017

[BR-MAP-017](../rules/map.md#br-map-017) Buyurtmani o‘chirish · ERP + V2 · [Test](../coverage/map.md#br-map-017)

- **Ijrochi va qaytarish** Boshqaruvchining o‘chirish huquqi worker tarixi va kirim to‘siqlarini bekor qilmaydi. Bu tarmoqda o‘chirilgan yagona buyurtmani qaytarish amali aniqlanmadi.
- **Takror va parallel amal** Guard ichida to‘siqlar, PostgreSQL ichida erta yopish tarixi tekshiriladi. Oldingi 409 dan so‘ng sabablar yangidan hisoblanadi. Muvaffaqiyatli o‘chirishni takrorlashda eski javobni qaytarish kafolati topilmadi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **V2 holati yoki taqdimot** [`_showOrderActions`:2931](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2931) · [`_runOrderControlAction`:2993](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2993)
- **So‘rov va qabul** [API-103](../http/part-05.md#api-103) `POST /v1/mobile/admin/production-maps/order-control`
- **ERP tekshiruvi** [`delete_order`:346](../../../src/core/production_map/order_control/service.rs#L346) · [`delete_order`:389](../../../src/core/production_map/order_control/service.rs#L389) · [`delete_order`:417](../../../src/core/production_map/order_control/service.rs#L417) · [`order_flow_evidence`:165](../../../src/core/production_map/order_control/service_parts/required_existing_order_id.rs#L165)
- **Tranzaksiya belgilari** [`BEGIN`:315](../../../src/db/postgres_production_map/catalog/catalog.rs#L315) · [`FOR UPDATE`:332](../../../src/db/postgres_production_map/catalog/catalog.rs#L332) · [`COMMIT`:374](../../../src/db/postgres_production_map/catalog/catalog.rs#L374)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:320](../../../src/db/postgres_production_map/catalog/catalog.rs#L320) |
| [`mini_orders`](../db/part-05.md#db-059) | [`DELETE`:368](../../../src/db/postgres_production_map/catalog/catalog.rs#L368) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:332](../../../src/db/postgres_production_map/catalog/catalog.rs#L332) · [`DELETE`:362](../../../src/db/postgres_production_map/catalog/catalog.rs#L362) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`UPDATE`:345](../../../src/db/postgres_production_map/catalog/catalog.rs#L345) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`DELETE`:339](../../../src/db/postgres_production_map/catalog/catalog.rs#L339) |

**Boshqa murojaatlar** [BR-QUEUE-002](../rules/queue.md#br-queue-002)
