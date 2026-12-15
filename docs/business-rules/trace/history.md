# Tarix va jurnallar · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-history) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/history.md) · [Kirish va SQL](../trace/history.md) · [Sinovlar](../coverage/history.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-HISTORY-001

[BR-HISTORY-001](../rules/history.md#br-history-001) Kunlik ish tarixi · ERP asosiy · [Test](../coverage/history.md#br-history-001)

- **Ijrochi va qaytarish** Shaxsiy tarixda worker_ref so‘rovdan olinmaydi. Jamoa uchun biriktirilgan producer apparatlari bo‘sh bo‘lsa erkin ko‘rish ochilmaydi. Tarixni o‘qish rulonni qaytarmaydi.
- **Takror va parallel amal** Har sahifada limitdan ortiq natija bo‘lsa keyingi kursor beriladi. Yangi partiya yoki tuzatish kelsa sahifalar o‘zgarmas surat ekani kafolatlanmagan. Kun ustma-ust tushsa ikki kunning har birida ko‘rinish mumkin.
- **V2 konteksti** [`AppRoutes.apparatusDailyWork`](../navigation.md#route-apparatusdailywork)
- **So‘rov va qabul** [API-133](../http/part-06.md#api-133) `GET /v1/mobile/admin/production-maps/progress-qr/history`
- **ERP tekshiruvi** [`wip_progress_batches`:398](../../../src/core/production_map/progress_session/runs.rs#L398)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`DDL`:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) · [`SELECT`:87](../../../src/db/postgres_production_map/wip/query_helpers.rs#L87) |
| [`mini_worker_identity_aliases`](../db/part-14.md#db-173) | [`SELECT`:99](../../../src/db/postgres_production_map/wip/query_helpers.rs#L99) |

**Boshqa murojaatlar** [BR-ACCESS-010](../rules/access.md#br-access-010) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-CLOSE-006](../rules/close.md#br-close-006) · [BR-MAP-012](../rules/map.md#br-map-012) · [BR-QR-002](../rules/qr.md#br-qr-002)

## BR-HISTORY-002

[BR-HISTORY-002](../rules/history.md#br-history-002) Output statistikasi · ERP alohida · [Test](../coverage/history.md#br-history-002)

- **Ijrochi va qaytarish** Natija apparat bo‘yicha jamlanadi. Keyin olgan ishchiga barcha mahsulotni qayta yozmaydi. Correction o‘z yo‘li bilan kiradi. [BR-QR-003](../rules/qr.md#br-qr-003).
- **Takror va parallel amal** Takror so‘rovda yangi correction yoki keyin tugagan ish jami qiymatni o‘zgartirishi mumkin. Bitta batchning bir necha tarixiy yozuvi qayta hisobga olinmasligi SQL ga bog‘liq.
- **So‘rov va qabul** [API-112](../http/part-05.md#api-112) `GET /v1/mobile/admin/production-maps/output-stats`
- **V2 yo‘li tasdiqlanmagan** [API-112](../http/part-05.md#api-112)
- **ERP tekshiruvi** [`try_from`:74](../../../src/core/production_map/output_stats.rs#L74) · [`boundaries`:125](../../../src/core/production_map/output_stats.rs#L125)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_progress_batch_corrections`](../db/part-08.md#db-096) | [`SELECT`:28](../../../src/db/postgres_production_map/output_stats.sql#L28) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:8](../../../src/db/postgres_production_map/output_stats.sql#L8) |

**Boshqa murojaatlar** [BR-CLOSE-007](../rules/close.md#br-close-007) · [BR-QR-003](../rules/qr.md#br-qr-003) · [BR-REZKA-005](../rules/rezka.md#br-rezka-005) · [BR-TRAIN-006](../rules/train.md#br-train-006)

## BR-HISTORY-003

[BR-HISTORY-003](../rules/history.md#br-history-003) Bosqich ishtirokchilari · ERP asosiy · [Test](../coverage/history.md#br-history-003)

- **Ijrochi va qaytarish** Adminning boshqasi uchun Complete ni tasdiqlashi uni avtomatik operatorga aylantirmaydi. Handoff boshlagan shaxsni o‘chirmaydi. Ishtirokchini tahrirlash bu o‘qishga kirmaydi.
- **Takror va parallel amal** Takror loglar bir kalit bo‘yicha yig‘iladi. Yangi Resume yoki Pause joriy working, paused, stopped yoki participated holatini va tartibni o‘zgartirishi mumkin. Sessiya va log bir vaqtda mutlaq mos tushishi sinalmagan.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-159](../http/part-07.md#api-159) `GET /v1/mobile/admin/production-maps/stage-participants`
- **ERP tekshiruvi** [`stage_participants`:22](../../../src/core/production_map/participants.rs#L22) · [`principal_has_admin_workspace_access`:92](../../../src/core/admin/service/roles.rs#L92) · [`project_participants`:83](../../../src/core/production_map/participants.rs#L83) · [`project_participants`:114](../../../src/core/production_map/participants.rs#L114)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`DDL`:322](../../../migrations/postgres/0001_mini_erp_foundation.sql#L322) · [`SELECT`:445](../../../src/db/postgres_production_map/order_query/helpers.rs#L445) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:130](../../../src/db/postgres_production_map/order_query/helpers.rs#L130) |

**Boshqa murojaatlar** [BR-MACHINE-006](../rules/machine.md#br-machine-006)

## BR-HISTORY-004

[BR-HISTORY-004](../rules/history.md#br-history-004) Jarayon auditi · ERP asosiy · [Test](../coverage/history.md#br-history-004)

- **Ijrochi va qaytarish** Ko‘rish huquqi topilgan nomuvofiqlikni tuzatish, qayta ochish yoki QR ni almashtirish vakolatini bermaydi. [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-QR-003](../rules/qr.md#br-qr-003).
- **Takror va parallel amal** Audit davomida boshqa ijrochi navbat yoki rulonni yangilashi mumkin. Bir necha turdagi o‘qish yig‘ilgan. Bir xil xato qayta chiqishi yangi hodisa yaratilganini anglatmaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-071](../http/part-03.md#api-071) `GET /v1/mobile/admin/production-maps/audit` · [API-080](../http/part-04.md#api-080) `GET /v1/mobile/admin/production-maps/closed-orders`
- **ERP tekshiruvi** [`audit_production_workflow`:10](../../../src/core/production_map/service_audit.rs#L10) · [`audit_duplicate_qr_groups`:20](../../../src/core/production_map/audit_qr.rs#L20) · [`workflow_audit_with_qr_cache`:44](../../../src/core/production_map/service_audit.rs#L44) · [`workflow_audit_with_qr_cache`:89](../../../src/core/production_map/service_audit.rs#L89)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:64](../../../src/db/postgres_production_map/transfer/helpers.rs#L64) |
| [`mini_apparatus_order_transfers`](../db/part-01.md#db-008) | [`SELECT`:59](../../../src/db/postgres_production_map/transfer/helpers.rs#L59) |
| [`mini_order_document_numbers`](../db/part-04.md#db-051) | [`SELECT`:467](../../../src/db/postgres_mini_order.rs#L467) |
| [`mini_order_freeze_chat_outbox`](../db/part-04.md#db-052) | [`SELECT`:324](../../../src/db/postgres_production_map/order_control/helpers.rs#L324) |
| [`mini_order_freeze_requests`](../db/part-05.md#db-053) | [`SELECT`:323](../../../src/db/postgres_production_map/order_control/helpers.rs#L323) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:473](../../../src/db/postgres_production_map/order_query/helpers.rs#L473) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:19](../../../src/db/postgres_production_map/catalog/catalog.rs#L19) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:275](../../../src/db/postgres_production_map/order_query/helpers_parts/load_active_order_run_sessions_for_apparatus.rs#L275) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`SELECT`:384](../../../src/db/postgres_production_map/catalog/catalog.rs#L384) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:508](../../../src/db/postgres_production_map/catalog/catalog.rs#L508) |

**Boshqa murojaatlar** [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-SYNC-010](../rules/sync.md#br-sync-010)

## BR-HISTORY-005

[BR-HISTORY-005](../rules/history.md#br-history-005) Tayyorlov jurnalini guruhlash · ERP asosiy · [Test](../coverage/history.md#br-history-005)

- **Ijrochi va qaytarish** Masterga tegishlilik order orqali taxmin qilinmaydi. Boshqa masterga o‘tish yoki qayta hisobga kirishda egasi va V2 doirasi yangidan tekshiriladi. Bu o‘qish batchni arxivdan tiklamaydi.
- **Takror va parallel amal** Bir xil batchning joriy va arxiv nusxasi bitta natijaga keltiriladi. Turli sahifalarda offset ishlatiladi. Parallel arxivlash yoki yangi receipt kelganda sahifa chegarasi o‘zgarishi mumkin.
- **V2 konteksti** [`AppRoutes.preparationProduction`](../navigation.md#route-preparationproduction)
- **So‘rov va qabul** [API-310](../http/part-13.md#api-310) `GET /v1/mobile/preparation/production/orders` · [API-305](../http/part-13.md#api-305) `GET /v1/mobile/preparation/production/batches` · [API-313](../http/part-14.md#api-313) `GET /v1/mobile/preparation/production/rolls` · [API-308](../http/part-13.md#api-308) `GET /v1/mobile/preparation/production/order` · [API-304](../http/part-13.md#api-304) `GET /v1/mobile/preparation/production/batch`
- **ERP tekshiruvi** [`authorize`:55](../../../src/http/handlers/preparation.rs#L55) · [`validate`:24](../../../src/http/handlers/preparation/production_journal.rs#L24)
- **Tranzaksiya belgilari** [`BEGIN`:131](../../../src/db/postgres_preparation/production_journal.rs#L131) · [`COMMIT`:169](../../../src/db/postgres_preparation/production_journal.rs#L169)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:39](../../../src/db/postgres_preparation/production_journal.sql#L39) |
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:142](../../../src/db/postgres_preparation/production_journal.sql#L142) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`SELECT`:85](../../../src/db/postgres_preparation/production_journal.sql#L85) |
| [`mini_preparation_production_order_notes`](../db/part-07.md#db-083) | [`SELECT`:138](../../../src/db/postgres_preparation/production_journal.rs#L138) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:141](../../../src/db/postgres_preparation/production_journal.sql#L141) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:44](../../../src/db/postgres_preparation/production_journal.sql#L44) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:96](../../../src/db/postgres_preparation/production_journal.sql#L96) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:95](../../../src/db/postgres_preparation/production_journal.sql#L95) |
| [`mini_rps_batch_history`](../db/part-12.md#db-146) | [`SELECT`:6](../../../src/db/postgres_preparation/production_journal.sql#L6) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`SELECT`:3](../../../src/db/postgres_preparation/production_journal.sql#L3) |

**Boshqa murojaatlar** [BR-PREP-016](../rules/prep.md#br-prep-016) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-SPLIT-005](../rules/split.md#br-split-005) · [BR-PADDON-013](../rules/paddon.md#br-paddon-013) · [BR-SYNC-009](../rules/sync.md#br-sync-009)

## BR-HISTORY-006

[BR-HISTORY-006](../rules/history.md#br-history-006) Tarixiy netto · ERP asosiy · [Test](../coverage/history.md#br-history-006)

- **Ijrochi va qaytarish** Manba ustuvorligi faol retsept egasiga qarab almashmaydi. Receiptga ruxsat tashqi tanlovdan keladi. Tarixiy qiymatni o‘qish stok miqdorini qayta hisoblab yozmaydi.
- **Takror va parallel amal** Mavjud ma’lumotda eng erta sana va event_id bilan tanlov takrorlanadi. Eskiroq vaqt bilan import yoki correction alohida tekshirilishi kerak. Faqat barcode bo‘yicha topilgan hodisa egasini alohida isbotlamaydi.
- **V2 konteksti** [`AppRoutes.preparationProduction`](../navigation.md#route-preparationproduction)
- **So‘rov va qabul** [API-304](../http/part-13.md#api-304) `GET /v1/mobile/preparation/production/batch` · [API-313](../http/part-14.md#api-313) `GET /v1/mobile/preparation/production/rolls` · [API-308](../http/part-13.md#api-308) `GET /v1/mobile/preparation/production/order`

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:39](../../../src/db/postgres_preparation/production_journal.sql#L39) |
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:142](../../../src/db/postgres_preparation/production_journal.sql#L142) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`SELECT`:85](../../../src/db/postgres_preparation/production_journal.sql#L85) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:141](../../../src/db/postgres_preparation/production_journal.sql#L141) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:44](../../../src/db/postgres_preparation/production_journal.sql#L44) |
| [`mini_raw_material_paddon_units`](../db/part-11.md#db-136) | [`SELECT`:34](../../../src/db/postgres_preparation/production_journal.rs#L34) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:96](../../../src/db/postgres_preparation/production_journal.sql#L96) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:95](../../../src/db/postgres_preparation/production_journal.sql#L95) |
| [`mini_rps_batch_history`](../db/part-12.md#db-146) | [`SELECT`:6](../../../src/db/postgres_preparation/production_journal.sql#L6) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`SELECT`:3](../../../src/db/postgres_preparation/production_journal.sql#L3) |

**Boshqa murojaatlar** [BR-FORMULA-008](../rules/formula.md#br-formula-008) · [BR-BATCH-004](../rules/batch.md#br-batch-004) · [BR-STOCK-013](../rules/stock.md#br-stock-013)

## BR-HISTORY-007

[BR-HISTORY-007](../rules/history.md#br-history-007) Jurnal izohlarini yozish · ERP asosiy · [Test](../coverage/history.md#br-history-007)

- **Ijrochi va qaytarish** Bir orderni ikki master ko‘rsa order izohining kaliti umumiy. Batch va rulon izohi egaga bog‘liq. Inventardan o‘zgartirishda receipt egasining qulfi olinadi. Oldingi matnni tiklash ham yangi revision.
- **Takror va parallel amal** Order uchun qulf va revision, batch yoki rulonlarda master bo‘yicha qulf hamda nishonlar revisioni tekshiriladi. Bir xil eski versiyani takror yuborish yangi yozuvga teng emas. Bir nishon mos kelmasa to‘plam tasdiqlanmaydi.
- **V2 konteksti** [`AppRoutes.preparationProduction`](../navigation.md#route-preparationproduction)
- **So‘rov va qabul** [API-309](../http/part-13.md#api-309) `PATCH /v1/mobile/preparation/production/order/note` · [API-306](../http/part-13.md#api-306) `PATCH /v1/mobile/preparation/production/notes` · [API-395](../http/part-17.md#api-395) `PATCH /v1/mobile/raw-material-paddons/roll-notes`
- **V2 yo‘li tasdiqlanmagan** [API-309](../http/part-13.md#api-309)
- **ERP tekshiruvi** [`update_production_note`:139](../../../src/http/handlers/preparation/production_journal.rs#L139)
- **Tranzaksiya belgilari** [`BEGIN`:20](../../../src/db/postgres_preparation/production_notes.rs#L20) · [`PG_ADVISORY_XACT_LOCK`:22](../../../src/db/postgres_preparation/production_notes.rs#L22) · [`FOR UPDATE`:36](../../../src/db/postgres_preparation/production_notes.rs#L36) · [`ON CONFLICT`:50](../../../src/db/postgres_preparation/production_notes.rs#L50) · [`COMMIT`:57](../../../src/db/postgres_preparation/production_notes.rs#L57) · [`FOR SHARE`:69](../../../src/db/postgres_preparation/output_notes.rs#L69)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:66](../../../src/db/postgres_preparation/output_notes.rs#L66) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:152](../../../src/db/postgres_preparation/output_notes.rs#L152) |
| [`mini_preparation_output_notes`](../db/part-07.md#db-082) | [`SELECT`:77](../../../src/db/postgres_preparation/output_notes.rs#L77) · [`INSERT`:103](../../../src/db/postgres_preparation/output_notes.rs#L103) · [`DDL`:1](../../../migrations/postgres/0203_preparation_output_note_audience.sql#L1) |
| [`mini_preparation_production_order_notes`](../db/part-07.md#db-083) | [`SELECT`:36](../../../src/db/postgres_preparation/production_notes.rs#L36) · [`INSERT`:47](../../../src/db/postgres_preparation/production_notes.rs#L47) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:149](../../../src/db/postgres_preparation/output_notes.rs#L149) |
| [`mini_rps_batch_history`](../db/part-12.md#db-146) | [`SELECT`:55](../../../src/db/postgres_preparation/output_notes.rs#L55) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`SELECT`:52](../../../src/db/postgres_preparation/output_notes.rs#L52) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:158](../../../src/db/postgres_preparation/output_notes.rs#L158) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:153](../../../src/db/postgres_preparation/output_notes.rs#L153) |

**Boshqa murojaatlar** [BR-STOCK-001](../rules/stock.md#br-stock-001)

## BR-HISTORY-008

[BR-HISTORY-008](../rules/history.md#br-history-008) Skan izohini ko‘rsatish · ERP asosiy · [Test](../coverage/history.md#br-history-008)

- **Ijrochi va qaytarish** Ko‘ruvchi toifasi xodim va tayinlovdan keladi. Bir xil barkod bilan boshqa xodim bo‘sh izoh olishi mumkin. Skan qilish audience, revision yoki egani qayta yozmaydi.
- **Takror va parallel amal** Tekshiruvdan keyin izoh yoki tayinlov yangilansa yangi so‘rov natijasi o‘zgaradi. V2 joriy barkod yoki doiraga mos kelmagan kech javobni tekshiradi. Bo‘sh natija izoh o‘chganini isbotlamaydi.
- **V2 konteksti** [`AppRoutes.adminProgressQrScan`](../navigation.md#route-adminprogressqrscan) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-307](../http/part-13.md#api-307) `GET /v1/mobile/preparation/production/notes/scan`
- **ERP tekshiruvi** [`scanned_roll_notes`:157](../../../src/http/handlers/preparation/production_journal.rs#L157) · [`scanned_roll_notes`:193](../../../src/http/handlers/preparation/production_journal.rs#L193) · [`roll_scan_capabilities`:228](../../../src/http/handlers/preparation/production_journal.rs#L228)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_output_notes`](../db/part-07.md#db-082) | [`SELECT`:262](../../../src/db/postgres_preparation/output_notes.rs#L262) |

## BR-HISTORY-009

[BR-HISTORY-009](../rules/history.md#br-history-009) Bosma astatka · ERP asosiy · [Test](../coverage/history.md#br-history-009)

- **Ijrochi va qaytarish** Hisobot egasi qaytayotgan bo‘yoqdagi shaxsdan olinadi. Boshqa operator ayni apparatga ega bo‘lsa ham bir xil request_id uchun boshqa kalit oladi. Reclose va metrikalar [BR-CLOSE-004](../rules/close.md#br-close-004) bilan bog‘liq.
- **Takror va parallel amal** Guard ichida shu report_id ning chiqindi, metr, kg, bobina, tavsif, bo‘yoq ro‘yxati va rasmi solishtiriladi. PG order, apparat va boshqaruvni qulflaydi, oxirgi sessiyani solishtiradi. Kalitsiz takror yangi interval yozishi mumkin.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-073](../http/part-04.md#api-073) `POST /v1/mobile/admin/production-maps/bosma-astatka`
- **ERP tekshiruvi** [`record_bosma_astatka`:27](../../../src/core/production_map/astatka/bosma.rs#L27) · [`record_bosma_astatka`:57](../../../src/core/production_map/astatka/bosma.rs#L57) · [`record_bosma_astatka`:54](../../../src/core/production_map/astatka/bosma.rs#L54) · [`record_bosma_astatka`:104](../../../src/core/production_map/astatka/bosma.rs#L104)
- **Tranzaksiya belgilari** [`FOR UPDATE`:161](../../../src/db/postgres_production_map/stage_execution.rs#L161) · [`BEGIN`:142](../../../src/db/postgres_production_map/stage_execution.rs#L142) · [`Order va apparat qulfi`:145](../../../src/db/postgres_production_map/stage_execution.rs#L145) · [`COMMIT`:148](../../../src/db/postgres_production_map/stage_execution.rs#L148)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_bosma_astatka_reports`](../db/part-02.md#db-014) | [`INSERT`:186](../../../src/db/postgres_production_map/stage_execution.rs#L186) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:161](../../../src/db/postgres_production_map/stage_execution.rs#L161) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) · [`SELECT`:19](../../../src/db/postgres_production_map/stage_execution.rs#L19) |
| [`mini_waste_bin_entries`](../db/part-13.md#db-166) | [`INSERT`:92](../../../src/db/postgres_waste_bins/entries.rs#L92) · [`UPDATE`:128](../../../src/db/postgres_waste_bins/entries.rs#L128) |

## BR-HISTORY-010

[BR-HISTORY-010](../rules/history.md#br-history-010) Laminatsiya bo‘yicha oddiy astatka · ERP asosiy · [Test](../coverage/history.md#br-history-010)

- **Ijrochi va qaytarish** Ayni apparatda boshqa vakolatli xodimning roli, ref va nomi yangi hisobotga yoziladi. Oldingi davr chegarasi xodim bo‘yicha ajralmaydi. Bu o‘qish yoki topshirish oldingi hisobotni o‘chirmaydi.
- **Takror va parallel amal** Jarayon ichidagi guard va PG qulfidan keyin sessiya tekshiriladi. Qayta yuborishda alohida yangi ID va keyingi interval olinishi mumkin. Teng vaqt chegarasi mumkin. Smena uchun [BR-HISTORY-011](../rules/history.md#br-history-011) boshqa qoida.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-088](../http/part-04.md#api-088) `GET /v1/mobile/admin/production-maps/laminatsiya-astatka` · [API-089](../http/part-04.md#api-089) `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`
- **ERP tekshiruvi** [`record_laminatsiya_astatka`:11](../../../src/core/production_map/astatka/service.rs#L11) · [`record_laminatsiya_astatka`:65](../../../src/core/production_map/astatka/service.rs#L65) · [`record_laminatsiya_astatka`:94](../../../src/core/production_map/astatka/service.rs#L94)
- **Tranzaksiya belgilari** [`ON CONFLICT`:141](../../../src/db/postgres_production_map/astatka/helpers.rs#L141) · [`FOR UPDATE`:161](../../../src/db/postgres_production_map/stage_execution.rs#L161) · [`BEGIN`:142](../../../src/db/postgres_production_map/stage_execution.rs#L142) · [`Order va apparat qulfi`:145](../../../src/db/postgres_production_map/stage_execution.rs#L145) · [`COMMIT`:148](../../../src/db/postgres_production_map/stage_execution.rs#L148)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:138](../../../src/db/postgres_production_map/astatka/helpers.rs#L138) |
| [`mini_laminatsiya_astatka_reports`](../db/part-04.md#db-042) | [`INSERT`:119](../../../src/db/postgres_production_map/astatka/helpers.rs#L119) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:161](../../../src/db/postgres_production_map/stage_execution.rs#L161) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) · [`SELECT`:19](../../../src/db/postgres_production_map/stage_execution.rs#L19) |
| [`mini_waste_bin_entries`](../db/part-13.md#db-166) | [`INSERT`:92](../../../src/db/postgres_waste_bins/entries.rs#L92) · [`UPDATE`:128](../../../src/db/postgres_waste_bins/entries.rs#L128) |

## BR-HISTORY-011

[BR-HISTORY-011](../rules/history.md#br-history-011) Laminatsiya smenasini topshirish · ERP asosiy · [Test](../coverage/history.md#br-history-011)

- **Ijrochi va qaytarish** Active yoki Complete yo‘lida session.worker_ref mos bo‘lishi kerak. Boshqa holatdagi Pause hisobotida ayni queue_write egalik sharti ishlamaydi. Manba, scope va sessiya talablari qoladi. Qayta chop yangi topshirish emas.
- **Takror va parallel amal** Takrorni aniqlash session va manbani qayta o‘qishdan oldin. Ref va request_id kalitida rol yo‘q. DB order, uskuna, so‘rov va manbalarni qulflaydi. Boshqa JSON rad. Chop yoki javob yo‘qolsa saqlangan natija muhim.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-088](../http/part-04.md#api-088) `GET /v1/mobile/admin/production-maps/laminatsiya-astatka` · [API-089](../http/part-04.md#api-089) `POST /v1/mobile/admin/production-maps/laminatsiya-astatka`
- **ERP tekshiruvi** [`record_laminatsiya_astatka_shift`:147](../../../src/core/production_map/astatka/lamination_shift.rs#L147) · [`record_laminatsiya_astatka_shift`:248](../../../src/core/production_map/astatka/lamination_shift.rs#L248) · [`record_laminatsiya_astatka_shift`:295](../../../src/core/production_map/astatka/lamination_shift.rs#L295) · [`record_laminatsiya_astatka_shift`:327](../../../src/core/production_map/astatka/lamination_shift.rs#L327)
- **Tranzaksiya belgilari** [`BEGIN`:75](../../../src/db/postgres_production_map/lamination_astatka.rs#L75) · [`PG_ADVISORY_XACT_LOCK`:77](../../../src/db/postgres_production_map/lamination_astatka.rs#L77) · [`FOR UPDATE`:108](../../../src/db/postgres_production_map/lamination_astatka.rs#L108) · [`FOR SHARE`:176](../../../src/db/postgres_production_map/lamination_astatka.rs#L176) · [`COMMIT`:368](../../../src/db/postgres_production_map/lamination_astatka.rs#L368)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:176](../../../src/db/postgres_production_map/lamination_astatka.rs#L176) |
| [`mini_lamination_astatka_operations`](../db/part-04.md#db-040) | [`SELECT`:83](../../../src/db/postgres_production_map/lamination_astatka.rs#L83) · [`INSERT`:361](../../../src/db/postgres_production_map/lamination_astatka.rs#L361) |
| [`mini_laminatsiya_astatka_reports`](../db/part-04.md#db-042) | [`INSERT`:119](../../../src/db/postgres_production_map/astatka/helpers.rs#L119) |
| [`mini_layer_remainder_operations`](../db/part-04.md#db-043) | [`INSERT`:372](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L372) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:98](../../../src/db/postgres_production_map/lamination_astatka.rs#L98) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:108](../../../src/db/postgres_production_map/lamination_astatka.rs#L108) · [`INSERT`:128](../../../src/db/postgres_production_map/progress/helpers.rs#L128) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`INSERT`:24](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L24) |
| [`mini_waste_bin_entries`](../db/part-13.md#db-166) | [`INSERT`:92](../../../src/db/postgres_waste_bins/entries.rs#L92) · [`UPDATE`:128](../../../src/db/postgres_waste_bins/entries.rs#L128) |

**Boshqa murojaatlar** [BR-MACHINE-005](../rules/machine.md#br-machine-005)

## BR-HISTORY-012

[BR-HISTORY-012](../rules/history.md#br-history-012) Bajarilgan ishlar va yopilgan orderlarni o‘qish · ERP asosiy · [Test](../coverage/history.md#br-history-012)

- **Ijrochi va qaytarish** Bir apparatdagi ishni tugatgan operator bilan butun buyurtmani boshqargan shaxs boshqa bo‘lishi mumkin. O‘qish orqali order qayta ochilmaydi. [BR-CLOSE-002](../rules/close.md#br-close-002).
- **Takror va parallel amal** Keyinroq reactivation, freeze yoki Complete yozilsa shu ochilishdagi oxirgi hodisa o‘zgaradi. Qayta so‘rov joriy kesimni beradi. Hujjat raqami o‘qilishi mustaqil tahrir yoki yangi raqam yaratmaydi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders) · [`AppRoutes.apparatusDailyWork`](../navigation.md#route-apparatusdailywork)
- **So‘rov va qabul** [API-081](../http/part-04.md#api-081) `GET /v1/mobile/admin/production-maps/completed-orders` · [API-080](../http/part-04.md#api-080) `GET /v1/mobile/admin/production-maps/closed-orders` · [API-079](../http/part-04.md#api-079) `GET /v1/mobile/admin/production-maps/closed-order` · [API-111](../http/part-05.md#api-111) `GET /v1/mobile/admin/production-maps/order-summary`
- **ERP tekshiruvi** [`closed_order_detail`:42](../../../src/core/production_map/catalog/service_parts/next_order_number.rs#L42)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_document_numbers`](../db/part-04.md#db-051) | [`SELECT`:467](../../../src/db/postgres_mini_order.rs#L467) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:66](../../../src/db/postgres_production_map/order_query/helpers.rs#L66) |

**Boshqa murojaatlar** [BR-WIP-005](../rules/wip.md#br-wip-005) · [BR-SYNC-002](../rules/sync.md#br-sync-002)

## BR-HISTORY-013

[BR-HISTORY-013](../rules/history.md#br-history-013) Buyurtma fotosini olish · ERP asosiy · [Test](../coverage/history.md#br-history-013)

- **Ijrochi va qaytarish** Apparatga umumiy ruxsat, masterga order doirasi va andoza egasi uch xil tekshiruv. Faqat GET orqali rasmni yechish yoki almashtirish mumkin emas.
- **Takror va parallel amal** Takror rasm yoki kichik nusxa keshdan kelishi mumkin. Parallel yangilashda eski ID va yangi fayl mosligi qayta tekshirilishi kerak. Faqat global ID bilan olishda boshqa egaga doir natija amalda sinalmagan.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **So‘rov va qabul** [API-108](../http/part-05.md#api-108) `GET /v1/mobile/admin/production-maps/order-image/view`
- **ERP tekshiruvi** [`get`:66](../../../src/core/order_image_cache.rs#L66)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_quick_order_images`](../db/part-10.md#db-128) | [`SELECT`:283](../../../src/db/postgres_calculate_order.rs#L283) |
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`SELECT`:80](../../../src/db/postgres_calculate_order.rs#L80) |

**Boshqa murojaatlar** [BR-PLAN-004](../rules/plan.md#br-plan-004) · [BR-CATALOG-008](../rules/catalog.md#br-catalog-008)
