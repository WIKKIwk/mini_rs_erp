# Aloqa va sinxronlash · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-sync) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/sync.md) · [Kirish va SQL](../trace/sync.md) · [Sinovlar](../coverage/sync.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-SYNC-001

[BR-SYNC-001](../rules/sync.md#br-sync-001) Ishchi navbatidan sahifa olish · ERP + V2 · [Test](../coverage/sync.md#br-sync-001)

- **Ijrochi va qaytarish** Profil va rol o‘zgarsa qatorlar yangi worker_scope uchun olinadi. O‘qish navbatdagi joyni almashtirmaydi. [BR-SYNC-002](../rules/sync.md#br-sync-002) · [BR-SYNC-011](../rules/sync.md#br-sync-011).
- **Takror va parallel amal** 304 faqat joriy versiya va doira mosligida ishlaydi. Qidiruv yoki limit o‘zgarsa oldingi oynaning o‘rinlarini yangi natijaga ko‘chirib bo‘lmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence` · [API-093](../http/part-04.md#api-093) `GET /v1/mobile/admin/production-maps/live`
- **ERP tekshiruvi** [`production_map_sequence`:33](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L33) · [`new`:18](../../../src/http/handlers/admin/production_maps/worker_queue_window.rs#L18) · [`project`:104](../../../src/http/handlers/admin/production_maps/worker_queue_window.rs#L104) · [`project`:149](../../../src/http/handlers/admin/production_maps/worker_queue_window.rs#L149)

**Boshqa murojaatlar** [BR-RUN-008](../rules/run.md#br-run-008) · [BR-PAUSE-003](../rules/pause.md#br-pause-003) · [BR-PAUSE-007](../rules/pause.md#br-pause-007) · [BR-REZKA-006](../rules/rezka.md#br-rezka-006) · [BR-PREP-002](../rules/prep.md#br-prep-002) · [BR-PREP-015](../rules/prep.md#br-prep-015) · [BR-CUT-011](../rules/cut.md#br-cut-011) · [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-SYNC-004](../rules/sync.md#br-sync-004) · [BR-SYNC-010](../rules/sync.md#br-sync-010) · [BR-SYNC-011](../rules/sync.md#br-sync-011) · [BR-SYNC-013](../rules/sync.md#br-sync-013) · [BR-TRAIN-001](../rules/train.md#br-train-001)

## BR-SYNC-002

[BR-SYNC-002](../rules/sync.md#br-sync-002) Ishchi uchun bitta orderni ochish · ERP + V2 · [Test](../coverage/sync.md#br-sync-002)

- **Ijrochi va qaytarish** Worker tafsiloti joriy so‘rovchining tayinlovi va o‘z qaroriga qaraydi. O‘tgan ijrochining tanlovi yangi ijrochiga avtomatik o‘tmaydi. Bu yo‘l ishni davom ettirmaydi. [BR-SYNC-012](../rules/sync.md#br-sync-012).
- **Takror va parallel amal** Scope yoki revision o‘zgarsa qisqa qayta o‘qish bor. Bir marta olingan detail parallel bajarilgan Start uchun ruxsatni band qilmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`production_map_sequence`:81](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L81) · [`read_detail`:260](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L260) · [`show_all_worker_apparatus`:160](../../../src/app.rs#L160) · [`read_detail`:288](../../../src/http/handlers/admin/production_maps/worker_snapshot.rs#L288)

**Boshqa murojaatlar** [BR-ACCESS-008](../rules/access.md#br-access-008) · [BR-SYNC-012](../rules/sync.md#br-sync-012)

## BR-SYNC-003

[BR-SYNC-003](../rules/sync.md#br-sync-003) Jonli kanalga kirish · ERP + V2 · [Test](../coverage/sync.md#br-sync-003)

- **Ijrochi va qaytarish** Rol yoki account almashganda eski ticket yangi vakolat bermaydi. Joriy sessiyaga tegishli revocation ulanishga ta’sir qiladi, oldingi ishlab chiqarish yozuvlarini qaytarmaydi.
- **Takror va parallel amal** Ulanish uzilganda yangi ticket olish va ruxsatni qayta tekshirish bor. Qayta ulanish bilan oradagi hodisalar avtomatik tasdiqlanmaydi. [BR-SYNC-004](../rules/sync.md#br-sync-004) · [BR-SYNC-005](../rules/sync.md#br-sync-005)
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue) · [`AppRoutes.preparationWorkerQueue`](../navigation.md#route-preparationworkerqueue) · [`AppRoutes.preparationFormulas`](../navigation.md#route-preparationformulas)
- **V2 holati yoki taqdimot** [`start`:41](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_live.dart#L41) · [`_PreparationCuttingWorkScreenState`:67](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L67) · [`start`:43](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_live.dart#L43)
- **So‘rov va qabul** [API-231](../http/part-10.md#api-231) `POST /v1/mobile/auth/live-ticket` · [API-093](../http/part-04.md#api-093) `GET /v1/mobile/admin/production-maps/live` · [API-332](../http/part-14.md#api-332) `GET /v1/mobile/production-tasks/live` · [API-259](../http/part-11.md#api-259) `GET /v1/mobile/preparation/cutting/live` · [API-303](../http/part-13.md#api-303) `GET /v1/mobile/preparation/orders/live` · [API-286](../http/part-12.md#api-286) `GET /v1/mobile/preparation/formulas/live`
- **ERP tekshiruvi** [`protect`:26](../../../src/http/router/mobile/live_auth.rs#L26) · [`issue`:90](../../../src/http/router/mobile/live_auth.rs#L90) · [`authenticate`:105](../../../src/http/router/mobile/live_auth.rs#L105) · [`production_map_live`:22](../../../src/http/handlers/admin/production_maps/completion.rs#L22)

**Boshqa murojaatlar** [BR-ACCESS-009](../rules/access.md#br-access-009) · [BR-ACCESS-015](../rules/access.md#br-access-015) · [BR-SYNC-007](../rules/sync.md#br-sync-007) · [BR-STOCK-008](../rules/stock.md#br-stock-008)

## BR-SYNC-004

[BR-SYNC-004](../rules/sync.md#br-sync-004) Jonli o‘zgarishlarni tiklash · ERP + V2 · [Test](../coverage/sync.md#br-sync-004)

- **Ijrochi va qaytarish** Yangi ijrochi avvalgi hisobning ko‘rinishini meros olmaydi. Keshni tozalash serverdagi statusni o‘zgartirmaydi. [BR-SYNC-013](../rules/sync.md#br-sync-013).
- **Takror va parallel amal** Patch ketma-ketligi va epoch tekshiriladi. Kechikib kelgan avlod javobi tashlanadi. Oraliqni tiklab bo‘lmasa qayta o‘qish kerak, yozish amali yuborilmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_startWorkerLive`:108](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L108) · [`_apply`:309](../../../../accord_mobile_v2/lib/src/core/production/worker_queue_warm_store.dart#L309)
- **So‘rov va qabul** [API-093](../http/part-04.md#api-093) `GET /v1/mobile/admin/production-maps/live` · [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`read_view_consistent`:64](../../../src/http/handlers/admin/production_maps/live_delta.rs#L64) · [`delivery`:117](../../../src/http/handlers/admin/production_maps/live_delta_parts/delivery.rs#L117) · [`socket`:71](../../../src/http/handlers/admin/production_maps/page_live_parts/sockets.rs#L71)

**Boshqa murojaatlar** [BR-ACCESS-008](../rules/access.md#br-access-008) · [BR-MAP-001](../rules/map.md#br-map-001) · [BR-SYNC-006](../rules/sync.md#br-sync-006) · [BR-SYNC-010](../rules/sync.md#br-sync-010) · [BR-SYNC-013](../rules/sync.md#br-sync-013)

## BR-SYNC-005

[BR-SYNC-005](../rules/sync.md#br-sync-005) Navbat hodisalarini qayta olish · ERP asosiy · [Test](../coverage/sync.md#br-sync-005)

- **Ijrochi va qaytarish** Xodim almashganda replay bilan amal vakolati o‘tmaydi. Tarixni ko‘rish doirasidagi tayinlov masalasi ochiq. Eski hodisani o‘qish uni bekor qilmaydi.
- **Takror va parallel amal** Ikki oraliq tutash chekkani qayta berishi mumkin. Uzluksizlik buzilsa yoki epoch o‘zgarsa V2 replayni joriy holat deb qabul qilmaydi. [BR-SYNC-004](../rules/sync.md#br-sync-004)
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **V2 holati yoki taqdimot** [`_recoverLiveDeltaGap`:758](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L758)
- **So‘rov va qabul** [API-147](../http/part-07.md#api-147) `GET /v1/mobile/admin/production-maps/replay`
- **ERP tekshiruvi** [`queue_events_replay`:297](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L297)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_queue_events`](../db/part-10.md#db-124) | [`SELECT`:164](../../../src/db/postgres_production_map_parts/maps.rs#L164) |

## BR-SYNC-006

[BR-SYNC-006](../rules/sync.md#br-sync-006) Commitdan so‘ng navbatni yangilash · ERP asosiy · [Test](../coverage/sync.md#br-sync-006)

- **Ijrochi va qaytarish** Bildirishnomani boshqa operator ham olishi mumkin. Bu ishni olib ketish huquqi bermaydi. Saqlangan Startni qaytarish shartlari [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) da.
- **Takror va parallel amal** Store muvaffaqiyatidan keyin bildirishnoma yuboriladi. So‘nggi detail xatosini yozuv rad bo‘ldi deb talqin qilish takroriy so‘rov xavfini oshiradi. Takrorda hodisa kaliti va joriy sessiya muhim.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_resumeWorkerLive`:164](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L164)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`commit_prepared_queue_action_with_raw_material_stock`:188](../../../src/core/production_map/queue/execution_parts/completion_progress_build_snapshot.rs#L188) · [`notify_committed_event_once`:231](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L231)
- **Tranzaksiya belgilari** [`FOR UPDATE`:150](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L150) · [`BEGIN`:140](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L140) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70) · [`COMMIT`:142](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L142)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:149](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L149) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) |

**Boshqa murojaatlar** [BR-RUN-007](../rules/run.md#br-run-007) · [BR-PAUSE-006](../rules/pause.md#br-pause-006) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001)

## BR-SYNC-007

[BR-SYNC-007](../rules/sync.md#br-sync-007) Ta’minot vazifalarini ajratish · ERP + V2 · [Test](../coverage/sync.md#br-sync-007)

- **Ijrochi va qaytarish** Ta’minotchi va qolipchi filtrlari bir-birini almashtirmaydi. Qatorni ko‘rish materialni tayinlamaydi va qolipni ombordan chiqarmaydi.
- **Takror va parallel amal** Kesilgan oynadagi resurs yetishmasligi parallel tayinlov bilan yo‘qolishi mumkin. Bir xil so‘rovda ham revision yoki doira o‘zgarsa eski tayyor natija yaroqsiz.
- **V2 konteksti** [`AppRoutes.qolipTasks`](../navigation.md#route-qoliptasks) · [`AppRoutes.materialTasks`](../navigation.md#route-materialtasks)
- **V2 holati yoki taqdimot** [`read`:102](../../../../accord_mobile_v2/lib/src/core/production/supply_tasks_warm_store.dart#L102)
- **So‘rov va qabul** [API-333](../http/part-14.md#api-333) `GET /v1/mobile/production-tasks/window` · [API-332](../http/part-14.md#api-332) `GET /v1/mobile/production-tasks/live`
- **ERP tekshiruvi** [`normalized`:41](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L41) · [`task_capability`:133](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L133) · [`read_scope`:187](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L187) · [`read_window`:288](../../../src/http/handlers/admin/production_maps/supply_tasks.rs#L288)

**Boshqa murojaatlar** [BR-ACCESS-012](../rules/access.md#br-access-012) · [BR-SYNC-008](../rules/sync.md#br-sync-008) · [BR-SYNC-013](../rules/sync.md#br-sync-013) · [BR-STOCK-016](../rules/stock.md#br-stock-016)

## BR-SYNC-008

[BR-SYNC-008](../rules/sync.md#br-sync-008) Material yoki qolip uchun signal berish · ERP asosiy · [Test](../coverage/sync.md#br-sync-008)

- **Ijrochi va qaytarish** Operator yuborgan signal qabul qiluvchini ish egasiga aylantirmaydi. Avval boshqa kanalga ketgan xabarni xatodan so‘ng qaytarish topilmadi.
- **Takror va parallel amal** Qayta urinishda DM va Telegram uchun tenglik mezonlari farq qiladi. Qisman yuborilganda bir xil request_id dan foydalanish muhim. Turli xodim yoki kalit bilan kelgan ikkita signal uchun yagona umumiy qulf tasdiqlanmadi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_send`:52](../../../../accord_mobile_v2/lib/src/features/aparatchi/presentation/widgets/order_alert_button.dart#L52)
- **So‘rov va qabul** [API-102](../http/part-05.md#api-102) `POST /v1/mobile/admin/production-maps/order-alert`
- **ERP tekshiruvi** [`production_map_order_alert`:70](../../../src/http/handlers/admin/production_maps/order_alerts.rs#L70) · [`production_map_order_alert`:118](../../../src/http/handlers/admin/production_maps/order_alerts.rs#L118) · [`production_map_order_alert`:158](../../../src/http/handlers/admin/production_maps/order_alerts.rs#L158) · [`alert_recipients`:191](../../../src/http/handlers/admin/production_maps/order_alerts.rs#L191)

## BR-SYNC-009

[BR-SYNC-009](../rules/sync.md#br-sync-009) Tayyorlov jurnalini yangilash · ERP + V2 · [Test](../coverage/sync.md#br-sync-009)

- **Ijrochi va qaytarish** Tayyorlov hisobining o‘zgarishi eski javobni bekor qiladi. Jurnalni qayta olish hisobot yoki rulonni qaytarmaydi.
- **Takror va parallel amal** Kutish vaqtida yangi signal bo‘lsa huquq yana tekshiriladi. O‘zgarmagan hashlar to‘liq qator qaytarishni talab qilmaydi. Eski checkpoint bilan yangi holatni aralashtirishga tayanilmaydi.
- **V2 konteksti** [`AppRoutes.preparationProduction`](../navigation.md#route-preparationproduction)
- **So‘rov va qabul** [API-314](../http/part-14.md#api-314) `POST /v1/mobile/preparation/production/sync`
- **ERP tekshiruvi** [`valid_status`:32](../../../src/http/handlers/preparation/production_journal_sync.rs#L32) · [`sync_frame`:141](../../../src/http/handlers/preparation/production_journal_sync.rs#L141) · [`sync_production_journal`:174](../../../src/http/handlers/preparation/production_journal_sync.rs#L174)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:39](../../../src/db/postgres_preparation/production_journal.sql#L39) |
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:142](../../../src/db/postgres_preparation/production_journal.sql#L142) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`SELECT`:85](../../../src/db/postgres_preparation/production_journal.sql#L85) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:141](../../../src/db/postgres_preparation/production_journal.sql#L141) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:44](../../../src/db/postgres_preparation/production_journal.sql#L44) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:96](../../../src/db/postgres_preparation/production_journal.sql#L96) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:95](../../../src/db/postgres_preparation/production_journal.sql#L95) |
| [`mini_rps_batch_history`](../db/part-12.md#db-146) | [`SELECT`:6](../../../src/db/postgres_preparation/production_journal.sql#L6) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`SELECT`:3](../../../src/db/postgres_preparation/production_journal.sql#L3) |

## BR-SYNC-010

[BR-SYNC-010](../rules/sync.md#br-sync-010) Buyurtma sahifasini o‘qish · ERP + V2 · [Test](../coverage/sync.md#br-sync-010)

- **Ijrochi va qaytarish** Yangi profil eski cursor bilan davom eta olmaydi. Rezka masteriga maxsus orders yo‘li orqali sequence tahriri yoki move berilmaydi. [BR-SYNC-011](../rules/sync.md#br-sync-011).
- **Takror va parallel amal** Birinchi sahifa 304 bo‘lishi mumkin. Ikki sahifa o‘rtasida stamp o‘zgarsa oldingi natijaga qo‘shish o‘rniga boshidan olish kerak. Bir nechta so‘rov davomida umumiy DB qulfi ko‘rinmadi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-109](../http/part-05.md#api-109) `GET /v1/mobile/admin/production-maps/order-page` · [API-410](../http/part-18.md#api-410) `GET /v1/mobile/rezka-master/orders` · [API-093](../http/part-04.md#api-093) `GET /v1/mobile/admin/production-maps/live`
- **ERP tekshiruvi** [`production_map_order_page`:110](../../../src/http/handlers/admin/production_maps/order_page.rs#L110) · [`rezka_master_orders`:128](../../../src/http/handlers/admin/production_maps/order_page.rs#L128) · [`offset`:72](../../../src/http/handlers/admin/production_maps/order_page.rs#L72) · [`read_page`:13](../../../src/http/handlers/admin/production_maps/order_page_parts/read_page.rs#L13)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_page_revision`](../db/part-05.md#db-054) | [`SELECT`:168](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L168) |

**Boshqa murojaatlar** [BR-SYNC-012](../rules/sync.md#br-sync-012) · [BR-SYNC-013](../rules/sync.md#br-sync-013)

## BR-SYNC-011

[BR-SYNC-011](../rules/sync.md#br-sync-011) Navbat kartasi holatini tanlash · ERP + V2 · [Test](../coverage/sync.md#br-sync-011)

- **Ijrochi va qaytarish** Tanlangan uskuna va ko‘rish rejimi o‘zgarsa belgi qayta hisoblanadi. Rolga qarab tugma chiqishi serverdagi siljitish huquqining dalili bo‘lmaydi.
- **Takror va parallel amal** Bir xil ma’lumot bir xil ustuvorlikda aks etadi. Ishchi boshqa qurilmada holatni o‘zgartirsa eski kartadagi harakat taklifi yangilanguncha eskirgan bo‘lishi mumkin.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-109](../http/part-05.md#api-109) `GET /v1/mobile/admin/production-maps/order-page` · [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`project`:15](../../../src/http/handlers/admin/production_maps/order_page_list.rs#L15) · [`project_worker`:57](../../../src/http/handlers/admin/production_maps/order_page_list.rs#L57) · [`card_state`:214](../../../src/http/handlers/admin/production_maps/order_page_list.rs#L214) · [`display_state`:269](../../../src/http/handlers/admin/production_maps/order_page_list.rs#L269)

**Boshqa murojaatlar** [BR-MACHINE-013](../rules/machine.md#br-machine-013)

## BR-SYNC-012

[BR-SYNC-012](../rules/sync.md#br-sync-012) Bitta buyurtma tafsilotini olish · ERP + V2 · [Test](../coverage/sync.md#br-sync-012)

- **Ijrochi va qaytarish** Admin detailga kirish ishchi detail yoki qayta ochishga o‘tmaydi. Arxivni ko‘rish buyurtmani qaytarmaydi. [BR-SYNC-002](../rules/sync.md#br-sync-002).
- **Takror va parallel amal** Barqaror snapshot olinmaganida xato qaytadi. Olingan detail keyingi tahrirgacha map o‘zgarmasligini kafolatlamaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence` · [API-079](../http/part-04.md#api-079) `GET /v1/mobile/admin/production-maps/closed-order`
- **ERP tekshiruvi** [`production_map_sequence`:81](../../../src/http/handlers/admin/production_maps_parts/part_02.rs#L81) · [`read_detail`:3](../../../src/http/handlers/admin/production_maps/order_page_parts/read_detail.rs#L3) · [`read_detail`:49](../../../src/http/handlers/admin/production_maps/order_page_parts/read_detail.rs#L49) · [`production_map_closed_order_detail`:107](../../../src/http/handlers/admin/production_maps/order_page_parts/read_detail.rs#L107)

## BR-SYNC-013

[BR-SYNC-013](../rules/sync.md#br-sync-013) Sahifani saqlash va tiklash · V2 · [Test](../coverage/sync.md#br-sync-013)

- **Ijrochi va qaytarish** Bir hisobdan chiqish kutayotgan mahalliy yozuvlarni ham yaroqsiz qiladi. Qayta tiklash shu hisob va doira bilan chegaralangan. Server o‘zgarishini ortga qaytarmaydi.
- **Takror va parallel amal** Parallel o‘qishlar natijasida kech kelgan javob avlod hamda epoch bo‘yicha ajratiladi. Xotira muddati va diskdagi nusxa yoshi alohida tekshiriladi. [BR-SYNC-004](../rules/sync.md#br-sync-004) · [BR-SYNC-010](../rules/sync.md#br-sync-010)
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`ProductionOrderPageCache`:45](../../../../accord_mobile_v2/lib/src/features/production/state/order_page_cache.dart#L45) · [`restore`:178](../../../../accord_mobile_v2/lib/src/features/production/state/order_page_cache.dart#L178) · [`_owns`:282](../../../../accord_mobile_v2/lib/src/features/production/state/order_page_cache.dart#L282) · [`ProductionSnapshotStore`:84](../../../../accord_mobile_v2/lib/src/core/cache/production_snapshot_store.dart#L84) · [`read`:138](../../../../accord_mobile_v2/lib/src/core/cache/production_snapshot_store.dart#L138) · [`_ProductionQueueWarmRuntimeState`:28](../../../../accord_mobile_v2/lib/src/core/production/production_queue_warm_runtime.dart#L28)
- **So‘rov va qabul** [API-109](../http/part-05.md#api-109) `GET /v1/mobile/admin/production-maps/order-page` · [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence` · [API-333](../http/part-14.md#api-333) `GET /v1/mobile/production-tasks/window`

**Boshqa murojaatlar** [BR-ACCESS-015](../rules/access.md#br-access-015)
