# Ish sikli · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-run) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/run.md) · [Kirish va SQL](../trace/run.md) · [Sinovlar](../coverage/run.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-RUN-001

[BR-RUN-001](../rules/run.md#br-run-001) Start · ERP + V2 · [Test](../coverage/run.md#br-run-001)

- **Ijrochi va qaytarish** Yangi ishda joriy ijrochi yoziladi. Ikkinchi tayinlangan xodim uchun band apparat yana Start olmaydi. Pauzadan keyingi kirish [BR-PAUSE-002](../rules/pause.md#br-pause-002), foydalanilmagan kirimni qaytarish [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) orqali.
- **Takror va parallel amal** Boshlang‘ich holat, tegishli navbat va xarita qulf ostida qayta tekshiriladi. Bir xodimning Startidan keyin eski pending bilan ikkinchi yozuv o‘tmaydi. Ayni hodisani tanish chegarasi [BR-RUN-008](../rules/run.md#br-run-008) da.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`next_queue_state`:118](../../../src/core/production_map/queue/state.rs#L118) · [`build_started_progress`:32](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L32) · [`build_started_progress`:78](../../../src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs#L78) · [`prepare_apparatus_queue_action_with_progress`:284](../../../src/core/production_map/queue/execution.rs#L284)
- **Tranzaksiya belgilari** [`FOR UPDATE`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70) · [`BEGIN`:140](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L140) · [`COMMIT`:142](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L142) · [`Stock FOR UPDATE`:444](../../../src/db/postgres_production_map/materials/stock.rs#L444)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:353](../../../src/db/postgres_production_map/materials/stock.rs#L353) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:442](../../../src/db/postgres_production_map/materials/stock.rs#L442) · [`UPDATE`:343](../../../src/db/postgres_production_map/materials/stock.rs#L343) |
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:134](../../../src/db/postgres_production_map/progress/helpers.rs#L134) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:137](../../../src/db/postgres_production_map/scanned_wip.rs#L137) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:138](../../../src/db/postgres_production_map/scanned_wip.rs#L138) · [`INSERT`:235](../../../src/db/postgres_raw_material_events.rs#L235) |
| [`mini_scanned_wip_inputs`](../db/part-12.md#db-149) | [`INSERT`:132](../../../src/db/postgres_production_map/scanned_wip.rs#L132) |

**Boshqa murojaatlar** [BR-ACCESS-011](../rules/access.md#br-access-011) · [BR-MACHINE-002](../rules/machine.md#br-machine-002) · [BR-MACHINE-013](../rules/machine.md#br-machine-013) · [BR-QUEUE-006](../rules/queue.md#br-queue-006) · [BR-RUN-003](../rules/run.md#br-run-003) · [BR-MAP-009](../rules/map.md#br-map-009) · [BR-WIP-002](../rules/wip.md#br-wip-002) · [BR-WIP-003](../rules/wip.md#br-wip-003) · [BR-QR-001](../rules/qr.md#br-qr-001) · [BR-QR-005](../rules/qr.md#br-qr-005)

## BR-RUN-002

[BR-RUN-002](../rules/run.md#br-run-002) Rang sinovini band qilish · ERP asosiy · [Test](../coverage/run.md#br-run-002)

- **Ijrochi va qaytarish** Boshqa ruxsatli foydalanuvchi mos order va apparatdagi bandlikni qayta olishi mumkin. Mavjud bandlikni tanlashda oldingi ijrochiga tenglik sharti ko‘rinmadi. Bo‘shatish [BR-RUN-003](../rules/run.md#br-run-003) orqali.
- **Takror va parallel amal** Mos kalit va mos obyektga mavjud yozuv qaytadi, Held bo‘lsa Running ga o‘tadi. Kalit boshqa obyektga tegishli bo‘lsa rad. Yangi bandlikda qulfdan so‘ng band apparat yana tekshiriladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-131](../http/part-06.md#api-131) `POST /v1/mobile/admin/production-maps/print-preflight`
- **ERP tekshiruvi** [`is_live_at`:71](../../../src/core/production_map/print_preflight.rs#L71) · [`begin_print_preflight`:77](../../../src/core/production_map/print_preflight.rs#L77) · [`begin_print_preflight`:107](../../../src/core/production_map/print_preflight.rs#L107) · [`begin_print_preflight`:145](../../../src/core/production_map/print_preflight.rs#L145)
- **Tranzaksiya belgilari** [`BEGIN`:85](../../../src/db/postgres_production_map/print_preflight.rs#L85) · [`FOR UPDATE`:91](../../../src/db/postgres_production_map/print_preflight.rs#L91) · [`ON CONFLICT`:114](../../../src/db/postgres_production_map/print_preflight.rs#L114) · [`COMMIT`:137](../../../src/db/postgres_production_map/print_preflight.rs#L137)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`INSERT`:109](../../../src/db/postgres_production_map/print_preflight.rs#L109) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:91](../../../src/db/postgres_production_map/print_preflight.rs#L91) |

**Boshqa murojaatlar** [BR-RUN-001](../rules/run.md#br-run-001) · [BR-SYNC-011](../rules/sync.md#br-sync-011)

## BR-RUN-003

[BR-RUN-003](../rules/run.md#br-run-003) Rang sinovini yakunlash · ERP asosiy · [Test](../coverage/run.md#br-run-003)

- **Ijrochi va qaytarish** Ruxsatli keyingi qaror hold ichidagi actorni yangilaydi. O‘tgan sinovni qayta ochish uchun versiya kerak. Start sarflagan holdni shu yo‘l bilan qaytarib bo‘lmaydi.
- **Takror va parallel amal** Natija hozirgi holatga mos va versiya tekshiruvi o‘tsa mavjud yozuv qaytadi. Yangi qarorda SQL eski revisionni solishtiradi. Dastlabki revision 0 dagi eski mijoz istisnosi reopen ga tatbiq etilmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-131](../http/part-06.md#api-131) `POST /v1/mobile/admin/production-maps/print-preflight` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`advance_print_preflight_at_revision`:283](../../../src/core/production_map/print_preflight.rs#L283) · [`validate_print_preflight_start`:314](../../../src/core/production_map/print_preflight.rs#L314) · [`advance_print_preflight_at_revision`:253](../../../src/core/production_map/print_preflight.rs#L253) · [`print_preflight_requires_recheck`:357](../../../src/core/order_edit.rs#L357)
- **Tranzaksiya belgilari** [`BEGIN`:170](../../../src/db/postgres_production_map/print_preflight.rs#L170) · [`Revision`:205](../../../src/db/postgres_production_map/print_preflight.rs#L205)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`UPDATE`:200](../../../src/db/postgres_production_map/print_preflight.rs#L200) · [`UPDATE (order-edit)`:469](../../../src/db/postgres_mini_order/order_edit.rs#L469) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:178](../../../src/db/postgres_production_map/print_preflight.rs#L178) |

**Boshqa murojaatlar** [BR-RUN-002](../rules/run.md#br-run-002)

## BR-RUN-004

[BR-RUN-004](../rules/run.md#br-run-004) Muammo bilan muzlatish · ERP asosiy · [Test](../coverage/run.md#br-run-004)

- **Ijrochi va qaytarish** O‘rinbosar ishni xavfsiz to‘xtatishi mumkin. Ishni qo‘lga olish va muzlatishni yechish [BR-MAP-003](../rules/map.md#br-map-003) hamda [BR-PAUSE-002](../rules/pause.md#br-pause-002) shartlariga bog‘liq.
- **Takror va parallel amal** Oldin qaytarilgan qolip uchun qolgan belgi takroriy freeze paytida keyingi checkoutni qaytarib yuborishdan saqlaydi. Birinchi qaytarish soni va vaqti saqlanadi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`queue_action_intent`:45](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L45) · [`freeze_control_update_for_action`:111](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L111) · [`next_queue_state`:134](../../../src/core/production_map/queue/state.rs#L134) · [`queue_progress_action_guard`:138](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L138)
- **Tranzaksiya belgilari** [`FOR UPDATE`:150](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L150) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:149](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L149) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`DDL`:17](../../../migrations/postgres/0162_stage_order_controls.sql#L17) |

## BR-RUN-005

[BR-RUN-005](../rules/run.md#br-run-005) Merge · ERP asosiy · [Test](../coverage/run.md#br-run-005)

- **Ijrochi va qaytarish** Birlashtirilgan sessiyada actorning roli va ref yoziladi. Avvalgi kirim Processed, yangi kirim InUse. Yangi kirimni ajratishga faqat [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) dalillari yetganda yo‘l bor.
- **Takror va parallel amal** Ayni batchni yana qo‘shish rad. Parallel Merge uchun FOR UPDATE bilan joriy sessiya payloadi va kirimlar o‘tishi tekshiriladi. Mos kelmasa oldingi zanjir ustiga yozilmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`allowed_actions_for_control`:68](../../../src/core/production_map/queue/policy.rs#L68) · [`build_merged_progress`:140](../../../src/core/production_map/progress_session/service_progress_parts/merge_input_record.rs#L140) · [`build_merged_progress`:224](../../../src/core/production_map/progress_session/service_progress_parts/merge_input_record.rs#L224) · [`build_merged_progress`:298](../../../src/core/production_map/progress_session/service_progress_parts/merge_input_record.rs#L298)
- **Tranzaksiya belgilari** [`FOR UPDATE`:160](../../../src/db/postgres_production_map/queue/helpers.rs#L160) · [`ON CONFLICT`:139](../../../src/db/postgres_production_map/scanned_wip.rs#L139) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`SELECT`:219](../../../src/db/postgres_production_map/queue/helpers.rs#L219) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:137](../../../src/db/postgres_production_map/scanned_wip.rs#L137) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:156](../../../src/db/postgres_production_map/queue/helpers.rs#L156) · [`DDL`:560](../../../migrations/postgres/0092_rezka_lineage_payload_cutover.sql#L560) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:208](../../../src/db/postgres_production_map/queue/helpers.rs#L208) · [`DDL`:569](../../../migrations/postgres/0092_rezka_lineage_payload_cutover.sql#L569) · [`INSERT`:24](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L24) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:138](../../../src/db/postgres_production_map/scanned_wip.rs#L138) |
| [`mini_scanned_wip_inputs`](../db/part-12.md#db-149) | [`INSERT`:132](../../../src/db/postgres_production_map/scanned_wip.rs#L132) |

**Boshqa murojaatlar** [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-WASTE-005](../rules/waste.md#br-waste-005)

## BR-RUN-006

[BR-RUN-006](../rules/run.md#br-run-006) Roll Complete · ERP asosiy · [Test](../coverage/run.md#br-run-006)

- **Ijrochi va qaytarish** Natijadagi ishchi maydonlari buyruq ijrochisidan olinadi. Yangi tayyor natijani eski ishchining bekor qilinmagan Starti deb qaytarib bo‘lmaydi.
- **Takror va parallel amal** Navbat in_progress qoladi. Faqat shu holatga qarab qayta yuborilgan buyruqni tanib bo‘lmaydi. Kadr va sikl tekshiruvi [BR-REZKA-002](../rules/rezka.md#br-rezka-002), bir xil event uchun [BR-RUN-008](../rules/run.md#br-run-008) amal qiladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`allowed_actions_for_control`:69](../../../src/core/production_map/queue/policy.rs#L69) · [`next_queue_state`:145](../../../src/core/production_map/queue/state.rs#L145) · [`build_output_progress`:17](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L17) · [`build_output_progress`:394](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L394)
- **Tranzaksiya belgilari** [`FOR UPDATE`:150](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L150) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`INSERT`:192](../../../src/db/postgres_production_map/progress/helpers.rs#L192) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:149](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L149) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`DDL`:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) · [`INSERT`:24](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L24) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |

**Boshqa murojaatlar** [BR-REZKA-002](../rules/rezka.md#br-rezka-002)

## BR-RUN-007

[BR-RUN-007](../rules/run.md#br-run-007) Finish / Complete · ERP asosiy · [Test](../coverage/run.md#br-run-007)

- **Ijrochi va qaytarish** Natija ijrochisi hisobotda qoladi. To‘liq tugagan ishning davomiga boshqa ruxsatli shaxs [BR-CLOSE-001](../rules/close.md#br-close-001) orqali kirishi mumkin. Qayta ochish avvalgi ishlab chiqarishni o‘chirmaydi.
- **Takror va parallel amal** Completed bo‘lib ulgurgan holatda eski in_progress o‘tishi mos kelmaydi. Qisman tugashda qolgan kirish va bosqich qayta o‘qiladi. Javob yo‘qolsa chop va saqlangan batch ID larini ajrating.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`next_queue_state`:149](../../../src/core/production_map/queue/state.rs#L149) · [`set_partial_station_completion`:183](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L183) · [`build_output_progress`:143](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L143) · [`build_output_progress`:188](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L188)
- **Tranzaksiya belgilari** [`FOR UPDATE`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:134](../../../src/db/postgres_production_map/progress/helpers.rs#L134) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:362](../../../src/db/postgres_production_map/lifecycle.rs#L362) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`INSERT`:192](../../../src/db/postgres_production_map/progress/helpers.rs#L192) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) · [`UPDATE`:429](../../../src/db/postgres_production_map/lifecycle.rs#L429) |
| [`mini_production_order_lifecycle_events`](../db/part-08.md#db-095) | [`INSERT`:477](../../../src/db/postgres_production_map/lifecycle.rs#L477) |
| [`mini_progress_batch_lifecycle_totals`](../db/part-08.md#db-097) | [`SELECT`:348](../../../src/db/postgres_production_map/lifecycle.rs#L348) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`INSERT`:24](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L24) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) · [`SELECT`:270](../../../src/db/postgres_production_map/lifecycle.rs#L270) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:369](../../../src/db/postgres_production_map/lifecycle.rs#L369) |

**Boshqa murojaatlar** [BR-RUN-006](../rules/run.md#br-run-006) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-HISTORY-011](../rules/history.md#br-history-011) · [BR-TRAIN-005](../rules/train.md#br-train-005)

## BR-RUN-008

[BR-RUN-008](../rules/run.md#br-run-008) Hodisani takrorlash · ERP asosiy · [Test](../coverage/run.md#br-run-008)

- **Ijrochi va qaytarish** Ayni ID va boshqa ijrochi avvalgi muvaffaqiyatni o‘ziga ololmaydi. Takrorni tanish ishni bekor qilmaydi, buning uchun vaziyatga mos alohida qaytarish amali mavjud.
- **Takror va parallel amal** Umumiy yozuv yo‘lida avval tartiblangan orderlar, so‘ng kanonik apparatlar qulflanadi. Mos hodisa qayta ishlanmaydi. Oddiy HTTP buyrug‘ida vaqtning nanosekund qiymati yangi event ID tarkibiga kiradi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`queue_action_event_id`:11](../../../src/core/production_map/progress_session/ids.rs#L11)
- **Tranzaksiya belgilari** [`PG_ADVISORY_XACT_LOCK`:21](../../../src/db/postgres_production_map/queue/helpers.rs#L21) · [`FOR UPDATE`:50](../../../src/db/postgres_production_map/queue/helpers.rs#L50) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:438](../../../src/db/postgres_production_map/queue/helpers.rs#L438) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:48](../../../src/db/postgres_production_map/queue/helpers.rs#L48) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) · [`DDL`:286](../../../migrations/postgres/0001_mini_erp_foundation.sql#L286) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`SELECT`:125](../../../src/db/postgres_production_map/queue/helpers.rs#L125) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:108](../../../src/db/postgres_production_map/queue/helpers.rs#L108) |

**Boshqa murojaatlar** [BR-SYNC-006](../rules/sync.md#br-sync-006)
