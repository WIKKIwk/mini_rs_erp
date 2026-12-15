# Tarozi, kirim va partiya · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-batch) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/batch.md) · [Kirish va SQL](../trace/batch.md) · [Sinovlar](../coverage/batch.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-BATCH-001

[BR-BATCH-001](../rules/batch.md#br-batch-001) GScale material vazifalari va katalogi · ERP asosiy · [Test](../coverage/batch.md#br-batch-001)

- **Ijrochi va qaytarish** Master va ta’minotchiga qaytgan bir xil material har biri uchun o‘z doirasi bilan hisoblanadi. Katalog itemni band qilmaydi. [BR-BATCH-002](../rules/batch.md#br-batch-002) · [BR-BATCH-007](../rules/batch.md#br-batch-007).
- **Takror va parallel amal** Ombor, guruh yoki order tayinlovi ikki so‘rov orasida o‘zgarsa tanlov eskiradi. Qayta o‘qishda yangi tarkib qaytishi mumkin.
- **V2 konteksti** [`AppRoutes.gscaleMode`](../navigation.md#route-gscalemode) · [`AppRoutes.materialHome`](../navigation.md#route-materialhome)
- **So‘rov va qabul** [API-241](../http/part-11.md#api-241) `GET /v1/mobile/gscale/items` · [API-244](../http/part-11.md#api-244) `POST /v1/mobile/gscale/material-tasks`
- **ERP tekshiruvi** [`Capability::GscaleCatalogRead`:322](../../../src/core/authz_catalog.rs#L322)

**Boshqa murojaatlar** [BR-CATALOG-001](../rules/catalog.md#br-catalog-001)

## BR-BATCH-002

[BR-BATCH-002](../rules/batch.md#br-batch-002) RPS partiya ochish · ERP asosiy · [Test](../coverage/batch.md#br-batch-002)

- **Ijrochi va qaytarish** Partiya egasi rol va ref bo‘yicha olinadi. Boshqa ishchining o‘z kaliti bor. Faolini yopish [BR-BATCH-006](../rules/batch.md#br-batch-006) orqali, yopilgan ID ni Start bilan tiklash ko‘rinmadi.
- **Takror va parallel amal** Bitta service ichida ochish hayot sikli yozuv qulfi va o‘zgartirish qulfi ostida. Shu egada faol yozuv paydo bo‘lgan bo‘lsa takroriy Start rad. Turli service nusxalarini bu xotira qulfi bog‘lamaydi.
- **V2 konteksti** [`AppRoutes.gscaleMode`](../navigation.md#route-gscalemode)
- **So‘rov va qabul** [API-422](../http/part-18.md#api-422) `POST /v1/mobile/rps/batch/start` · [API-423](../http/part-18.md#api-423) `GET /v1/mobile/rps/batch/state`
- **ERP tekshiruvi** [`Capability::RpsBatchManage`:334](../../../src/core/authz_catalog.rs#L334) · [`start`:33](../../../src/core/rps_batch/service.rs#L33) · [`normalize_start`:274](../../../src/core/rps_batch/service.rs#L274) · [`new_batch_code`:195](../../../src/core/rps_batch/models.rs#L195)
- **Tranzaksiya belgilari** [`ON CONFLICT`:262](../../../src/db/postgres_rps_batch.rs#L262) · [`Service lifecycle write`:38](../../../src/core/rps_batch/service.rs#L38) · [`Service mutation`:39](../../../src/core/rps_batch/service.rs#L39)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_rps_batch_identities`](../db/part-12.md#db-147) | [`INSERT`:260](../../../src/db/postgres_rps_batch.rs#L260) · [`SELECT`:273](../../../src/db/postgres_rps_batch.rs#L273) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`INSERT`:219](../../../src/db/postgres_rps_batch.rs#L219) |

**Boshqa murojaatlar** [BR-BATCH-001](../rules/batch.md#br-batch-001) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)

## BR-BATCH-003

[BR-BATCH-003](../rules/batch.md#br-batch-003) Partiya parametrlarini yangilash · ERP asosiy · [Test](../coverage/batch.md#br-batch-003)

- **Ijrochi va qaytarish** Egasi o‘z faol partiyasini o‘zgartiradi. Boshqa xodimga o‘tkazish yo‘q. Eski parametrga qaytish uchun ham yangi revision talab etiladi. [BR-BATCH-004](../rules/batch.md#br-batch-004).
- **Takror va parallel amal** Bitta service dagi ikki tahrir ketma-ket tekshiriladi. Birinchisi revision ni oshirsa ikkinchisining eski kutilmasi o‘tmaydi. Chop davomida yozuv qulfi kutiladi.
- **V2 konteksti** [`AppRoutes.gscaleMode`](../navigation.md#route-gscalemode)
- **So‘rov va qabul** [API-425](../http/part-18.md#api-425) `POST /v1/mobile/rps/batch/update`
- **ERP tekshiruvi** [`update`:68](../../../src/core/rps_batch/service.rs#L68) · [`normalize_tare`:354](../../../src/core/rps_batch/service.rs#L354) · [`validate_update_context`:38](../../../src/core/rps_batch/service_parts/request_validation.rs#L38)
- **Tranzaksiya belgilari** [`BEGIN`:39](../../../src/db/postgres_rps_batch.rs#L39) · [`COMMIT`:44](../../../src/db/postgres_rps_batch.rs#L44) · [`ON CONFLICT`:223](../../../src/db/postgres_rps_batch.rs#L223) · [`Service lifecycle write`:73](../../../src/core/rps_batch/service.rs#L73) · [`Service mutation`:74](../../../src/core/rps_batch/service.rs#L74)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`INSERT`:219](../../../src/db/postgres_rps_batch.rs#L219) |

## BR-BATCH-004

[BR-BATCH-004](../rules/batch.md#br-batch-004) Partiyadan drayver orqali chop etish · ERP asosiy · [Test](../coverage/batch.md#br-batch-004)

- **Ijrochi va qaytarish** Chop egasi faol partiya bo‘yicha tekshiriladi. Keyingi operator boshqa owner kalitidan eski partiyani davom ettira olmaydi. Stop tayyor yorliq va kirimni bekor qilmaydi. [BR-BATCH-006](../rules/batch.md#br-batch-006).
- **Takror va parallel amal** Hayot sikli o‘qish qulfi boshqa chopni o‘zi to‘xtatmaydi. Record yozishda alohida qulf va bo‘sh bo‘lmagan EPC bo‘yicha tekshiruv bor. Bir paytda kelgan ikki chop yangi EPC lar hosil qilishi mumkin.
- **V2 konteksti** [`AppRoutes.gscaleMode`](../navigation.md#route-gscalemode)
- **So‘rov va qabul** [API-421](../http/part-18.md#api-421) `POST /v1/mobile/rps/batch/print`
- **ERP tekshiruvi** [`record_print`:179](../../../src/core/rps_batch/service.rs#L179) · [`material_receipt_request`:221](../../../src/core/rps_batch/service.rs#L221) · [`validate_print_context`:53](../../../src/core/rps_batch/service_parts/request_validation.rs#L53) · [`print_material_receipt_driver_once_job_strict`:259](../../../crates/mini_rs_gscale_domain/src/service/print.rs#L259)
- **Tranzaksiya belgilari** [`BEGIN`:107](../../../src/db/postgres_gscale_receipt_store.rs#L107) · [`COMMIT`:145](../../../src/db/postgres_gscale_receipt_store.rs#L145) · [`ON CONFLICT`:223](../../../src/db/postgres_rps_batch.rs#L223) · [`Service lifecycle read`:233](../../../src/core/rps_batch/service.rs#L233) · [`Service mutation`:185](../../../src/core/rps_batch/service.rs#L185)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`UPDATE`:111](../../../src/db/postgres_gscale_receipt_store.rs#L111) · [`INSERT`:48](../../../src/db/postgres_gscale_receipt_store.rs#L48) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`INSERT`:133](../../../src/db/postgres_gscale_receipt_store.rs#L133) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:32](../../../src/db/postgres_gscale_receipt_store.rs#L32) · [`INSERT`:95](../../../src/db/postgres_gscale_receipt.rs#L95) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`INSERT`:219](../../../src/db/postgres_rps_batch.rs#L219) |

**Boshqa murojaatlar** [BR-BATCH-003](../rules/batch.md#br-batch-003) · [BR-BATCH-007](../rules/batch.md#br-batch-007) · [BR-BATCH-008](../rules/batch.md#br-batch-008)

## BR-BATCH-005

[BR-BATCH-005](../rules/batch.md#br-batch-005) Mijoz printerini tasdiqlash · ERP asosiy · [Test](../coverage/batch.md#br-batch-005)

- **Ijrochi va qaytarish** Tasdiqlovchi hisob uchun partiya va tayinlov konteksti yana tekshiriladi. Printerdan chiqqan qog‘ozni prepare yoki confirm qaytarmaydi. [BR-BATCH-006](../rules/batch.md#br-batch-006).
- **Takror va parallel amal** Ikki bosqich orasida batch tahrirlanishi yoki yopilishi mumkin. Mos EPC va avvaldan mavjud stock qayta ishlatiladi. Birinchi ikki confirm bir vaqtda kelganda to‘liq natija haqiqiy bazada sinalmadi.
- **V2 konteksti** [`AppRoutes.gscaleMode`](../navigation.md#route-gscalemode)
- **So‘rov va qabul** [API-419](../http/part-18.md#api-419) `POST /v1/mobile/rps/batch/client-print/prepare` · [API-418](../http/part-18.md#api-418) `POST /v1/mobile/rps/batch/client-print/confirm`
- **ERP tekshiruvi** [`prepare_material_receipt_client_print`:43](../../../crates/mini_rs_gscale_domain/src/service/print.rs#L43) · [`confirm_material_receipt_client_print`:61](../../../crates/mini_rs_gscale_domain/src/service/print.rs#L61) · [`record_confirmed_material_receipt`:35](../../../crates/mini_rs_gscale_domain/src/service/recording.rs#L35) · [`validate_existing_receipt`:94](../../../crates/mini_rs_gscale_domain/src/service/recording.rs#L94)
- **Tranzaksiya belgilari** [`ON CONFLICT`:223](../../../src/db/postgres_rps_batch.rs#L223) · [`BEGIN`:107](../../../src/db/postgres_gscale_receipt_store.rs#L107) · [`COMMIT`:145](../../../src/db/postgres_gscale_receipt_store.rs#L145) · [`Service lifecycle read`:233](../../../src/core/rps_batch/service.rs#L233) · [`Service mutation`:185](../../../src/core/rps_batch/service.rs#L185)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`INSERT`:48](../../../src/db/postgres_gscale_receipt_store.rs#L48) · [`UPDATE`:111](../../../src/db/postgres_gscale_receipt_store.rs#L111) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`INSERT`:133](../../../src/db/postgres_gscale_receipt_store.rs#L133) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:32](../../../src/db/postgres_gscale_receipt_store.rs#L32) · [`INSERT`:95](../../../src/db/postgres_gscale_receipt.rs#L95) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`INSERT`:219](../../../src/db/postgres_rps_batch.rs#L219) |

**Boshqa murojaatlar** [BR-STOCK-015](../rules/stock.md#br-stock-015)

## BR-BATCH-006

[BR-BATCH-006](../rules/batch.md#br-batch-006) Partiyani yopish va tarixni ko‘rish · ERP asosiy · [Test](../coverage/batch.md#br-batch-006)

- **Ijrochi va qaytarish** Egasi almashsa oldingi batch ID yangi owner kalitida yetarli bo‘lmaydi. Stop tarixni saqlaydi. Yangidan [BR-BATCH-002](../rules/batch.md#br-batch-002) boshqa partiya ochadi.
- **Takror va parallel amal** Service da stop davom etayotgan chopni kutadi. Mos ID allaqachon inactive bo‘lsa revision yana oshmaydi. Kech kelgan fail_batch boshqa batch ID ga xato yozmaydi.
- **V2 konteksti** [`AppRoutes.gscaleMode`](../navigation.md#route-gscalemode) · [`AppRoutes.materialHistory`](../navigation.md#route-materialhistory)
- **So‘rov va qabul** [API-424](../http/part-18.md#api-424) `POST /v1/mobile/rps/batch/stop` · [API-420](../http/part-18.md#api-420) `GET /v1/mobile/rps/batch/history` · [API-423](../http/part-18.md#api-423) `GET /v1/mobile/rps/batch/state`
- **ERP tekshiruvi** [`stop`:91](../../../src/core/rps_batch/service.rs#L91) · [`fail_batch`:152](../../../src/core/rps_batch/service.rs#L152) · [`validate_stop_context`:19](../../../src/core/rps_batch/service_parts/request_validation.rs#L19) · [`complete`:359](../../../src/core/rps_batch/store.rs#L359)
- **Tranzaksiya belgilari** [`BEGIN`:55](../../../src/db/postgres_rps_batch.rs#L55) · [`ON CONFLICT`:71](../../../src/db/postgres_rps_batch.rs#L71) · [`COMMIT`:88](../../../src/db/postgres_rps_batch.rs#L88) · [`Service lifecycle write`:96](../../../src/core/rps_batch/service.rs#L96) · [`Service mutation`:97](../../../src/core/rps_batch/service.rs#L97)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_rps_batch_history`](../db/part-12.md#db-146) | [`INSERT`:67](../../../src/db/postgres_rps_batch.rs#L67) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`INSERT`:219](../../../src/db/postgres_rps_batch.rs#L219) |

**Boshqa murojaatlar** [BR-BATCH-005](../rules/batch.md#br-batch-005)

## BR-BATCH-007

[BR-BATCH-007](../rules/batch.md#br-batch-007) Partiyasiz QR kirimi · ERP alohida · [Test](../coverage/batch.md#br-batch-007)

- **Ijrochi va qaytarish** Shaxs sessiyadan olinadi. Partiya egasini tekshirish bu yo‘lga tatbiq qilinmaydi. Xatodagi qoralamani tozalash bosilgan yorliqni yoki tasdiqlangan kirimni qaytarmaydi.
- **Takror va parallel amal** Chop va qoralama ishlari alohida tugashi mumkin. Aloqa uzilganda fizik yorliq va submit holati mustaqil tekshiriladi. Yangi so‘rovni birinchi so‘rov bilan tenglashtirish dalili yo‘q.
- **V2 konteksti** [`AppRoutes.gscaleMode`](../navigation.md#route-gscalemode)
- **So‘rov va qabul** [API-242](../http/part-11.md#api-242) `POST /v1/mobile/gscale/material-receipt/print`
- **V2 yo‘li tasdiqlanmagan** [API-242](../http/part-11.md#api-242)
- **ERP tekshiruvi** [`print_material_receipt_driver_first_with_late_error`:158](../../../crates/mini_rs_gscale_domain/src/service/print.rs#L158) · [`record_parallel_material_receipt_inner`:125](../../../crates/mini_rs_gscale_domain/src/service/recording.rs#L125)
- **Tranzaksiya belgilari** [`BEGIN`:107](../../../src/db/postgres_gscale_receipt_store.rs#L107) · [`COMMIT`:145](../../../src/db/postgres_gscale_receipt_store.rs#L145) · [`ON CONFLICT`:57](../../../src/db/postgres_gscale_receipt_store.rs#L57)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`UPDATE`:111](../../../src/db/postgres_gscale_receipt_store.rs#L111) · [`INSERT`:48](../../../src/db/postgres_gscale_receipt_store.rs#L48) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`INSERT`:133](../../../src/db/postgres_gscale_receipt_store.rs#L133) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:32](../../../src/db/postgres_gscale_receipt_store.rs#L32) · [`INSERT`:95](../../../src/db/postgres_gscale_receipt.rs#L95) |

**Boshqa murojaatlar** [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-STOCK-013](../rules/stock.md#br-stock-013) · [BR-STOCK-017](../rules/stock.md#br-stock-017)

## BR-BATCH-008

[BR-BATCH-008](../rules/batch.md#br-batch-008) Avtomatik tarozi chopi · V2 · [Test](../coverage/batch.md#br-batch-008)

- **Ijrochi va qaytarish** Mahalliy mezon yangi operatorni partiya egasi qilmaydi. Kalitni qayta o‘rnatish fizik chopni qaytarmaydi. [BR-BATCH-004](../rules/batch.md#br-batch-004) · [BR-BATCH-005](../rules/batch.md#br-batch-005).
- **Takror va parallel amal** Bir qurilmada uch kasrgacha teng kalit takrorni to‘sadi. Turli qurilmalar bitta mahalliy kalitni bo‘lishmaydi. Avtomatik chopning serverdagi yakuni alohida tekshiriladi.
- **V2 konteksti** [`AppRoutes.gscaleMode`](../navigation.md#route-gscalemode)
- **V2 holati yoki taqdimot** [`autoBatchPrintKey`:4](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app_helpers_part_07.dart#L4) · [`shouldTriggerAutoBatchPrint`:21](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app_helpers_part_07.dart#L21) · [`_maybeAutoPrintStableBatch`:181](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_04.dart#L181)
- **Kirish** Mustaqil HTTP yo‘li ajratilmadi.
