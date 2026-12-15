# Navbat va reja · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-queue) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/queue.md) · [Kirish va SQL](../trace/queue.md) · [Sinovlar](../coverage/queue.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-QUEUE-001

[BR-QUEUE-001](../rules/queue.md#br-queue-001) Navbatni yig‘ish · ERP asosiy · [Test](../coverage/queue.md#br-queue-001)

- **Ijrochi va qaytarish** Ro‘yxatni hisoblash ishni ko‘rayotgan shaxsga o‘tkazmaydi. Tartibni o‘zgartirish uchun [BR-QUEUE-004](../rules/queue.md#br-queue-004) yoki [BR-QUEUE-005](../rules/queue.md#br-queue-005) alohida bajariladi.
- **Takror va parallel amal** O‘qish takrorida saqlangan ketma-ketlik va hozir ko‘rinadigan buyurtmalar yana birlashtiriladi. Bir vaqtning o‘zida o‘zgargan xarita avvalgi natijani eskirtirishi mumkin.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`effective_apparatus_sequence_excluding`:12](../../../src/core/production_map/queue/sequence.rs#L12) · [`effective_apparatus_sequences`:8](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L8)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`SELECT`:384](../../../src/db/postgres_production_map/catalog/catalog.rs#L384) |

**Boshqa murojaatlar** [BR-MAP-017](../rules/map.md#br-map-017) · [BR-SYNC-001](../rules/sync.md#br-sync-001)

## BR-QUEUE-002

[BR-QUEUE-002](../rules/queue.md#br-queue-002) Navbat ustuvorligi · ERP asosiy · [Test](../coverage/queue.md#br-queue-002)

- **Ijrochi va qaytarish** Bitta apparatga biriktirilgan ikki operator bir xil bandlikka qaraydi. Birinchisi ishni to‘xtatgach ikkinchi xodim uchun Resume va navbat shartlari yana tekshiriladi.
- **Takror va parallel amal** Tanlash erkin bo‘lsa ham ikki ishni birdan boshlashga ruxsat yo‘q. Qaror bilan yozuv orasidagi holat o‘zgarishi [BR-RUN-001](../rules/run.md#br-run-001) · [BR-RUN-008](../rules/run.md#br-run-008) orqali tekshiriladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`first_actionable_order_id`:50](../../../src/core/production_map/queue/sequence.rs#L50) · [`apply_queue_action`:7](../../../src/core/production_map/queue/actions.rs#L7) · [`apply_unordered_queue_action`:30](../../../src/core/production_map/queue/actions.rs#L30) · [`is_active`:47](../../../src/core/production_map/queue/state.rs#L47)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_queue_states`](../db/part-10.md#db-127) | [`DDL`:259](../../../migrations/postgres/0001_mini_erp_foundation.sql#L259) |

**Boshqa murojaatlar** [BR-QUEUE-001](../rules/queue.md#br-queue-001) · [BR-QUEUE-007](../rules/queue.md#br-queue-007) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-SYNC-011](../rules/sync.md#br-sync-011)

## BR-QUEUE-003

[BR-QUEUE-003](../rules/queue.md#br-queue-003) Siyosatni almashtirish · ERP asosiy · [Test](../coverage/queue.md#br-queue-003)

- **Ijrochi va qaytarish** Navbatni boshqaruvchi bilan uskunada ishlovchi boshqa shaxs bo‘lishi mumkin. Oldingi tartibga qaytish ham yangi vakolatli siyosat yozuvini talab qiladi.
- **Takror va parallel amal** Yozuv kutilgan versiyaga tayanadi. Oldin tanlangan Start yoki Resume uchun siyosat versiyasi o‘zgargani yozishdan oldin tekshiriladi. Eski tugma yangi intizomga kafolat bermaydi.
- **V2 konteksti** [`AppRoutes.adminQueuePolicies`](../navigation.md#route-adminqueuepolicies)
- **So‘rov va qabul** [API-141](../http/part-06.md#api-141) `GET /v1/mobile/admin/production-maps/queue-policies` · [API-142](../http/part-06.md#api-142) `PUT /v1/mobile/admin/production-maps/queue-policies`
- **ERP tekshiruvi** [`apparatus_queue_policy_records`:449](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L449)
- **Tranzaksiya belgilari** [`ON CONFLICT`:108](../../../src/db/postgres_canonical_apparatus/projections.rs#L108)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus_queue_policies`](../db/part-01.md#db-009) | [`INSERT`:104](../../../src/db/postgres_canonical_apparatus/projections.rs#L104) |

**Boshqa murojaatlar** [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-MATERIAL-009](../rules/material.md#br-material-009)

## BR-QUEUE-004

[BR-QUEUE-004](../rules/queue.md#br-queue-004) Bitta o‘rinni siljitish · ERP + V2 · [Test](../coverage/queue.md#br-queue-004)

- **Ijrochi va qaytarish** Kvitansiya kaliti apparat, ijrochining roli, ref va so‘rov kalitidan iborat. Ikkinchi operator avvalgi javobni o‘z kaliti bilan olmaydi. Orqaga surish joriy versiyali boshqa buyruq.
- **Takror va parallel amal** Tartiblangan buyurtmalar va uskuna qulfidan so‘ng bir xil buyruqning saqlangan javobi qaytishi mumkin. Boshqa payload QueueReorderIdempotencyConflict beradi. Yangi buyruq versiya va to‘siqlarni qayta tekshiradi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-157](../http/part-07.md#api-157) `POST /v1/mobile/admin/production-maps/sequence` · [API-158](../http/part-07.md#api-158) `PUT /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`apply`:195](../../../src/core/production_map/sequence_move.rs#L195) · [`save_apparatus_sequence`:184](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L184)
- **Tranzaksiya belgilari** [`BEGIN`:41](../../../src/db/postgres_production_map/sequence_move.rs#L41) · [`ON CONFLICT`:158](../../../src/db/postgres_production_map/sequence_move.rs#L158) · [`COMMIT`:216](../../../src/db/postgres_production_map/sequence_move.rs#L216) · [`Tartiblangan buyurtmalar`:72](../../../src/db/postgres_production_map/sequence_move.rs#L72)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:157](../../../src/db/postgres_production_map/sequence_move.rs#L157) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:125](../../../src/db/postgres_production_map/sequence_move.rs#L125) |
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`SELECT`:130](../../../src/db/postgres_production_map/sequence_move.rs#L130) |
| [`mini_queue_events`](../db/part-10.md#db-124) | [`INSERT`:172](../../../src/db/postgres_production_map/sequence_move.rs#L172) |
| [`mini_queue_reorder_commands`](../db/part-10.md#db-125) | [`SELECT`:75](../../../src/db/postgres_production_map/sequence_move.rs#L75) · [`INSERT`:196](../../../src/db/postgres_production_map/sequence_move.rs#L196) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`SELECT`:108](../../../src/db/postgres_production_map/sequence_move.rs#L108) · [`INSERT`:156](../../../src/db/postgres_production_map/sequence_move.rs#L156) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:118](../../../src/db/postgres_production_map/sequence_move.rs#L118) |

**Boshqa murojaatlar** [BR-PAUSE-004](../rules/pause.md#br-pause-004) · [BR-MAP-010](../rules/map.md#br-map-010) · [BR-CUT-003](../rules/cut.md#br-cut-003) · [BR-SYNC-005](../rules/sync.md#br-sync-005) · [BR-SYNC-011](../rules/sync.md#br-sync-011)

## BR-QUEUE-005

[BR-QUEUE-005](../rules/queue.md#br-queue-005) Butun navbatni yozish · ERP asosiy · [Test](../coverage/queue.md#br-queue-005)

- **Ijrochi va qaytarish** Barcha satrlarni yozish huquqi ijrochilarni almashtirmaydi. Bitta joyni qaytarish va avvalgi to‘liq tartibni yozish ikki xil kirish yo‘li.
- **Takror va parallel amal** Apparat bo‘yicha himoya ichida faol sinov va ko‘rinish qayta baholanadi. Ikki to‘liq ro‘yxat uchun bitta elementni surishdagi request va receipt taqqoslashiga tayanib bo‘lmaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-158](../http/part-07.md#api-158) `PUT /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`save_apparatus_sequence`:114](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L114) · [`save_apparatus_sequence`:246](../../../src/core/production_map/queue/service_parts/apparatus_sequences.rs#L246)
- **Tranzaksiya belgilari** [`ON CONFLICT`:447](../../../src/db/postgres_production_map/catalog/catalog.rs#L447)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:446](../../../src/db/postgres_production_map/catalog/catalog.rs#L446) |
| [`mini_queue_events`](../db/part-10.md#db-124) | [`INSERT`:454](../../../src/db/postgres_production_map/catalog/catalog.rs#L454) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`INSERT`:444](../../../src/db/postgres_production_map/catalog/catalog.rs#L444) |

## BR-QUEUE-006

[BR-QUEUE-006](../rules/queue.md#br-queue-006) Quvvat va tanaffus · ERP asosiy · [Test](../coverage/queue.md#br-queue-006)

- **Ijrochi va qaytarish** Uskunaning ish vaqti shu apparatdagi barcha ijrochilarga ta’sir qiladi. Oddiy ishchi ish boshlash huquqi bilan downtime ni tahrirlay olmaydi.
- **Takror va parallel amal** PostgreSQL uskuna qulfidan keyin downtime ID bo‘yicha kiritadi yoki yangilaydi. Vaqt topish va bandlash o‘rtasida yangi tanaffus qo‘shilsa [BR-QUEUE-007](../rules/queue.md#br-queue-007) ham to‘qnashuvni tekshiradi.
- **V2 konteksti** [`AppRoutes.adminApparatusSettings`](../navigation.md#route-adminapparatussettings)
- **So‘rov va qabul** [API-075](../http/part-04.md#api-075) `GET /v1/mobile/admin/production-maps/capacity` · [API-076](../http/part-04.md#api-076) `PUT /v1/mobile/admin/production-maps/capacity` · [API-077](../http/part-04.md#api-077) `POST /v1/mobile/admin/production-maps/capacity/downtime` · [API-078](../http/part-04.md#api-078) `PUT /v1/mobile/admin/production-maps/capacity/downtime`
- **V2 yo‘li tasdiqlanmagan** [API-078](../http/part-04.md#api-078)
- **ERP tekshiruvi** [`normalize_downtime`:360](../../../src/core/production_map/capacity/service.rs#L360) · [`ensure_apparatus_execution_capacity`:15](../../../src/core/production_map/capacity/service.rs#L15)
- **Tranzaksiya belgilari** [`BEGIN`:46](../../../src/db/postgres_production_map/capacity/helpers.rs#L46) · [`ON CONFLICT`:55](../../../src/db/postgres_production_map/capacity/helpers.rs#L55) · [`COMMIT`:77](../../../src/db/postgres_production_map/capacity/helpers.rs#L77) · [`Apparat qulfi`:49](../../../src/db/postgres_production_map/capacity/helpers.rs#L49)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus_capacity_profiles`](../db/part-01.md#db-003) | [`INSERT`:160](../../../src/db/postgres_canonical_apparatus/projections.rs#L160) |
| [`mini_apparatus_downtimes`](../db/part-01.md#db-006) | [`INSERT`:51](../../../src/db/postgres_production_map/capacity/helpers.rs#L51) |

## BR-QUEUE-007

[BR-QUEUE-007](../rules/queue.md#br-queue-007) Vaqt band qilish · ERP asosiy · [Test](../coverage/queue.md#br-queue-007)

- **Ijrochi va qaytarish** Takrorni tanishda order va asosiy apparat solishtiriladi. Actor alohida kalit tarkibida ko‘rinmadi. Bekor qilish [BR-QUEUE-008](../rules/queue.md#br-queue-008) orqali.
- **Takror va parallel amal** PostgreSQL kalit, rezervatsiya va apparatni qulflaydi. Rejasiz faol ish, downtime va band slotlarni yana tekshiradi. Muqobil uskuna tanlangan takrorda [alohida sinov](../TESTS.md#sinov-yetishmagan-joylar) bor.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-154](../http/part-07.md#api-154) `POST /v1/mobile/admin/production-maps/schedule`
- **ERP tekshiruvi** [`schedule_apparatus_order`:114](../../../src/core/production_map/capacity/service.rs#L114) · [`normalize_schedule_request`:382](../../../src/core/production_map/capacity/service.rs#L382) · [`reserves_capacity`:129](../../../src/core/production_map/capacity/mod.rs#L129) · [`schedule_apparatus_order`:136](../../../src/core/production_map/capacity/service.rs#L136)
- **Tranzaksiya belgilari** [`BEGIN`:148](../../../src/db/postgres_production_map/capacity/helpers.rs#L148) · [`FOR UPDATE`:166](../../../src/db/postgres_production_map/capacity/helpers.rs#L166) · [`COMMIT`:179](../../../src/db/postgres_production_map/capacity/helpers.rs#L179) · [`Kalit qulfi`:151](../../../src/db/postgres_production_map/capacity/helpers.rs#L151)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:103](../../../src/db/postgres_production_map/capacity/helpers.rs#L103) |
| [`mini_apparatus_downtimes`](../db/part-01.md#db-006) | [`SELECT`:198](../../../src/db/postgres_production_map/capacity/helpers.rs#L198) |
| [`mini_apparatus_schedule_reservations`](../db/part-01.md#db-010) | [`SELECT`:102](../../../src/db/postgres_production_map/capacity/helpers.rs#L102) · [`INSERT`:212](../../../src/db/postgres_production_map/capacity/helpers.rs#L212) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:192](../../../src/db/postgres_production_map/capacity/helpers.rs#L192) |

**Boshqa murojaatlar** [BR-QUEUE-006](../rules/queue.md#br-queue-006) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001)

## BR-QUEUE-008

[BR-QUEUE-008](../rules/queue.md#br-queue-008) Rezervatsiyani bekor qilish · ERP asosiy · [Test](../coverage/queue.md#br-queue-008)

- **Ijrochi va qaytarish** Avval band qilgan xodimga tenglik sharti saqlashda ko‘rinmadi. Vakolatli bekor qiluvchi actor sifatida yoziladi. Yangi bandlik [BR-QUEUE-007](../rules/queue.md#br-queue-007) da alohida kalit bilan olinadi.
- **Takror va parallel amal** Rezervatsiya va apparat qulfidan keyin holat FOR UPDATE bilan olinadi. Ikkinchi cancel, shuningdek Start sabab Active bo‘lib ulgurgan rezervatsiya rad etiladi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-155](../http/part-07.md#api-155) `POST /v1/mobile/admin/production-maps/schedule/cancel`
- **ERP tekshiruvi** [`cancel_apparatus_schedule_reservation`:272](../../../src/core/production_map/capacity/service.rs#L272) · [`cancel_apparatus_schedule_reservation`:96](../../../src/core/production_map/capacity/memory_store.rs#L96)
- **Tranzaksiya belgilari** [`BEGIN`:260](../../../src/db/postgres_production_map/capacity/helpers.rs#L260) · [`FOR UPDATE`:289](../../../src/db/postgres_production_map/capacity/helpers.rs#L289) · [`COMMIT`:317](../../../src/db/postgres_production_map/capacity/helpers.rs#L317) · [`Rezervatsiya qulfi`:263](../../../src/db/postgres_production_map/capacity/helpers.rs#L263)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:103](../../../src/db/postgres_production_map/capacity/helpers.rs#L103) |
| [`mini_apparatus_schedule_reservations`](../db/part-01.md#db-010) | [`SELECT`:102](../../../src/db/postgres_production_map/capacity/helpers.rs#L102) · [`UPDATE`:306](../../../src/db/postgres_production_map/capacity/helpers.rs#L306) |
