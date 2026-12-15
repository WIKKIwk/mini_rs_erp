# QR va chop etish · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-qr) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/qr.md) · [Kirish va SQL](../trace/qr.md) · [Sinovlar](../coverage/qr.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-QR-001

[BR-QR-001](../rules/qr.md#br-qr-001) QR lookup · ERP + V2 · [Test](../coverage/qr.md#br-qr-001)

- **Ijrochi va qaytarish** Skan qiluvchi, producer va consumer boshqa odamlar bo‘lishi mumkin. Skan egani almashtirmaydi. Ruxsatsiz orderdan olingan QR tayinlovni kengaytirmaydi.
- **Takror va parallel amal** Ikki skan ikkita foydalanish huquqini bermaydi. Boshqa qurilma oldin band qilsa keyingi yozuv joriy manba va apparat bo‘yicha baholanadi.
- **V2 konteksti** [`AppRoutes.adminProgressQrScan`](../navigation.md#route-adminprogressqrscan) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-134](../http/part-06.md#api-134) `POST /v1/mobile/admin/production-maps/progress-qr/lookup`
- **ERP tekshiruvi** [`progress_batch_for_qr`:68](../../../src/core/production_map/progress_session/service_progress.rs#L68)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`DDL`:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) |

**Boshqa murojaatlar** [BR-ACCESS-006](../rules/access.md#br-access-006) · [BR-WIP-003](../rules/wip.md#br-wip-003)

## BR-QR-002

[BR-QR-002](../rules/qr.md#br-qr-002) QR pasporti · ERP asosiy · [Test](../coverage/qr.md#br-qr-002)

- **Ijrochi va qaytarish** Skan qilgan xodimning joriy guruhi tarixiy producer yoki o‘sha vaqtdagi materialni almashtirmaydi. Yetishmayotgan bog‘lanishni boshqa shu nomli xodim orqali to‘ldirish yo‘li yo‘q.
- **Takror va parallel amal** Qayta so‘rovdagi hozirgi batchlar yangi holatga o‘tgan bo‘lishi mumkin. Pasportning o‘zi bog‘lanishni yaratmaydi, eskirgan natija va to‘liq bo‘lmagan zanjir alohida belgilanadi.
- **V2 konteksti** [`AppRoutes.adminProgressQrScan`](../navigation.md#route-adminprogressqrscan)
- **V2 holati yoki taqdimot** [`ProgressQrPassportLine`:4](../../../../accord_mobile_v2/lib/src/features/production/logic/progress_qr/passport_builder.dart#L4)
- **So‘rov va qabul** [API-135](../http/part-06.md#api-135) `POST /v1/mobile/admin/production-maps/progress-qr/report`
- **ERP tekshiruvi** [`batch_lineage`:51](../../../src/core/production_map/wip/qr_lineage.rs#L51)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`DDL`:560](../../../migrations/postgres/0092_rezka_lineage_payload_cutover.sql#L560) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`DDL`:569](../../../migrations/postgres/0092_rezka_lineage_payload_cutover.sql#L569) |

**Boshqa murojaatlar** [BR-WIP-005](../rules/wip.md#br-wip-005) · [BR-QR-004](../rules/qr.md#br-qr-004) · [BR-HISTORY-004](../rules/history.md#br-history-004)

## BR-QR-003

[BR-QR-003](../rules/qr.md#br-qr-003) Rulon qiymatini tuzatish · ERP + V2 · [Test](../coverage/qr.md#br-qr-003)

- **Ijrochi va qaytarish** Tuzatuvchining ref i tekshiriladi. Telefon qayta berilganida aliasning amal oralig‘i batch yaratilgan vaqtga mos bo‘lishi kerak. Eski qiymatga qaytish ham joriy revisionli yangi tuzatish talab qiladi.
- **Takror va parallel amal** SQL satri revision, Waiting, kelib chiqish va egani bitta shartda tekshiradi. Keyin audit va mos ochiq sessiya yangilanadi. Eski versiya bilan ikkinchi tuzatish ustidan yozilmaydi.
- **V2 konteksti** [`AppRoutes.adminProgressQrScan`](../navigation.md#route-adminprogressqrscan) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-132](../http/part-06.md#api-132) `POST /v1/mobile/admin/production-maps/progress-qr/correct`
- **ERP tekshiruvi** [`correct_progress_batch`:124](../../../src/core/production_map/progress_session/service_progress_correction.rs#L124) · [`validate_progress_batch_correction_input`:187](../../../src/core/production_map/progress_session/service_progress_correction.rs#L187) · [`correct_recorded_rezka_frame`:40](../../../src/core/production_map/progress_session/service_progress_correction.rs#L40) · [`correct_progress_batch`:145](../../../src/core/production_map/progress_session/service_progress_correction.rs#L145)
- **Tranzaksiya belgilari** [`BEGIN`:205](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L205) · [`FOR UPDATE`:314](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L314) · [`COMMIT`:374](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L374)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:357](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L357) · [`UPDATE`:369](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L369) |
| [`mini_progress_batch_corrections`](../db/part-08.md#db-096) | [`DDL`:18](../../../migrations/postgres/0047_progress_batch_corrections.sql#L18) · [`INSERT`:331](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L331) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`UPDATE`:214](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L214) · [`SELECT`:312](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L312) |
| [`mini_worker_identity_aliases`](../db/part-14.md#db-173) | [`SELECT`:240](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L240) |

**Boshqa murojaatlar** [BR-ACCESS-002](../rules/access.md#br-access-002) · [BR-MACHINE-003](../rules/machine.md#br-machine-003) · [BR-QOLIP-014](../rules/qolip.md#br-qolip-014)

## BR-QR-004

[BR-QR-004](../rules/qr.md#br-qr-004) QR qayta chop etish · ERP asosiy · [Test](../coverage/qr.md#br-qr-004)

- **Ijrochi va qaytarish** Boshqa xodimga qayta chop vakolati berilishi natija muallifini o‘zgartirmaydi. Chiqqan qog‘oz nusxani raqamli tarix orqali bekor qilish mexanizmi tasdiqlanmadi.
- **Takror va parallel amal** Mijoz printer javobini ololmasa yangi urinishda nusxa soni noma’lum. Avvalgi batch va QR ni solishtirish fizik printer nechta yorliq chiqarganini tasdiqlamaydi.
- **V2 konteksti** [`AppRoutes.adminProgressQrScan`](../navigation.md#route-adminprogressqrscan) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`reprintWipQr`:5](../../../../accord_mobile_v2/lib/src/features/production/data/wip_qr_reprint.dart#L5)
- **So‘rov va qabul** [API-136](../http/part-06.md#api-136) `POST /v1/mobile/admin/production-maps/progress-qr/reprint`
- **ERP tekshiruvi** [`production_map_progress_qr_reprint`:1](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L1) · [`principal_can_reprint_progress_batch`:135](../../../src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs#L135)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:50](../../../src/db/postgres_production_map/order_query/helpers_parts/load_active_order_run_sessions_for_apparatus.rs#L50) |

**Boshqa murojaatlar** [BR-CUT-009](../rules/cut.md#br-cut-009) · [BR-SPLIT-006](../rules/split.md#br-split-006) · [BR-PADDON-006](../rules/paddon.md#br-paddon-006) · [BR-STOCK-015](../rules/stock.md#br-stock-015)

## BR-QR-005

[BR-QR-005](../rules/qr.md#br-qr-005) Skan uchun boshlang‘ich ma’lumot · ERP + V2 · [Test](../coverage/qr.md#br-qr-005)

- **Ijrochi va qaytarish** Keshga yig‘ilgan material va qolip ma’lumotlari ishni boshqa hisobga o‘tkazmaydi. Kerakli bo‘limni o‘qish vakolati foydalanuvchi bo‘yicha tekshiriladi.
- **Takror va parallel amal** Ikki urinish ham yangilanayotgan holatni barqaror o‘qiy olmasa muvaffaqiyatli tayyorgarlik deb olinmaydi. Keyingi Startda haqiqiy material va qolip yana tekshiriladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-110](../http/part-05.md#api-110) `GET /v1/mobile/admin/production-maps/order-scan-bootstrap`
- **ERP tekshiruvi** [`SECTION_BODY_LIMIT`:13](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L13) · [`production_map_order_scan_bootstrap`:48](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L48) · [`authorization_scope`:387](../../../src/http/handlers/admin/production_maps/order_scan_bootstrap.rs#L387) · [`production_map_queue_action`:171](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L171)
