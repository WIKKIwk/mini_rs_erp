# Yopish va qayta ochish · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-close) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/close.md) · [Kirish va SQL](../trace/close.md) · [Sinovlar](../coverage/close.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-CLOSE-001

[BR-CLOSE-001](../rules/close.md#br-close-001) Reopen preview · ERP + V2 · [Test](../coverage/close.md#br-close-001)

- **Ijrochi va qaytarish** A1 tugatgan ishdan A2 yoki mos Rezka uchun M1 davom ochishi mumkin. Har biri o‘z preview natijasidan foydalanadi. Previewni yopish uchun ishlab chiqarish hodisasini bekor qilish kerak emas.
- **Takror va parallel amal** So‘rov amalga oshirilguncha olingan nusxa o‘zgarishi mumkin. Preview qulfini keyingi HTTP so‘rovigacha bandlik kafolati deb bo‘lmaydi. Yozish paytida [BR-CLOSE-002](../rules/close.md#br-close-002) nishonni yana tuzadi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue) · [`AppRoutes.apparatusDailyWork`](../navigation.md#route-apparatusdailywork)
- **V2 holati yoki taqdimot** [`_showWorkerWorkReactivation`:90](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation.dart#L90)
- **So‘rov va qabul** [API-145](../http/part-07.md#api-145) `POST /v1/mobile/admin/production-maps/reactivation/preview`
- **ERP tekshiruvi** [`validate_reactivation_selector`:98](../../../src/core/production_map/reactivation.rs#L98)
- **Tranzaksiya belgilari** [`FOR SHARE`:14](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L14) · [`FOR UPDATE`:20](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L20)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:14](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L14) |
| [`mini_layer_remainder_operations`](../db/part-04.md#db-043) | [`SELECT`:257](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L257) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`SELECT`:281](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L281) |
| [`mini_opening_wip_intakes`](../db/part-04.md#db-048) | [`SELECT`:298](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L298) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:35](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L35) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:210](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L210) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:44](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L44) |
| [`mini_paddon_items`](../db/part-05.md#db-060) | [`SELECT`:233](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L233) |
| [`mini_paddon_receipt_lines`](../db/part-05.md#db-063) | [`SELECT`:257](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L257) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`SELECT`:233](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L233) |
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`SELECT`:44](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L44) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:20](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L20) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:206](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L206) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:423](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L423) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:154](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L154) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:44](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L44) |

**Boshqa murojaatlar** [BR-RUN-003](../rules/run.md#br-run-003) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-MAP-005](../rules/map.md#br-map-005)

## BR-CLOSE-002

[BR-CLOSE-002](../rules/close.md#br-close-002) Reopen · ERP + V2 · [Test](../coverage/close.md#br-close-002)

- **Ijrochi va qaytarish** Yangi sessiya egasi qayta ochgan xodim bo‘ladi. Oldingi ishni tugatgan xodim nomi tarixda qoladi. Qayta ochilgach hali ish yurmagan bo‘lsa [BR-CLOSE-004](../rules/close.md#br-close-004) qo‘llanadi.
- **Takror va parallel amal** Qulfdan so‘ng Reopen kvitansiyasi bo‘yicha rol, ref, apparat, buyurtma, stage, asl sessiya va batch solishtiriladi. Kvitansiya topilmasa tayyorlangan nishon kirgan so‘rovga aynan teng bo‘lishi kerak.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_showCompletedOrderReactivation`:47](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation.dart#L47)
- **So‘rov va qabul** [API-144](../http/part-06.md#api-144) `POST /v1/mobile/admin/production-maps/reactivation`
- **ERP tekshiruvi** [`reactivate_completed_work`:152](../../../src/core/production_map/reactivation.rs#L152)
- **Tranzaksiya belgilari** [`BEGIN`:66](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L66) · [`FOR UPDATE`:223](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L223) · [`COMMIT`:335](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L335) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_apparatus_schedule_reservations`](../db/part-01.md#db-010) | [`UPDATE`:324](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L324) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`UPDATE`:273](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L273) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:225](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L225) · [`UPDATE`:309](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L309) |
| [`mini_production_order_lifecycle_events`](../db/part-08.md#db-095) | [`INSERT`:311](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L311) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`INSERT`:24](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L24) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:76](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L76) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:223](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L223) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:349](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L349) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`UPDATE`:351](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L351) |

**Boshqa murojaatlar** [BR-ACCESS-002](../rules/access.md#br-access-002) · [BR-MACHINE-001](../rules/machine.md#br-machine-001) · [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-HISTORY-012](../rules/history.md#br-history-012) · [BR-QOLIP-005](../rules/qolip.md#br-qolip-005)

## BR-CLOSE-003

[BR-CLOSE-003](../rules/close.md#br-close-003) Reopen manbalarini ajratish · ERP asosiy · [Test](../coverage/close.md#br-close-003)

- **Ijrochi va qaytarish** Kirimni keyingi xodim band qilgan holat va operatsiya muallifi boshqaligi ikki alohida tekshiruv. Rezka natijasini band qilish bilan laminatsiyada yangi input talabini aralashtirmang.
- **Takror va parallel amal** Bir necha chiqish zarur bo‘lganda ulardan bittasining bandligi Rezka uchun butun tayyorlashni to‘sadi. Parallel ombor kirimi va qayta ochishning haqiqiy tartibi sinalmagan.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-145](../http/part-07.md#api-145) `POST /v1/mobile/admin/production-maps/reactivation/preview` · [API-144](../http/part-06.md#api-144) `POST /v1/mobile/admin/production-maps/reactivation`
- **Tranzaksiya belgilari** [`FOR SHARE`:14](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L14) · [`FOR UPDATE`:20](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L20) · [`BEGIN`:66](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L66) · [`COMMIT`:335](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L335)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:14](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L14) |
| [`mini_apparatus_schedule_reservations`](../db/part-01.md#db-010) | [`UPDATE`:324](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L324) |
| [`mini_layer_remainder_operations`](../db/part-04.md#db-043) | [`SELECT`:257](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L257) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`SELECT`:281](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L281) · [`UPDATE`:273](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L273) |
| [`mini_opening_wip_intakes`](../db/part-04.md#db-048) | [`SELECT`:298](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L298) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:35](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L35) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:210](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L210) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:44](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L44) |
| [`mini_paddon_items`](../db/part-05.md#db-060) | [`SELECT`:233](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L233) |
| [`mini_paddon_receipt_lines`](../db/part-05.md#db-063) | [`SELECT`:257](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L257) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`SELECT`:233](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L233) |
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`SELECT`:44](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L44) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:20](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L20) · [`UPDATE`:309](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L309) |
| [`mini_production_order_lifecycle_events`](../db/part-08.md#db-095) | [`INSERT`:311](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L311) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:206](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L206) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:423](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L423) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:154](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L154) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:44](../../../src/db/postgres_production_map/reactivation_parts/prepare.rs#L44) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:223](../../../src/db/postgres_production_map/reactivation_parts/preview.rs#L223) |

**Boshqa murojaatlar** [BR-CLOSE-001](../rules/close.md#br-close-001) · [BR-PADDON-010](../rules/paddon.md#br-paddon-010)

## BR-CLOSE-004

[BR-CLOSE-004](../rules/close.md#br-close-004) Reclose · ERP + V2 · [Test](../coverage/close.md#br-close-004)

- **Ijrochi va qaytarish** Dastlabki ishlab chiqaruvchi bilan qayta ochuvchi boshqa shaxs bo‘lsa, qayta ochgan shaxsning roli va ref kerak. Oddiy Resume davomni boshlangan deb belgilaydi. Undan so‘ng bu qisqa yo‘l yopiladi.
- **Takror va parallel amal** Bir xil kvitansiya yangi sessiyaga tegmaydi. Yangi qarorda baseline, saqlangan resurs va ish izlari yana tekshiriladi. Ishlangan davomni Reclose bilan yashirib bo‘lmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_runWorkerReclose`:49](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/reactivation_reclose.dart#L49)
- **So‘rov va qabul** [API-146](../http/part-07.md#api-146) `POST /v1/mobile/admin/production-maps/reactivation/reclose`
- **ERP tekshiruvi** [`reclose_control`:26](../../../src/core/production_map/reactivation.rs#L26)
- **Tranzaksiya belgilari** [`BEGIN`:28](../../../src/db/postgres_production_map/reactivation/reclose.rs#L28) · [`FOR UPDATE`:70](../../../src/db/postgres_production_map/reactivation/reclose.rs#L70) · [`COMMIT`:215](../../../src/db/postgres_production_map/reactivation/reclose.rs#L215) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_layer_remainder_operations`](../db/part-04.md#db-043) | [`SELECT`:99](../../../src/db/postgres_production_map/reactivation/reclose.rs#L99) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:81](../../../src/db/postgres_production_map/reactivation/reclose.rs#L81) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:91](../../../src/db/postgres_production_map/reactivation/reclose.rs#L91) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:70](../../../src/db/postgres_production_map/reactivation/reclose.rs#L70) · [`UPDATE`:429](../../../src/db/postgres_production_map/lifecycle.rs#L429) |
| [`mini_production_order_lifecycle_events`](../db/part-08.md#db-095) | [`INSERT`:477](../../../src/db/postgres_production_map/lifecycle.rs#L477) |
| [`mini_progress_batch_lifecycle_totals`](../db/part-08.md#db-097) | [`SELECT`:348](../../../src/db/postgres_production_map/lifecycle.rs#L348) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:91](../../../src/db/postgres_production_map/reactivation/reclose.rs#L91) · [`INSERT`:24](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L24) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:38](../../../src/db/postgres_production_map/reactivation/reclose.rs#L38) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:83](../../../src/db/postgres_production_map/reactivation/reclose.rs#L83) · [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:102](../../../src/db/postgres_production_map/reactivation/reclose.rs#L102) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:384](../../../src/db/postgres_production_map/reactivation/reclose.rs#L384) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:349](../../../src/db/postgres_production_map/reactivation/reclose.rs#L349) · [`UPDATE`:387](../../../src/db/postgres_production_map/reactivation/reclose.rs#L387) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:369](../../../src/db/postgres_production_map/lifecycle.rs#L369) |

**Boshqa murojaatlar** [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-HISTORY-009](../rules/history.md#br-history-009) · [BR-HISTORY-010](../rules/history.md#br-history-010)

## BR-CLOSE-005

[BR-CLOSE-005](../rules/close.md#br-close-005) Natijasiz yopish so‘rovi · ERP asosiy · [Test](../coverage/close.md#br-close-005)

- **Ijrochi va qaytarish** Worker sababni yuboradi, qaror huquqi [BR-CLOSE-006](../rules/close.md#br-close-006) da tekshiriladi. So‘rovning o‘zi yangi output yoki ishlab chiqarishni tugatish vakolatini bermaydi.
- **Takror va parallel amal** So‘rov ID si vaqtdan tuziladi. PostgreSQL qulf ostida boshqa ID bilan ayni apparat va buyurtmaga pending so‘rov allaqachon bo‘lsa yana yozmaydi. Xodim almashsa ham shu tekshiruv bor.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_readOnlyQueueActionRequest`:296](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_helpers.dart#L296)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action` · [API-083](../http/part-04.md#api-083) `GET /v1/mobile/admin/production-maps/completion-requests`
- **ERP tekshiruvi** [`request_completion_with_issue`:13](../../../src/core/production_map/progress_session/service_completion.rs#L13) · [`request_completion_with_issue`:72](../../../src/core/production_map/progress_session/service_completion.rs#L72) · [`request_completion_with_issue`:79](../../../src/core/production_map/progress_session/service_completion.rs#L79) · [`queue_action_event_id`:11](../../../src/core/production_map/progress_session/ids.rs#L11)
- **Tranzaksiya belgilari** [`BEGIN`:394](../../../src/db/postgres_production_map_parts/maps.rs#L394) · [`Buyurtma va apparat qulfi`:397](../../../src/db/postgres_production_map_parts/maps.rs#L397) · [`COMMIT`:405](../../../src/db/postgres_production_map_parts/maps.rs#L405)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:82](../../../src/db/postgres_production_map/completion/requests.rs#L82) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |

## BR-CLOSE-006

[BR-CLOSE-006](../rules/close.md#br-close-006) Yopish qarori · ERP asosiy · [Test](../coverage/close.md#br-close-006)

- **Ijrochi va qaytarish** Javobni bergan shaxs va so‘rov yuborgan ishchi ikkita alohida maydonda. Rejected holatida ish davom etadi. Approved dan keyin bu yo‘l bilan avvalgi qarorni teskarisiga almashtirish nazarda tutilmagan.
- **Takror va parallel amal** SQL pending yoki ayni status va ayni decision_event_id ni qabul qiladi. Yangi qarorning ID si vaqtga bog‘liq. Parallel qarorlarda UPDATE bir satrni o‘zgartirmasa commitgacha borilmaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-084](../http/part-04.md#api-084) `POST /v1/mobile/admin/production-maps/completion-requests/decision` · [API-082](../http/part-04.md#api-082) `GET /v1/mobile/admin/production-maps/completion-request-decisions`
- **ERP tekshiruvi** [`decide_completion_request`:143](../../../src/core/production_map/progress_session/service_completion.rs#L143) · [`decide_completion_request`:158](../../../src/core/production_map/progress_session/service_completion.rs#L158) · [`completion_request_decision_event_id`:27](../../../src/core/production_map/progress_session/ids.rs#L27)
- **Tranzaksiya belgilari** [`BEGIN`:226](../../../src/db/postgres_production_map/completion/requests.rs#L226) · [`COMMIT`:327](../../../src/db/postgres_production_map/completion/requests.rs#L327)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`UPDATE`:296](../../../src/db/postgres_production_map/completion/requests.rs#L296) · [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |

**Boshqa murojaatlar** [BR-CLOSE-005](../rules/close.md#br-close-005)

## BR-CLOSE-007

[BR-CLOSE-007](../rules/close.md#br-close-007) Bosmada yechilgan rulon hisobini yopish · ERP + V2 · [Test](../coverage/close.md#br-close-007)

- **Ijrochi va qaytarish** Qaror tanlangan roll_detached sessiyaga bog‘lanadi. Keyingi bosqich operatorining allaqachon olgan ruloni bu harakat bilan qaytarilmaydi. Reopen alohida tarix tekshiruviga bog‘liq.
- **Takror va parallel amal** Yechilgan rulon ID si nazorat uchun, yangi inputga aylanmaydi. Resume yoki boshqa yakundan keyin eskirgan sessiya va holat o‘tmaydi. Parallel yozishda aynan shu sessiya holati va payload tekshiriladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_readOnlyQueueActionRequest`:303](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_helpers.dart#L303) · [`_runQueueAction`:1747](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1747)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`snapshot_order_action_control`:353](../../../src/core/production_map/queue/service_parts/snapshot_order_action_control.rs#L353) · [`prepare_apparatus_queue_action_with_progress`:163](../../../src/core/production_map/queue/execution.rs#L163) · [`prepare_apparatus_queue_action_with_progress`:228](../../../src/core/production_map/queue/execution.rs#L228) · [`prepare_apparatus_queue_action_with_progress`:301](../../../src/core/production_map/queue/execution.rs#L301)
- **Tranzaksiya belgilari** [`FOR UPDATE`:150](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L150) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:134](../../../src/db/postgres_production_map/progress/helpers.rs#L134) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:362](../../../src/db/postgres_production_map/lifecycle.rs#L362) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`INSERT`:192](../../../src/db/postgres_production_map/progress/helpers.rs#L192) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:149](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L149) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) · [`UPDATE`:429](../../../src/db/postgres_production_map/lifecycle.rs#L429) |
| [`mini_production_order_lifecycle_events`](../db/part-08.md#db-095) | [`INSERT`:477](../../../src/db/postgres_production_map/lifecycle.rs#L477) |
| [`mini_progress_batch_lifecycle_totals`](../db/part-08.md#db-097) | [`SELECT`:348](../../../src/db/postgres_production_map/lifecycle.rs#L348) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) · [`SELECT`:270](../../../src/db/postgres_production_map/lifecycle.rs#L270) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:369](../../../src/db/postgres_production_map/lifecycle.rs#L369) |
