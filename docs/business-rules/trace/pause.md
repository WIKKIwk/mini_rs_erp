# Pauza va ijrochi almashuvi · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-pause) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/pause.md) · [Kirish va SQL](../trace/pause.md) · [Sinovlar](../coverage/pause.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

BR-PAUSE-002, 005 va 006 uchun keyingi [test versiyalari va tekshiruv chegarasi](../README.md#qoshimcha-dalillar) ham amal qiladi.

## BR-PAUSE-001

[BR-PAUSE-001](../rules/pause.md#br-pause-001) Oddiy Pause · ERP asosiy · [Test](../coverage/pause.md#br-pause-001)

- **Ijrochi va qaytarish** To‘xtatish hodisasida actor yoziladi. Ishni boshqa ruxsatli operator davom ettirsa, yangi sessiya ijrochisi bilan to‘xtashdagi natija egasini [BR-PAUSE-002](../rules/pause.md#br-pause-002) bo‘yicha ajrating.
- **Takror va parallel amal** Avvalgi in_progress o‘tishi paused holatiga ikkinchi marta to‘g‘ri kelmaydi. Ayni event ID uchun [BR-RUN-008](../rules/run.md#br-run-008) ishlaydi. Qayta Resume dan keyin berilgan yangi buyruq alohida amal.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`creates_resumable_output`:106](../../../src/core/production_map/queue/state.rs#L106) · [`allowed_actions_for_control`:65](../../../src/core/production_map/queue/policy.rs#L65) · [`build_output_progress`:309](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L309) · [`queue_action_intent`:39](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L39)
- **Tranzaksiya belgilari** [`FOR UPDATE`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:134](../../../src/db/postgres_production_map/progress/helpers.rs#L134) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |

**Boshqa murojaatlar** [BR-QUEUE-002](../rules/queue.md#br-queue-002) · [BR-MATERIAL-005](../rules/material.md#br-material-005) · [BR-HISTORY-011](../rules/history.md#br-history-011)

## BR-PAUSE-002

[BR-PAUSE-002](../rules/pause.md#br-pause-002) Resume · ERP asosiy · [Test](../coverage/pause.md#br-pause-002)

- **Ijrochi va qaytarish** A1 va A2, master va aparatchining ikkala yo‘nalishi, ikki master uchun [juftliklar](../cross-role.md#juftliklar) mavjud. Teskari yo‘l barcha Resume lar uchun ochiq emas. [BR-PAUSE-005](../rules/pause.md#br-pause-005) nazorat nuqtasi kerak.
- **Takror va parallel amal** Ikki ishchi bir xil pauzadan boshlasa, birinchi o‘tishdan keyin eski holat yoki WIP egasi mos kelmaydi. Yangi ID li HTTP so‘rovini oldingi Resume kvitansiyasi deb qabul qilishga asos yo‘q.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`allowed_actions_for_control`:40](../../../src/core/production_map/queue/policy.rs#L40) · [`allowed_actions_for_control`:79](../../../src/core/production_map/queue/policy.rs#L79) · [`build_resumed_progress`:24](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L24) · [`build_resumed_progress`:110](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L110)
- **Tranzaksiya belgilari** [`FOR UPDATE`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:134](../../../src/db/postgres_production_map/progress/helpers.rs#L134) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:137](../../../src/db/postgres_production_map/scanned_wip.rs#L137) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:138](../../../src/db/postgres_production_map/scanned_wip.rs#L138) |
| [`mini_scanned_wip_inputs`](../db/part-12.md#db-149) | [`INSERT`:132](../../../src/db/postgres_production_map/scanned_wip.rs#L132) |

**Boshqa murojaatlar** [BR-ACCESS-015](../rules/access.md#br-access-015) · [BR-RUN-004](../rules/run.md#br-run-004) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-PAUSE-008](../rules/pause.md#br-pause-008) · [BR-CLOSE-004](../rules/close.md#br-close-004) · [BR-MAP-004](../rules/map.md#br-map-004) · [BR-MAP-011](../rules/map.md#br-map-011) · [BR-CUT-004](../rules/cut.md#br-cut-004)

## BR-PAUSE-003

[BR-PAUSE-003](../rules/pause.md#br-pause-003) Temporary Pause · ERP + V2 · [Test](../coverage/pause.md#br-pause-003)

- **Ijrochi va qaytarish** A1 ishini A2 vaqtincha to‘xtatishi mumkin. To‘xtatuvchi va sessiya egasi alohida qoladi. Yana ishlash [BR-PAUSE-004](../rules/pause.md#br-pause-004) orqali, Re-pause nazorat nuqtasi berilmaydi.
- **Takror va parallel amal** Token bo‘yicha kvitansiya buyurtma, uskuna, rol, ref va sessiya bilan tekshiriladi. Ayni amalni tan olish yana interval ochmaydi. Ikkinchi shaxs avvalgi token bilan o‘sha muvaffaqiyatni ololmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_runWorkerTemporaryPause`:51](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L51)
- **So‘rov va qabul** [API-160](../http/part-07.md#api-160) `POST /v1/mobile/admin/production-maps/temporary-pause`
- **ERP tekshiruvi** [`control`:18](../../../src/core/production_map/temporary_pause.rs#L18) · [`valid_actor`:131](../../../src/core/production_map/temporary_pause.rs#L131) · [`suspension_write`:150](../../../src/core/production_map/temporary_pause.rs#L150)
- **Tranzaksiya belgilari** [`BEGIN`:46](../../../src/db/postgres_production_map/temporary_pause.rs#L46) · [`FOR UPDATE`:69](../../../src/db/postgres_production_map/temporary_pause.rs#L69) · [`COMMIT`:84](../../../src/db/postgres_production_map/temporary_pause.rs#L84) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:149](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L149) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:51](../../../src/db/postgres_production_map/temporary_pause.rs#L51) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:69](../../../src/db/postgres_production_map/temporary_pause.rs#L69) · [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |

**Boshqa murojaatlar** [BR-ACCESS-016](../rules/access.md#br-access-016) · [BR-PAUSE-001](../rules/pause.md#br-pause-001)

## BR-PAUSE-004

[BR-PAUSE-004](../rules/pause.md#br-pause-004) Temporary Resume · ERP asosiy · [Test](../coverage/pause.md#br-pause-004)

- **Ijrochi va qaytarish** Vaqtincha to‘xtatgan xodimga tenglikning o‘zi talab qilinmaydi. Davom ettirgan shaxs active sessiya egasiga aylanadi. Keyingi vaqtinchalik to‘xtash uchun hozirgi nazorat kerak.
- **Takror va parallel amal** Navbat surilgan yoki boshqa ish boshlangan bo‘lsa oldin tayyorlangan nusxa qayta tekshiriladi. Eski markerga ishora qiluvchi so‘rov yangi intervalga tatbiq etilmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_runWorkerTemporaryPause`:99](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L99)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action` · [API-157](../http/part-07.md#api-157) `POST /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`build_resumed_progress`:17](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L17) · [`resume`:249](../../../src/core/production_map/temporary_pause.rs#L249)
- **Tranzaksiya belgilari** [`FOR UPDATE`:97](../../../src/db/postgres_production_map/temporary_pause.rs#L97) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`SELECT`:172](../../../src/db/postgres_production_map/temporary_pause.rs#L172) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:147](../../../src/db/postgres_production_map/temporary_pause.rs#L147) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:149](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L149) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:191](../../../src/db/postgres_production_map/temporary_pause.rs#L191) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:176](../../../src/db/postgres_production_map/temporary_pause.rs#L176) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:415](../../../src/db/postgres_production_map/queue/helpers.rs#L415) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`SELECT`:97](../../../src/db/postgres_production_map/temporary_pause.rs#L97) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:105](../../../src/db/postgres_production_map/temporary_pause.rs#L105) · [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:211](../../../src/db/postgres_production_map/temporary_pause.rs#L211) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:211](../../../src/db/postgres_production_map/temporary_pause.rs#L211) |

**Boshqa murojaatlar** [BR-QUEUE-002](../rules/queue.md#br-queue-002) · [BR-REZKA-001](../rules/rezka.md#br-rezka-001)

## BR-PAUSE-005

[BR-PAUSE-005](../rules/pause.md#br-pause-005) Re-pause imkonini berish · ERP + V2 · [Test](../coverage/pause.md#br-pause-005)

- **Ijrochi va qaytarish** Eski va yangi operator ref lari turlicha bo‘lishi mumkin. Nazorat nuqtasi muvaffaqiyatli Resume doirasida saqlanadi. Uni mustaqil yaratish yo‘li ko‘rinmadi.
- **Takror va parallel amal** Yozishdan oldin oldingi sessiya taqqoslanadi. Keyin material, natija yoki boshqaruv o‘zgarsa trigger saqlangan ruxsatni olib tashlashi mumkin. Mijozdagi eski tugma vakolat bermaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_workerRePauseControl`:25](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/re_pause.dart#L25)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action` · [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`queue_action_intent`:34](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L34) · [`attach_checkpoint`:39](../../../src/core/production_map/re_pause.rs#L39) · [`attach_checkpoint`:83](../../../src/core/production_map/re_pause.rs#L83) · [`prepare_apparatus_queue_action_with_progress`:477](../../../src/core/production_map/queue/execution.rs#L477)
- **Tranzaksiya belgilari** [`FOR UPDATE`:33](../../../src/db/postgres_production_map/re_pause.rs#L33) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:33](../../../src/db/postgres_production_map/re_pause.rs#L33) |

**Boshqa murojaatlar** [BR-RUN-005](../rules/run.md#br-run-005) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-PAUSE-004](../rules/pause.md#br-pause-004)

## BR-PAUSE-006

[BR-PAUSE-006](../rules/pause.md#br-pause-006) Re-pause bajarish · ERP + V2 · [Test](../coverage/pause.md#br-pause-006)

- **Ijrochi va qaytarish** Faqat oxirgi Resume ijrochisi ayni rol va ref bilan qaytara oladi. Eski ishchi keyingi Resume orqali yana ijrochi bo‘lishi mumkin. Avvalgi token unga o‘tmaydi.
- **Takror va parallel amal** Qulf ostida ayni kvitansiya muvaffaqiyatni qaytaradi. Yangi Resume va keyingi yozuvlar eski holatga qaytarilmaydi. Boshqa actor yoki o‘zgargan fingerprint rad.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_runWorkerRePause`:31](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/re_pause.dart#L31)
- **So‘rov va qabul** [API-143](../http/part-06.md#api-143) `POST /v1/mobile/admin/production-maps/re-pause`
- **ERP tekshiruvi** [`checkpoint`:112](../../../src/core/production_map/re_pause.rs#L112) · [`restore`:126](../../../src/core/production_map/re_pause.rs#L126) · [`cancellation_write`:160](../../../src/core/production_map/re_pause.rs#L160) · [`re_pause_resumed_work`:221](../../../src/core/production_map/re_pause.rs#L221)
- **Tranzaksiya belgilari** [`BEGIN`:72](../../../src/db/postgres_production_map/re_pause.rs#L72) · [`FOR UPDATE`:95](../../../src/db/postgres_production_map/re_pause.rs#L95) · [`COMMIT`:138](../../../src/db/postgres_production_map/re_pause.rs#L138) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:386](../../../src/db/postgres_production_map/queue/helpers.rs#L386) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:95](../../../src/db/postgres_production_map/re_pause.rs#L95) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:149](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L149) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:77](../../../src/db/postgres_production_map/re_pause.rs#L77) · [`INSERT`:435](../../../src/db/postgres_production_map/queue/helpers.rs#L435) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:105](../../../src/db/postgres_production_map/re_pause.rs#L105) · [`UPDATE`:372](../../../src/db/postgres_production_map/queue/helpers.rs#L372) · [`INSERT`:384](../../../src/db/postgres_production_map/queue/helpers.rs#L384) |

**Boshqa murojaatlar** [BR-ACCESS-002](../rules/access.md#br-access-002) · [BR-MACHINE-001](../rules/machine.md#br-machine-001)

## BR-PAUSE-007

[BR-PAUSE-007](../rules/pause.md#br-pause-007) Vaqtinchalik pauza javobini qabul qilish · V2 · [Test](../coverage/pause.md#br-pause-007)

- **Ijrochi va qaytarish** Akkaunt yoki server almashganda A1 boshlagan javob A2 oynasiga qo‘llanmaydi. Mahalliy oynani yopish serverdagi yozuvni qaytarmaydi.
- **Takror va parallel amal** V2 javob uzilsa snapshot oladi. Bir paytdagi boshqa qurilma buyrug‘iga serverdagi token va kvitansiya bo‘yicha [BR-PAUSE-003](../rules/pause.md#br-pause-003) javob beradi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_runWorkerTemporaryPause`:64](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L64) · [`_runWorkerTemporaryPause`:99](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/temporary_pause.dart#L99)
- **So‘rov va qabul** [API-160](../http/part-07.md#api-160) `POST /v1/mobile/admin/production-maps/temporary-pause`
- **ERP tekshiruvi** [`production_map_temporary_pause`:35](../../../src/http/handlers/admin/production_maps/temporary_pause.rs#L35)

## BR-PAUSE-008

[BR-PAUSE-008](../rules/pause.md#br-pause-008) Rulonni yechish va smena · ERP asosiy · [Test](../coverage/pause.md#br-pause-008)

- **Ijrochi va qaytarish** Uskunada qoldirib topshirish va yechib olish turlicha natija beradi. Yangi ijrochi [BR-PAUSE-002](../rules/pause.md#br-pause-002) da olinadi. Bosmada ishlab chiqarishni davom ettirmasdan hisobni yopish [BR-CLOSE-007](../rules/close.md#br-close-007) da.
- **Takror va parallel amal** Oddiy yechishdan so‘ng navbat paused. Laminatsiyaning allaqachon paused ishini yechish uchun alohida nazorat va apparatda boshqa ish yo‘qligi kerak. Eski handoff oddiy Re-pause ga yetmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`next_queue_state`:139](../../../src/core/production_map/queue/state.rs#L139) · [`allowed_actions_for_control`:61](../../../src/core/production_map/queue/policy.rs#L61) · [`queue_action_intent`:54](../../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L54) · [`build_output_progress`:477](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L477)
- **Tranzaksiya belgilari** [`FOR UPDATE`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`ON CONFLICT`:136](../../../src/db/postgres_production_map/progress/helpers.rs#L136) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:134](../../../src/db/postgres_production_map/progress/helpers.rs#L134) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:93](../../../src/db/postgres_production_map/progress/helpers.rs#L93) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`INSERT`:24](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L24) |

**Boshqa murojaatlar** [BR-RUN-004](../rules/run.md#br-run-004) · [BR-PAUSE-001](../rules/pause.md#br-pause-001)
