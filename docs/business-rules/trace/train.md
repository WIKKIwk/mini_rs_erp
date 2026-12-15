# O‘quv buyurtmalari · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-train) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/train.md) · [Kirish va SQL](../trace/train.md) · [Sinovlar](../coverage/train.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-TRAIN-001

[BR-TRAIN-001](../rules/train.md#br-train-001) O‘quv rejimini apparatga ulash · ERP asosiy · [Test](../coverage/train.md#br-train-001)

- **Ijrochi va qaytarish** Vakolatli boshqaruvchi rejimni o‘chiradi. Yangi operatorning overlay i o‘z assignmenti bilan hisoblanadi. Rejimni o‘chirish mashq yozuvlarini o‘chirishga teng emas.
- **Takror va parallel amal** Apparat ID bo‘yicha upsert ishlaydi. Shu ID ga ikki qiymat yuborilsa oxirgi saqlangan rejim qayta o‘qiladi. Eski ekran mode o‘zgarmaganini kafolatlamaydi.
- **V2 konteksti** [`AppRoutes.adminTraining`](../navigation.md#route-admintraining)
- **So‘rov va qabul** [API-193](../http/part-09.md#api-193) `GET /v1/mobile/admin/training/apparatus` · [API-194](../http/part-09.md#api-194) `PUT /v1/mobile/admin/training/apparatus` · [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`training_apparatus_modes`:57](../../../src/http/handlers/admin/training_parts/part_07.rs#L57) · [`worker_training_overlay`:242](../../../src/http/handlers/admin/training_parts/part_02.rs#L242) · [`merge_worker_training_overlay`:103](../../../src/http/handlers/admin/training_parts/part_03.rs#L103) · [`production_map_queue_action`:95](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L95)
- **Tranzaksiya belgilari** [`ON CONFLICT`:232](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L232)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:231](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L231) |
| [`mini_training_apparatus_modes`](../db/part-12.md#db-152) | [`INSERT`:229](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L229) |

**Boshqa murojaatlar** [BR-PAINT-003](../rules/paint.md#br-paint-003) · [BR-TRAIN-002](../rules/train.md#br-train-002)

## BR-TRAIN-002

[BR-TRAIN-002](../rules/train.md#br-train-002) O‘quv xaritasi va buyurtmasini saqlash · ERP asosiy · [Test](../coverage/train.md#br-train-002)

- **Ijrochi va qaytarish** Yaratish va o‘chirishda admin yoki map manage sharti bor. Training orderni olib tashlash haqiqiy ishlab chiqarishga o‘tish emas. Tiklash yo‘li ko‘rinmadi.
- **Takror va parallel amal** Order raqami takrori bilan mavjud xaritani ID orqali tahrirlash farqli yo‘llar. Ikki muharrirning o‘zgarishini birlashtiradigan versiyalash tasdiqlanmadi.
- **V2 konteksti** [`AppRoutes.adminTraining`](../navigation.md#route-admintraining) · [`AppRoutes.adminProductionMapTest`](../navigation.md#route-adminproductionmaptest)
- **So‘rov va qabul** [API-203](../http/part-09.md#api-203) `GET /v1/mobile/admin/training/production-maps` · [API-204](../http/part-09.md#api-204) `PUT /v1/mobile/admin/training/production-maps` · [API-205](../http/part-09.md#api-205) `PUT /v1/mobile/admin/training/production-maps/with-order` · [API-202](../http/part-09.md#api-202) `DELETE /v1/mobile/admin/training/production-maps`
- **ERP tekshiruvi** [`training_production_maps`:248](../../../src/http/handlers/admin/training_parts/part_06.rs#L248) · [`training_production_map_save_with_order`:2](../../../src/http/handlers/admin/training_parts/part_07.rs#L2) · [`snapshot_new_training_order_rezka_kadr_count`:14](../../../src/http/handlers/admin/training_parts/part_01.rs#L14) · [`allows`:108](../../../src/http/router/mobile/brigader.rs#L108)
- **Tranzaksiya belgilari** [`BEGIN`:100](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L100) · [`COMMIT`:109](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L109)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_training_input_batches`](../db/part-12.md#db-153) | [`DELETE`:40](../../../src/db/postgres_training_workspace_delete.rs#L40) |
| [`mini_training_order_images`](../db/part-12.md#db-154) | [`DELETE`:22](../../../src/db/postgres_training_workspace_delete.rs#L22) |
| [`mini_training_production_maps`](../db/part-12.md#db-155) | [`SELECT`:121](../../../src/db/postgres_training_workspace_parts/part_01.rs#L121) · [`DELETE`:56](../../../src/db/postgres_training_workspace_delete.rs#L56) |
| [`mini_training_progress_batches`](../db/part-12.md#db-156) | [`DELETE`:44](../../../src/db/postgres_training_workspace_delete.rs#L44) |
| [`mini_training_queue_events`](../db/part-13.md#db-157) | [`DELETE`:48](../../../src/db/postgres_training_workspace_delete.rs#L48) |
| [`mini_training_queue_states`](../db/part-13.md#db-158) | [`DELETE`:52](../../../src/db/postgres_training_workspace_delete.rs#L52) |
| [`mini_training_quick_order_templates`](../db/part-13.md#db-159) | [`SELECT`:18](../../../src/db/postgres_training_workspace_delete.rs#L18) · [`DELETE`:27](../../../src/db/postgres_training_workspace_delete.rs#L27) |
| [`mini_training_raw_material_assignments`](../db/part-13.md#db-160) | [`DELETE`:36](../../../src/db/postgres_training_workspace_delete.rs#L36) |
| [`mini_training_returned_paint_reports`](../db/part-13.md#db-161) | [`DELETE`:32](../../../src/db/postgres_training_workspace_delete.rs#L32) |

**Boshqa murojaatlar** [BR-TRAIN-008](../rules/train.md#br-train-008)

## BR-TRAIN-003

[BR-TRAIN-003](../rules/train.md#br-train-003) O‘quv WIP to‘plamini yaratish va olish · ERP asosiy · [Test](../coverage/train.md#br-train-003)

- **Ijrochi va qaytarish** Boshlashni operator, generatsiya va olib tashlashni vakolatli boshqaruvchi bajaradi. DELETE scope i toraytirilmasa ko‘p kirim va progressga ta’sir qiladi.
- **Takror va parallel amal** Generatsiya oldidan pending va started tekshiriladi. Boshqa qurilmadagi Start va to‘plam o‘chirish o‘rtasidagi poygada claim saqlanishi tasdiqlanmadi.
- **V2 konteksti** [`AppRoutes.adminTraining`](../navigation.md#route-admintraining)
- **So‘rov va qabul** [API-200](../http/part-09.md#api-200) `GET /v1/mobile/admin/training/input-batches` · [API-201](../http/part-09.md#api-201) `POST /v1/mobile/admin/training/input-batches` · [API-199](../http/part-09.md#api-199) `DELETE /v1/mobile/admin/training/input-batches`
- **ERP tekshiruvi** [`training_input_batches`:304](../../../src/http/handlers/admin/training_parts/part_06.rs#L304) · [`training_input_batches`:360](../../../src/http/handlers/admin/training_parts/part_06.rs#L360) · [`training_input_batches`:428](../../../src/http/handlers/admin/training_parts/part_06.rs#L428) · [`training_input_stage_for_map`:198](../../../src/http/handlers/admin/training_parts/part_01.rs#L198)
- **Tranzaksiya belgilari** [`BEGIN`:286](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L286) · [`COMMIT`:314](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L314) · [`ON CONFLICT`:137](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L137)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:301](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L301) |
| [`mini_training_input_batches`](../db/part-12.md#db-153) | [`INSERT`:299](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L299) · [`DELETE`:27](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L27) |
| [`mini_training_progress_batches`](../db/part-12.md#db-156) | [`DELETE`:45](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L45) · [`INSERT`:134](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L134) |

**Boshqa murojaatlar** [BR-TRAIN-005](../rules/train.md#br-train-005) · [BR-TRAIN-007](../rules/train.md#br-train-007)

## BR-TRAIN-004

[BR-TRAIN-004](../rules/train.md#br-train-004) O‘quv materialini ulash va Start · ERP asosiy · [Test](../coverage/train.md#br-train-004)

- **Ijrochi va qaytarish** Ta’minotchi biriktira olishi training Start ni bajarish huquqi bermaydi. Assignmentni yechish, tanlangan WIP ni bo‘shatish va navbat reseti alohida. [BR-TRAIN-007](../rules/train.md#br-train-007).
- **Takror va parallel amal** Biriktirishni ketma-ket takrorlashda registrsiz dublikat aniqlanadi. Parallel SELECT va INSERT orasidagi to‘qnashuv ochiq. O‘chirish takrorida satr qolmasa 404.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-207](../http/part-09.md#api-207) `GET /v1/mobile/admin/training/raw-material-assignments` · [API-208](../http/part-09.md#api-208) `POST /v1/mobile/admin/training/raw-material-assignments` · [API-206](../http/part-09.md#api-206) `DELETE /v1/mobile/admin/training/raw-material-assignments` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`training_raw_material_assignments`:263](../../../src/http/handlers/admin/training_parts/part_07.rs#L263) · [`training_queue_action`:19](../../../src/http/handlers/admin/training_parts/part_04.rs#L19) · [`training_queue_action`:228](../../../src/http/handlers/admin/training_parts/part_04.rs#L228) · [`training_queue_action`:265](../../../src/http/handlers/admin/training_parts/part_04.rs#L265)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:208](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L208) |
| [`mini_training_raw_material_assignments`](../db/part-13.md#db-160) | [`SELECT`:181](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L181) · [`INSERT`:206](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L206) · [`DELETE`:237](../../../src/db/postgres_training_workspace_impl_parts/part_01.rs#L237) |

## BR-TRAIN-005

[BR-TRAIN-005](../rules/train.md#br-train-005) O‘quv ishini topshirish · ERP asosiy · [Test](../coverage/train.md#br-train-005)

- **Ijrochi va qaytarish** Operator tegishli training control bilan davom ettiradi. Navbat reseti barcha bo‘yoq, progress va fizik chop oqibatlarini qaytarmaydi. [BR-TRAIN-007](../rules/train.md#br-train-007).
- **Takror va parallel amal** Bir xil state kalitidagi upsert yangi event yozilmasligini kafolatlamaydi. Bo‘yoq saqlanib, asosiy yozuv yoki keyingi chop muvaffaqiyatsiz bo‘lishi mumkin.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`training_queue_action`:125](../../../src/http/handlers/admin/training_parts/part_04.rs#L125) · [`training_queue_action`:168](../../../src/http/handlers/admin/training_parts/part_04.rs#L168) · [`training_queue_action`:208](../../../src/http/handlers/admin/training_parts/part_04.rs#L208) · [`training_queue_action`:318](../../../src/http/handlers/admin/training_parts/part_04.rs#L318)
- **Tranzaksiya belgilari** [`BEGIN`:370](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L370) · [`ON CONFLICT`:377](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L377) · [`COMMIT`:430](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L430)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:376](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L376) |
| [`mini_training_progress_batches`](../db/part-12.md#db-156) | [`INSERT`:410](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L410) |
| [`mini_training_queue_events`](../db/part-13.md#db-157) | [`INSERT`:389](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L389) |
| [`mini_training_queue_states`](../db/part-13.md#db-158) | [`INSERT`:374](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L374) |

**Boshqa murojaatlar** [BR-TRAIN-006](../rules/train.md#br-train-006)

## BR-TRAIN-006

[BR-TRAIN-006](../rules/train.md#br-train-006) O‘quv holati va tarixini ko‘rish · ERP asosiy · [Test](../coverage/train.md#br-train-006)

- **Ijrochi va qaytarish** Completed yangi ijrochining ref i bilan o‘qiladi. Boshqaruvdagi status so‘rovi uchun boshqa grant ishlaydi. O‘qish tarixni ortga qaytarmaydi.
- **Takror va parallel amal** Oxirgi hodisa va state o‘zgarsa oldingi qator boshqa statusda ko‘rinadi. Parallel resetdan so‘ng avvalgi ro‘yxatga tayanish mumkin emas.
- **V2 konteksti** [`AppRoutes.adminTraining`](../navigation.md#route-admintraining)
- **So‘rov va qabul** [API-195](../http/part-09.md#api-195) `GET /v1/mobile/admin/training/completed-orders` · [API-210](../http/part-09.md#api-210) `GET /v1/mobile/admin/training/statuses`
- **ERP tekshiruvi** [`training_completed_orders`:123](../../../src/http/handlers/admin/training_parts/part_07.rs#L123) · [`training_order_statuses`:168](../../../src/http/handlers/admin/training_parts/part_07.rs#L168) · [`allows`:108](../../../src/http/router/mobile/brigader.rs#L108)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_training_queue_events`](../db/part-13.md#db-157) | [`SELECT`:71](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L71) |
| [`mini_training_queue_states`](../db/part-13.md#db-158) | [`SELECT`:280](../../../src/db/postgres_training_workspace_impl_parts/part_02.rs#L280) |

**Boshqa murojaatlar** [BR-TRAIN-007](../rules/train.md#br-train-007)

## BR-TRAIN-007

[BR-TRAIN-007](../rules/train.md#br-train-007) O‘quv navbatini qayta boshlash · ERP asosiy · [Test](../coverage/train.md#br-train-007)

- **Ijrochi va qaytarish** Boshqaruvchi apparat yoki umumiy doirani tanlaydi. Operatorning boshqa order bo‘yicha ishlayotgani bo‘sh filtrni toraytirmaydi. O‘chgan eventni bu yo‘l tiklamaydi.
- **Takror va parallel amal** Orada yangi state bo‘lmasa ikkinchi resetda sanaladigan state qolmaydi. Parallel yangi hisobot va resetdan qaysi event qolishi amalda tekshirilmagan.
- **V2 konteksti** [`AppRoutes.adminTraining`](../navigation.md#route-admintraining)
- **So‘rov va qabul** [API-209](../http/part-09.md#api-209) `POST /v1/mobile/admin/training/restart`
- **ERP tekshiruvi** [`training_restart`:94](../../../src/http/handlers/admin/training_parts/part_07.rs#L94) · [`allows`:108](../../../src/http/router/mobile/brigader.rs#L108)
- **Tranzaksiya belgilari** [`BEGIN`:97](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L97) · [`COMMIT`:139](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L139)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_training_queue_events`](../db/part-13.md#db-157) | [`DELETE`:120](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L120) |
| [`mini_training_queue_states`](../db/part-13.md#db-158) | [`DELETE`:101](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L101) |

## BR-TRAIN-008

[BR-TRAIN-008](../rules/train.md#br-train-008) O‘quv rasmini yuklash va olib tashlash · ERP asosiy · [Test](../coverage/train.md#br-train-008)

- **Ijrochi va qaytarish** Bir xil ref kaliti masalasi ochiq. O‘zga owner GET yoki DELETE orqali faylga kira olmaydi. Yangi upload eskisini tiklash amali sifatida belgilanmagan.
- **Takror va parallel amal** Kalit egasi va ID bir xil bo‘lsa mazmun yangilanadi. Boshqa ID yaratilsa avvalgi rasm o‘zicha qolishi mumkin. Parallel o‘chirishda bog‘liq o‘quv hisoboti holati sinalmagan.
- **V2 konteksti** [`AppRoutes.adminTraining`](../navigation.md#route-admintraining)
- **So‘rov va qabul** [API-197](../http/part-09.md#api-197) `POST /v1/mobile/admin/training/images` · [API-196](../http/part-09.md#api-196) `DELETE /v1/mobile/admin/training/images` · [API-198](../http/part-09.md#api-198) `GET /v1/mobile/admin/training/images/view`
- **ERP tekshiruvi** [`training_order_image_upload`:338](../../../src/http/handlers/admin/training_parts/part_07.rs#L338) · [`training_order_image_view`:426](../../../src/http/handlers/admin/training_parts/part_07.rs#L426) · [`image_extension`:30](../../../src/http/handlers/admin/training_parts/part_08.rs#L30) · [`allows`:108](../../../src/http/router/mobile/brigader.rs#L108)
- **Tranzaksiya belgilari** [`ON CONFLICT`:242](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L242)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_training_order_images`](../db/part-12.md#db-154) | [`INSERT`:239](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L239) · [`SELECT`:268](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L268) · [`DELETE`:292](../../../src/db/postgres_training_workspace_impl_parts/part_03.rs#L292) |
