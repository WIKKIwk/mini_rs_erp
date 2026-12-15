# Start va skanni qaytarish · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-cancel) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/cancel.md) · [Kirish va SQL](../trace/cancel.md) · [Sinovlar](../coverage/cancel.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-CANCEL-001

[BR-CANCEL-001](../rules/cancel.md#br-cancel-001) Cancel Start · ERP + V2 · [Test](../coverage/cancel.md#br-cancel-001)

- **Ijrochi va qaytarish** Yangi nazorat nuqtasi uchun xodim roli farqini [C-12](../inconsistencies.md#c-12) da ko‘ring. Birinchi ijroda token va ref, oldingi muvaffaqiyatni tanishda rol ham tekshiriladi. Bir ref va ikki roldagi holat [Q-08](../open-questions.md#q-08) da ochiq.
- **Takror va parallel amal** Buyurtma va apparat qulfidan so‘ng avvalgi kvitansiya qidiriladi. Keyingi sessiyani o‘chirib yubormaslik uchun mos kvitansiyada qaytiladi. Yangi bekor qilish oldidan sessiya FOR UPDATE bilan olinadi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_runWorkerCancelStart`:36](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/cancel_start.dart#L36) · [`_workerCancelStartControl`:23](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/cancel_start.dart#L23)
- **So‘rov va qabul** [API-074](../http/part-04.md#api-074) `POST /v1/mobile/admin/production-maps/cancel-start`
- **ERP tekshiruvi** [`control`:27](../../../src/core/production_map/cancel_start.rs#L27) · [`cancel_started_work`:66](../../../src/core/production_map/cancel_start.rs#L66) · [`prepare_apparatus_queue_action_with_progress`:466](../../../src/core/production_map/queue/execution.rs#L466) · [`build_started_progress`:78](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L78)
- **Tranzaksiya belgilari** [`BEGIN`:188](../../../src/db/postgres_production_map/cancel_start.rs#L188) · [`FOR UPDATE`:214](../../../src/db/postgres_production_map/cancel_start.rs#L214) · [`COMMIT`:339](../../../src/db/postgres_production_map/cancel_start.rs#L339)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_layer_roll_readings`](../db/part-04.md#db-044) | [`SELECT`:252](../../../src/db/postgres_production_map/cancel_start.rs#L252) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:234](../../../src/db/postgres_production_map/cancel_start.rs#L234) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:253](../../../src/db/postgres_production_map/cancel_start.rs#L253) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:214](../../../src/db/postgres_production_map/cancel_start.rs#L214) · [`DELETE`:306](../../../src/db/postgres_production_map/cancel_start.rs#L306) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:257](../../../src/db/postgres_production_map/cancel_start.rs#L257) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:254](../../../src/db/postgres_production_map/cancel_start.rs#L254) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:192](../../../src/db/postgres_production_map/cancel_start.rs#L192) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:231](../../../src/db/postgres_production_map/cancel_start.rs#L231) · [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:235](../../../src/db/postgres_production_map/cancel_start.rs#L235) |

**Boshqa murojaatlar** [BR-ACCESS-002](../rules/access.md#br-access-002) · [BR-MACHINE-001](../rules/machine.md#br-machine-001) · [BR-MACHINE-003](../rules/machine.md#br-machine-003) · [BR-QUEUE-008](../rules/queue.md#br-queue-008) · [BR-PAUSE-003](../rules/pause.md#br-pause-003)

## BR-CANCEL-002

[BR-CANCEL-002](../rules/cancel.md#br-cancel-002) Checkpoint solishtirish · ERP asosiy · [Test](../coverage/cancel.md#br-cancel-002)

- **Ijrochi va qaytarish** Xaritadagi istisnoga moslik ishchi vakolatini oshirmaydi. Qaytarish uchun [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) yoki [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) ning o‘z shartlari ham kerak.
- **Takror va parallel amal** Tekshiruv qayta bajarilsa joriy xarita dastlabki nusxa bilan solishtiriladi. Oradagi tahrir ruxsat etilgan o‘zgarishga kirmasa eski token xaritani ustidan yoza olmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-074](../http/part-04.md#api-074) `POST /v1/mobile/admin/production-maps/cancel-start` · [API-153](../http/part-07.md#api-153) `POST /v1/mobile/admin/production-maps/scanned-wips/return`

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:465](../../../src/db/postgres_production_map/scanned_wip.rs#L465) |

**Boshqa murojaatlar** [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-MAP-001](../rules/map.md#br-map-001)

## BR-CANCEL-003

[BR-CANCEL-003](../rules/cancel.md#br-cancel-003) Resursni tiklash · ERP asosiy · [Test](../coverage/cancel.md#br-cancel-003)

- **Ijrochi va qaytarish** Materialni qaytarish butun Start yoki oxirgi kirimni ajratish ichida ishlaydi. Ta’minotchi keyin o‘zgartirgan materialga avvalgi ishchi eski qiymatni majburan yozolmaydi.
- **Takror va parallel amal** Qoldiq miqdori yana boshlang‘ich songa teng bo‘lsa ham keyingi material hodisasi aniqlanadi. Alohida qaytarish yozuvi eski sarfni tarixdan o‘chirmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-074](../http/part-04.md#api-074) `POST /v1/mobile/admin/production-maps/cancel-start` · [API-153](../http/part-07.md#api-153) `POST /v1/mobile/admin/production-maps/scanned-wips/return`
- **Tranzaksiya belgilari** [`BEGIN`:188](../../../src/db/postgres_production_map/cancel_start.rs#L188) · [`FOR UPDATE`:214](../../../src/db/postgres_production_map/cancel_start.rs#L214) · [`COMMIT`:339](../../../src/db/postgres_production_map/cancel_start.rs#L339) · [`ON CONFLICT`:248](../../../src/db/postgres_raw_material_events.rs#L248)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus_schedule_reservations`](../db/part-01.md#db-010) | [`UPDATE`:303](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L303) |
| [`mini_layer_roll_readings`](../db/part-04.md#db-044) | [`SELECT`:252](../../../src/db/postgres_production_map/cancel_start.rs#L252) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`UPDATE`:297](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L297) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:234](../../../src/db/postgres_production_map/cancel_start.rs#L234) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:253](../../../src/db/postgres_production_map/cancel_start.rs#L253) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:154](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L154) · [`DELETE`:306](../../../src/db/postgres_production_map/cancel_start.rs#L306) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:231](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L231) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`UPDATE`:289](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L289) · [`SELECT`:254](../../../src/db/postgres_production_map/cancel_start.rs#L254) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:192](../../../src/db/postgres_production_map/cancel_start.rs#L192) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:231](../../../src/db/postgres_production_map/cancel_start.rs#L231) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:204](../../../src/db/postgres_raw_material_events.rs#L204) · [`INSERT`:235](../../../src/db/postgres_raw_material_events.rs#L235) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`UPDATE`:301](../../../src/db/postgres_production_map/cancel_start/checkpoint.rs#L301) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:235](../../../src/db/postgres_production_map/cancel_start.rs#L235) |

**Boshqa murojaatlar** [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-WIP-002](../rules/wip.md#br-wip-002) · [BR-MATERIAL-005](../rules/material.md#br-material-005)

## BR-CANCEL-004

[BR-CANCEL-004](../rules/cancel.md#br-cancel-004) Skan tarixini o‘qish · ERP + V2 · [Test](../coverage/cancel.md#br-cancel-004)

- **Ijrochi va qaytarish** A1 olgan kirimni A2 yoki M1 ko‘rishi mumkin. Ref o‘zgarsa avvalgi claim bilan yangi sessiya egasi birga mos kelmaydi. M1 o‘zi olgan kirim uchun [C-12](../inconsistencies.md#c-12) amal qiladi.
- **Takror va parallel amal** Qayta o‘qish qaytarish yozuvini yaratmaydi. Qayta ulangan rulonning avvalgi faol claimi saqlanadi. O‘qishdan keyin ishlatilgan rulon [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) da yana baholanadi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_load`:116](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/scanned_wip.dart#L116)
- **So‘rov va qabul** [API-152](../http/part-07.md#api-152) `GET /v1/mobile/admin/production-maps/scanned-wips`
- **ERP tekshiruvi** [`validate_scanned_wip_scope`:61](../../../src/core/production_map/scanned_wip.rs#L61)
- **Tranzaksiya belgilari** [`ON CONFLICT`:139](../../../src/db/postgres_production_map/scanned_wip.rs#L139) · [`FOR SHARE`:230](../../../src/db/postgres_production_map/scanned_wip.rs#L230)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:237](../../../src/db/postgres_production_map/scanned_wip.rs#L237) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:137](../../../src/db/postgres_production_map/scanned_wip.rs#L137) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:120](../../../src/db/postgres_production_map/scanned_wip.rs#L120) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:213](../../../src/db/postgres_production_map/scanned_wip.rs#L213) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:465](../../../src/db/postgres_production_map/scanned_wip.rs#L465) |
| [`mini_scanned_wip_inputs`](../db/part-12.md#db-149) | [`INSERT`:132](../../../src/db/postgres_production_map/scanned_wip.rs#L132) · [`SELECT`:166](../../../src/db/postgres_production_map/scanned_wip.rs#L166) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:238](../../../src/db/postgres_production_map/scanned_wip.rs#L238) |

## BR-CANCEL-005

[BR-CANCEL-005](../rules/cancel.md#br-cancel-005) Bitta rulonni qaytarish · ERP + V2 · [Test](../coverage/cancel.md#br-cancel-005)

- **Ijrochi va qaytarish** Talabgor ref ikkala yozuvda tekshiriladi. Kvitansiyada actor ref bor, rol alohida solishtirilmaydi. Bir xil refdagi rollarni [Q-08](../open-questions.md#q-08) bo‘yicha ajrating.
- **Takror va parallel amal** Qulf ostida token va batch topilsa order, uskuna, stage, sessiya va ref mosligida oldingi muvaffaqiyat tan olinadi. Aks holda rad. Yangi urinishda manba va token qayta hisoblanadi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_returnWip`:146](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/wip/scanned_wip.dart#L146)
- **So‘rov va qabul** [API-153](../http/part-07.md#api-153) `POST /v1/mobile/admin/production-maps/scanned-wips/return`
- **ERP tekshiruvi** [`detach_scanned_input`:142](../../../src/core/production_map/scanned_wip.rs#L142)
- **Tranzaksiya belgilari** [`BEGIN`:26](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L26) · [`FOR UPDATE`:87](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L87) · [`ON CONFLICT`:153](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L153) · [`COMMIT`:168](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L168) · [`FOR SHARE`:230](../../../src/db/postgres_production_map/scanned_wip.rs#L230)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:237](../../../src/db/postgres_production_map/scanned_wip.rs#L237) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:222](../../../src/db/postgres_production_map/scanned_wip.rs#L222) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:230](../../../src/db/postgres_production_map/scanned_wip.rs#L230) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`INSERT`:24](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L24) · [`SELECT`:213](../../../src/db/postgres_production_map/scanned_wip.rs#L213) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:98](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L98) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:86](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L86) · [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_scanned_wip_inputs`](../db/part-12.md#db-149) | [`SELECT`:34](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L34) · [`INSERT`:149](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L149) · [`DDL`:3](../../../migrations/postgres/0184_scanned_wip_inputs.sql#L3) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:238](../../../src/db/postgres_production_map/scanned_wip.rs#L238) |

**Boshqa murojaatlar** [BR-CANCEL-002](../rules/cancel.md#br-cancel-002) · [BR-WIP-004](../rules/wip.md#br-wip-004)

## BR-CANCEL-006

[BR-CANCEL-006](../rules/cancel.md#br-cancel-006) Oxirgi skanni qaytarish · ERP asosiy · [Test](../coverage/cancel.md#br-cancel-006)

- **Ijrochi va qaytarish** Oxirgi linkni ajratayotgan xodim uchun sessiya egasi Start nazoratiga ham mos bo‘lishi kerak. Xodim almashuvi dastlabki egaga hozirgi ishni qaytarish huquqini bermaydi.
- **Takror va parallel amal** Token berish va yakuniy yozish paytida butun sessiyani yopish sharti alohida tekshiriladi. Keyin yozilgan natija yoki reading takroriy tekshiruvni to‘xtatadi. Muvaffaqiyatdan keyin [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) kvitansiyasi ishlaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-153](../http/part-07.md#api-153) `POST /v1/mobile/admin/production-maps/scanned-wips/return`
- **Tranzaksiya belgilari** [`BEGIN`:26](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L26) · [`FOR UPDATE`:87](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L87) · [`ON CONFLICT`:153](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L153) · [`COMMIT`:168](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L168) · [`FOR SHARE`:230](../../../src/db/postgres_production_map/scanned_wip.rs#L230)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_layer_roll_readings`](../db/part-04.md#db-044) | [`SELECT`:133](../../../src/db/postgres_production_map/cancel_start.rs#L133) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:237](../../../src/db/postgres_production_map/scanned_wip.rs#L237) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:222](../../../src/db/postgres_production_map/scanned_wip.rs#L222) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`DELETE`:168](../../../src/db/postgres_production_map/cancel_start.rs#L168) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:135](../../../src/db/postgres_production_map/cancel_start.rs#L135) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:133](../../../src/db/postgres_production_map/cancel_start.rs#L133) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:98](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L98) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:86](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L86) · [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:465](../../../src/db/postgres_production_map/scanned_wip.rs#L465) |
| [`mini_scanned_wip_inputs`](../db/part-12.md#db-149) | [`SELECT`:34](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L34) · [`INSERT`:149](../../../src/db/postgres_production_map/scanned_wip_parts/operations.rs#L149) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:238](../../../src/db/postgres_production_map/scanned_wip.rs#L238) |

**Boshqa murojaatlar** [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-MATERIAL-008](../rules/material.md#br-material-008)
