# WIP va kelib chiqish · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-wip) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/wip.md) · [Kirish va SQL](../trace/wip.md) · [Sinovlar](../coverage/wip.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-WIP-001

[BR-WIP-001](../rules/wip.md#br-wip-001) WIP yo‘lini aniqlash · ERP asosiy · [Test](../coverage/wip.md#br-wip-001)

- **Ijrochi va qaytarish** Rulonni yaratgan va band qilayotgan shaxslar farq qilishi mumkin. Yangi ishchining uskuna tayinlovi mavjud consumer va manba bog‘lanishini o‘zgartirmaydi. Ajratish [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) da.
- **Takror va parallel amal** QR bo‘yicha topilgan batch ham ID bilan kelgan batch bilan bir xil resurs sifatida qulflanadi. Bir xil rulonning ikki apparatda band bo‘lishiga qarshi tekshiruv va ikki mustaqil rulonning parallel ishlashi farqlanadi.
- **V2 konteksti** [`AppRoutes.adminProgressQrScan`](../navigation.md#route-adminprogressqrscan) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action` · [API-134](../http/part-06.md#api-134) `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · [API-069](../http/part-03.md#api-069) `PUT /v1/mobile/admin/production-maps`
- **ERP tekshiruvi** [`resolve_wip_input_route_projected`:80](../../../src/core/production_map/wip_route.rs#L80) · [`resolve_wip_input_route_projected`:192](../../../src/core/production_map/wip_route.rs#L192) · [`resolve_wip_input_route_projected`:245](../../../src/core/production_map/wip_route.rs#L245) · [`validate_map_wip_routes`:304](../../../src/core/production_map/wip_route.rs#L304)
- **Tranzaksiya belgilari** [`FOR UPDATE`:21](../../../src/db/postgres_production_map/stage_execution_parts/validate_wip_route_claim_tx.rs#L21)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_layer_remainder_operations`](../db/part-04.md#db-043) | [`SELECT`:49](../../../src/db/postgres_production_map/stage_execution.rs#L49) |
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`SELECT`:72](../../../src/db/postgres_production_map/stage_execution.rs#L72) |
| [`mini_opening_wip_intakes`](../db/part-04.md#db-048) | [`SELECT`:72](../../../src/db/postgres_production_map/stage_execution.rs#L72) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:18](../../../src/db/postgres_production_map/stage_execution_parts/validate_wip_route_claim_tx.rs#L18) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:116](../../../src/db/postgres_production_map/stage_execution_parts/validate_wip_route_claim_tx.rs#L116) |
| [`mini_progress_batch_work_inputs`](../db/part-08.md#db-098) | [`SELECT`:45](../../../src/db/postgres_production_map/stage_execution.rs#L45) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:50](../../../src/db/postgres_production_map/stage_execution.rs#L50) |

**Boshqa murojaatlar** [BR-MACHINE-013](../rules/machine.md#br-machine-013) · [BR-RUN-005](../rules/run.md#br-run-005) · [BR-PAUSE-002](../rules/pause.md#br-pause-002) · [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) · [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MAP-001](../rules/map.md#br-map-001) · [BR-MAP-011](../rules/map.md#br-map-011) · [BR-QR-002](../rules/qr.md#br-qr-002) · [BR-TRAIN-003](../rules/train.md#br-train-003)

## BR-WIP-002

[BR-WIP-002](../rules/wip.md#br-wip-002) Opening WIP kiritish · ERP + V2 · [Test](../coverage/wip.md#br-wip-002)

- **Ijrochi va qaytarish** Ruxsatli kirim tashabbuskori va keyin ishni boshlovchi shaxs alohida yoziladi. Ishlatilmagan kirimni bekor qilish [BR-WIP-004](../rules/wip.md#br-wip-004) orqali, band kirimni qaytarish uchun [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) kerak.
- **Takror va parallel amal** Solishtirish normallangan kirim ma’lumotidan tuziladi. Actor yaratish funksiyasiga alohida beriladi. Bir vaqtning o‘zida bir xil kalit saqlansa INSERT to‘qnashuvidan so‘ng eski fingerprint qayta o‘qiladi.
- **V2 konteksti** [`AppRoutes.adminOpeningWip`](../navigation.md#route-adminopeningwip)
- **So‘rov va qabul** [API-098](../http/part-05.md#api-098) `POST /v1/mobile/admin/production-maps/opening-wip`
- **ERP tekshiruvi** [`create_opening_wip`:10](../../../src/core/production_map/service_opening_wip.rs#L10) · [`create_opening_wip`:96](../../../src/core/production_map/service_opening_wip.rs#L96) · [`normalize_opening_wip_input`:278](../../../src/core/production_map/service_opening_wip.rs#L278) · [`opening_wip_fingerprint`:360](../../../src/core/production_map/service_opening_wip.rs#L360)
- **Tranzaksiya belgilari** [`BEGIN`:222](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L222) · [`ON CONFLICT`:236](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L236) · [`ROLLBACK`:260](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L260) · [`COMMIT`:276](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L276)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`INSERT`:433](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L433) |
| [`mini_opening_wip_intakes`](../db/part-04.md#db-048) | [`DDL`:1](../../../migrations/postgres/0079_opening_wip.sql#L1) · [`INSERT`:227](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L227) |

**Boshqa murojaatlar** [BR-MAP-017](../rules/map.md#br-map-017)

## BR-WIP-003

[BR-WIP-003](../rules/wip.md#br-wip-003) Opening kirimini topish · ERP asosiy · [Test](../coverage/wip.md#br-wip-003)

- **Ijrochi va qaytarish** Master uchun ochiq GET ruxsati maxsus lookup, QR hisoboti yoki chop POST ga o‘tmaydi. Manba hali band qilinmagani uchun faqat ko‘rishni bekor qilish yozuvi kerak emas.
- **Takror va parallel amal** A1 va A2 bir xil kirimni ko‘rganida qaysi biri ishlatishini lookup belgilamaydi. Start vaqtida Waiting holati, haqiqiy bosqich va foydalanish huquqi qayta baholanadi.
- **V2 konteksti** [`AppRoutes.adminOpeningWip`](../navigation.md#route-adminopeningwip) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-097](../http/part-05.md#api-097) `GET /v1/mobile/admin/production-maps/opening-wip` · [API-099](../http/part-05.md#api-099) `POST /v1/mobile/admin/production-maps/opening-wip/lookup` · [API-101](../http/part-05.md#api-101) `POST /v1/mobile/admin/production-maps/opening-wip/qr/report` · [API-100](../http/part-05.md#api-100) `POST /v1/mobile/admin/production-maps/opening-wip/print`
- **ERP tekshiruvi** [`opening_wip_target_stage`:245](../../../src/core/production_map/service_opening_wip.rs#L245)
- **Tranzaksiya belgilari** [`FOR UPDATE`:157](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L157)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`SELECT`:157](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L157) |

**Boshqa murojaatlar** [BR-WIP-002](../rules/wip.md#br-wip-002)

## BR-WIP-004

[BR-WIP-004](../rules/wip.md#br-wip-004) Opening WIP bekor qilish · ERP asosiy · [Test](../coverage/wip.md#br-wip-004)

- **Ijrochi va qaytarish** Bekor qilish huquqi admin yoki brigader actoriga tegishli. Rulonni avval ochgan shaxsga tenglik talabi bu tekshiruvda yo‘q. Ushbu yo‘lda Void dan Waiting ga tiklash topilmadi.
- **Takror va parallel amal** Batch va intake qulflanadi. Void takrori oldingi natijani qaytaradi. Oldin band qilingan, ishlangan yoki undan boshqa manba kelib chiqqan bo‘lsa o‘chirish to‘xtaydi.
- **V2 konteksti** [`AppRoutes.adminOpeningWip`](../navigation.md#route-adminopeningwip)
- **So‘rov va qabul** [API-096](../http/part-04.md#api-096) `DELETE /v1/mobile/admin/production-maps/opening-wip`
- **ERP tekshiruvi** [`delete_opening_wip_batch`:218](../../../src/core/production_map/service_opening_wip.rs#L218)
- **Tranzaksiya belgilari** [`BEGIN`:291](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L291) · [`FOR UPDATE`:308](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L308) · [`ROLLBACK`:334](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L334) · [`COMMIT`:420](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L420)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_opening_wip_batches`](../db/part-04.md#db-047) | [`DDL`:33](../../../migrations/postgres/0079_opening_wip.sql#L33) · [`SELECT`:306](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L306) · [`UPDATE`:378](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L378) |
| [`mini_opening_wip_intakes`](../db/part-04.md#db-048) | [`SELECT`:322](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L322) · [`UPDATE`:404](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L404) |
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`SELECT`:360](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L360) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:355](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L355) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:365](../../../src/db/postgres_production_map/opening_wip_helpers.rs#L365) |

## BR-WIP-005

[BR-WIP-005](../rules/wip.md#br-wip-005) WIP ro‘yxati · ERP asosiy · [Test](../coverage/wip.md#br-wip-005)

- **Ijrochi va qaytarish** Hamma rulonni ko‘rish va faqat o‘z ishini ko‘rish boshqa-boshqa so‘rov. Yangi ishchi avvalgi xodim nomidan tarixiy ishlab chiqaruvchiga aylanmaydi.
- **Takror va parallel amal** Ro‘yxat qayta o‘qilishi WIP egasini o‘zgartirmaydi. Sahifalar orasida sarflangan rulon endi Waiting filtriga kirmasligi mumkin. Bir vaqtda turli sahifadagi elementlarni sanashda batch ID ni saqlang.
- **V2 konteksti** [`AppRoutes.adminWipBatches`](../navigation.md#route-adminwipbatches)
- **So‘rov va qabul** [API-161](../http/part-07.md#api-161) `GET /v1/mobile/admin/production-maps/wip-batches`
- **ERP tekshiruvi** [`production_map_wip_batches`:93](../../../src/http/handlers/admin/production_maps/wip.rs#L93) · [`production_map_wip_batches`:132](../../../src/http/handlers/admin/production_maps/wip.rs#L132) · [`production_map_wip_batches`:176](../../../src/http/handlers/admin/production_maps/wip.rs#L176)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`DDL`:374](../../../migrations/postgres/0001_mini_erp_foundation.sql#L374) |

**Boshqa murojaatlar** [BR-PADDON-011](../rules/paddon.md#br-paddon-011)

## BR-WIP-006

[BR-WIP-006](../rules/wip.md#br-wip-006) Qatlam qoldig‘ini qaytarish · ERP asosiy · [Test](../coverage/wip.md#br-wip-006)

- **Ijrochi va qaytarish** Boshqaruv ish maydoni yoki ProductionMapRead bo‘lmasa alohida tayinlov tekshiriladi. Bu avvalgi grantlardan biriga qo‘shimcha. Qaytarilgan qoldiqni eski rulon bo‘yicha oddiy tuzatish yo‘li bilan takror chiqarib bo‘lmaydi.
- **Takror va parallel amal** Alohida POST da qulf va oldingi javob kaliti ref hamda request_id ga tayanadi. Ayni JSON qaytsa saqlangan natija, boshqasi ProgressInputInvalid. Yangi ID bo‘lsa ham bir marta qaytarilgan manba qayta ishlanmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-090](../http/part-04.md#api-090) `GET /v1/mobile/admin/production-maps/layer-remainders` · [API-091](../http/part-04.md#api-091) `POST /v1/mobile/admin/production-maps/layer-remainders` · [API-092](../http/part-04.md#api-092) `POST /v1/mobile/admin/production-maps/layer-remainders/reprint`
- **ERP tekshiruvi** [`record_layer_remainder`:411](../../../src/core/production_map/layer_remainder.rs#L411)
- **Tranzaksiya belgilari** [`FOR UPDATE`:122](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L122) · [`BEGIN`:379](../../../src/db/postgres_production_map/layer_remainder.rs#L379) · [`PG_ADVISORY_XACT_LOCK`:386](../../../src/db/postgres_production_map/layer_remainder.rs#L386) · [`COMMIT`:425](../../../src/db/postgres_production_map/layer_remainder.rs#L425)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`INSERT`:334](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L334) · [`SELECT`:334](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L334) |
| [`mini_layer_remainder_operations`](../db/part-04.md#db-043) | [`INSERT`:372](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L372) · [`SELECT`:395](../../../src/db/postgres_production_map/layer_remainder.rs#L395) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:102](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L102) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:404](../../../src/db/postgres_production_map/layer_remainder.rs#L404) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:122](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L122) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`UPDATE`:303](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L303) · [`INSERT`:329](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L329) · [`SELECT`:329](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L329) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:245](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L245) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`UPDATE`:301](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L301) · [`INSERT`:307](../../../src/db/postgres_production_map/layer_remainder_parts/raw_event.rs#L307) |

**Boshqa murojaatlar** [BR-MACHINE-005](../rules/machine.md#br-machine-005) · [BR-HISTORY-011](../rules/history.md#br-history-011)
