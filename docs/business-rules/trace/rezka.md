# Rezka natijalari · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-rezka) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/rezka.md) · [Kirish va SQL](../trace/rezka.md) · [Sinovlar](../coverage/rezka.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-REZKA-001

[BR-REZKA-001](../rules/rezka.md#br-rezka-001) Rezka kartasini tiklash · ERP + V2 · [Test](../coverage/rezka.md#br-rezka-001)

- **Ijrochi va qaytarish** Kirish doirasi rol, ref, vakolatlar, apparat va tayinlovlardan hisoblanadi. Yangi ishchi o‘z huquqi bilan o‘qiydi. Kartani ochish ishni boshqa odamga o‘tkazmaydi va kadrlarni o‘chirmaydi.
- **Takror va parallel amal** O‘qish vaqtida o‘zga apparat ham umumiy rev ni o‘zgartira oladi. Shu order ma’lumoti va doira qayta solishtiriladi. Doira almashsa rezka_output_report_scope_changed, eski cycle bilan yozish [BR-REZKA-002](../rules/rezka.md#br-rezka-002) ga bog‘liq.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_confirmFreshRezkaFrame`:292](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_deviation.dart#L292)
- **So‘rov va qabul** [API-150](../http/part-07.md#api-150) `GET /v1/mobile/admin/production-maps/rezka-output-report`
- **ERP tekshiruvi** [`current_rezka_output_report`:27](../../../src/core/production_map/queue/rezka_output_report.rs#L27) · [`current_rezka_output_report`:82](../../../src/core/production_map/queue/rezka_output_report.rs#L82)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`DDL`:322](../../../migrations/postgres/0001_mini_erp_foundation.sql#L322) |

**Boshqa murojaatlar** [BR-RUN-005](../rules/run.md#br-run-005) · [BR-RUN-006](../rules/run.md#br-run-006) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MAP-002](../rules/map.md#br-map-002)

## BR-REZKA-002

[BR-REZKA-002](../rules/rezka.md#br-rezka-002) Kadr yozish · ERP + V2 · [Test](../coverage/rezka.md#br-rezka-002)

- **Ijrochi va qaytarish** Tayinlangan operatorning amaldagi ijro holati tekshiriladi. Oldin yozilgan slotni xodim almashib shu indeksga boshqa qiymat jo‘natish orqali tuzatib bo‘lmaydi. QR tuzatish alohida [BR-QR-003](../rules/qr.md#br-qr-003).
- **Takror va parallel amal** Bir xil cycle, indeks va bir xil input avvalgi slotga mos keladi. O‘zgargan qiymat RezkaOutputCycleConflict. Yakunda barcha saqlangan slotlar solishtiriladi. Ikki qurilmaning bir indeksga poygasi sinalmagan.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_reportRezkaFrameIssue`:350](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_frame_print.dart#L350)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`prepare`:45](../../../src/core/production_map/progress_session/rezka_output_report.rs#L45) · [`prepare`:64](../../../src/core/production_map/progress_session/rezka_output_report.rs#L64) · [`build_output_progress`:98](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L98) · [`build_output_progress`:387](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L387)
- **Tranzaksiya belgilari** [`FOR UPDATE`:150](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L150) · [`ON CONFLICT`:64](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L64)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:41](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L41) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`INSERT`:192](../../../src/db/postgres_production_map/progress/helpers.rs#L192) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:149](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L149) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:81](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L81) · [`UPDATE`:224](../../../src/db/postgres_production_map/lifecycle.rs#L224) |
| [`mini_progress_batch_lifecycle_totals`](../db/part-08.md#db-097) | [`SELECT`:218](../../../src/db/postgres_production_map/lifecycle.rs#L218) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`DDL`:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) · [`INSERT`:24](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L24) |

**Boshqa murojaatlar** [BR-REZKA-001](../rules/rezka.md#br-rezka-001) · [BR-SPLIT-007](../rules/split.md#br-split-007)

## BR-REZKA-003

[BR-REZKA-003](../rules/rezka.md#br-rezka-003) Og‘ish ogohlantirishi · V2 · [Test](../coverage/rezka.md#br-rezka-003)

- **Ijrochi va qaytarish** Ogohlantirish V2 da ayni formani ko‘rayotgan foydalanuvchiga hisoblanadi. Ijrochi, huquq yoki saqlangan kadr o‘zgarmaydi.
- **Takror va parallel amal** Bir xil kiritish bir xil foiz beradi. Boshqa tayanch kadr yoki joriy vazn tanlansa ko‘rsatkich yangidan hisoblanadi. Serverga alohida parallel yozuv yo‘q.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`rezkaOutputDeviationPercent`:5](../../../../accord_mobile_v2/lib/src/core/production/rezka_output_deviation.dart#L5) · [`check`:132](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/rezka/rezka_deviation.dart#L132)
- **Kirish** Mustaqil HTTP yo‘li ajratilmadi.
- **ERP tekshiruvi** [`rezka_reference_frame_index`:6](../../../src/core/production_map/progress_session/service_progress_correction.rs#L6)

## BR-REZKA-004

[BR-REZKA-004](../rules/rezka.md#br-rezka-004) Rezka chiqindisini yakunlash · ERP asosiy · [Test](../coverage/rezka.md#br-rezka-004)

- **Ijrochi va qaytarish** Ijrochi almashuvi bir uskunadagi ikki boshqa stage ni bitta hisobotga aylantirmaydi. Miqdorni tahrirlash va ishni qayta ochish alohida shartli amallar. [BR-QR-003](../rules/qr.md#br-qr-003) · [BR-CLOSE-002](../rules/close.md#br-close-002).
- **Takror va parallel amal** Cycle va avvalgi slotlar tekshiruvi [BR-REZKA-002](../rules/rezka.md#br-rezka-002) bilan birga ishlaydi. Yangi aylanishda oldingi issue bo‘yicha chiqindini qayta qo‘shish kerak degan xulosa kelib chiqmaydi. Parallel yakunlash amalda sinalmagan.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`validated_progress_metrics`:119](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L119) · [`validate_progress_metrics`:302](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L302) · [`rezka_progress_metrics_are_complete`:371](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L371) · [`build_output_progress`:143](../../../src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs#L143)
- **Tranzaksiya belgilari** [`ON CONFLICT`:216](../../../src/db/postgres_production_map/progress/helpers.rs#L216)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:201](../../../src/db/postgres_production_map/progress/helpers.rs#L201) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`DDL`:339](../../../migrations/postgres/0001_mini_erp_foundation.sql#L339) · [`INSERT`:192](../../../src/db/postgres_production_map/progress/helpers.rs#L192) |

**Boshqa murojaatlar** [BR-RUN-007](../rules/run.md#br-run-007) · [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-CALC-005](../rules/calc.md#br-calc-005)

## BR-REZKA-005

[BR-REZKA-005](../rules/rezka.md#br-rezka-005) Rezka astatka · ERP asosiy · [Test](../coverage/rezka.md#br-rezka-005)

- **Ijrochi va qaytarish** GET da ham so‘rovchi aniqlanadi. Boshqa role yoki ref bilan bir xil ID avvalgi ijrochining natijasini takrorlamaydi. POST hisobot saqlaydi, avvalgisini bekor qilmaydi.
- **Takror va parallel amal** Asosiy tekshiruvlardan so‘ng eski so‘rov joriy session va stage tekshiruvidan oldin taniladi. PG order va apparatni hamda role, ref, request_id kalitini qulflaydi. Yangi ID yangi davr hisobiga ta’sir qiladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-148](../http/part-07.md#api-148) `GET /v1/mobile/admin/production-maps/rezka-astatka` · [API-149](../http/part-07.md#api-149) `POST /v1/mobile/admin/production-maps/rezka-astatka`
- **ERP tekshiruvi** [`record_rezka_astatka`:149](../../../src/core/production_map/astatka/service.rs#L149) · [`record_rezka_astatka`:176](../../../src/core/production_map/astatka/service.rs#L176) · [`record_rezka_astatka`:202](../../../src/core/production_map/astatka/service.rs#L202) · [`record_rezka_astatka`:219](../../../src/core/production_map/astatka/service.rs#L219)
- **Tranzaksiya belgilari** [`ON CONFLICT`:275](../../../src/db/postgres_production_map/astatka/helpers.rs#L275) · [`BEGIN`:272](../../../src/db/postgres_production_map/stage_execution.rs#L272) · [`PG_ADVISORY_XACT_LOCK`:281](../../../src/db/postgres_production_map/stage_execution.rs#L281) · [`COMMIT`:320](../../../src/db/postgres_production_map/stage_execution.rs#L320)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_waste_bin_entries`](../db/part-13.md#db-166) | [`INSERT`:92](../../../src/db/postgres_waste_bins/entries.rs#L92) · [`UPDATE`:128](../../../src/db/postgres_waste_bins/entries.rs#L128) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:19](../../../src/db/postgres_production_map/stage_execution.rs#L19) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:161](../../../src/db/postgres_production_map/stage_execution.rs#L161) |
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:272](../../../src/db/postgres_production_map/astatka/helpers.rs#L272) |
| [`mini_rezka_astatka_operations`](../db/part-12.md#db-144) | [`SELECT`:290](../../../src/db/postgres_production_map/stage_execution.rs#L290) · [`INSERT`:313](../../../src/db/postgres_production_map/stage_execution.rs#L313) |
| [`mini_rezka_astatka_reports`](../db/part-12.md#db-145) | [`INSERT`:252](../../../src/db/postgres_production_map/astatka/helpers.rs#L252) |

**Boshqa murojaatlar** [BR-REZKA-004](../rules/rezka.md#br-rezka-004)

## BR-REZKA-006

[BR-REZKA-006](../rules/rezka.md#br-rezka-006) Astatka takrorini solishtirish · ERP + V2 · [Test](../coverage/rezka.md#br-rezka-006)

- **Ijrochi va qaytarish** TestMode da eski reportId bo‘yicha javobni boshqa ijrochi yoki boshqa payload bilan ham qayta olish imkonini ERP ruxsati deb talqin qilmang. Qaytarish buyrug‘i yo‘q.
- **Takror va parallel amal** Javob yo‘qolsa dastlabki so‘rovdagi barcha maydonlar muhim. Masalan, oraliq bosqichda hisob uchun teng bo‘lgan null va 0 ham request_json da farqlanadi. Parallel yozuv uchun [BR-REZKA-005](../rules/rezka.md#br-rezka-005).
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-149](../http/part-07.md#api-149) `POST /v1/mobile/admin/production-maps/rezka-astatka`
- **ERP tekshiruvi** [`record_rezka_astatka`:166](../../../src/core/production_map/astatka/service.rs#L166)
- **Tranzaksiya belgilari** [`BEGIN`:272](../../../src/db/postgres_production_map/stage_execution.rs#L272) · [`PG_ADVISORY_XACT_LOCK`:281](../../../src/db/postgres_production_map/stage_execution.rs#L281) · [`COMMIT`:320](../../../src/db/postgres_production_map/stage_execution.rs#L320)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_rezka_astatka_operations`](../db/part-12.md#db-144) | [`SELECT`:290](../../../src/db/postgres_production_map/stage_execution.rs#L290) · [`INSERT`:313](../../../src/db/postgres_production_map/stage_execution.rs#L313) |
