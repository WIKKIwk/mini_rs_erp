# Qolip aylanishi · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-qolip) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/qolip.md) · [Kirish va SQL](../trace/qolip.md) · [Sinovlar](../coverage/qolip.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-QOLIP-001

[BR-QOLIP-001](../rules/qolip.md#br-qolip-001) Bosma uchun qolipni tekshirish · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-001)

- **Ijrochi va qaytarish** Boshqa ishchidagi ochiq checkout joriy operatorga o‘tmaydi. Ishchi tayyor to‘plam bilan tegishli Start ni bajaradi. Fizik qaytarish va qayta olish alohida [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) · [BR-QOLIP-003](../rules/qolip.md#br-qolip-003).
- **Takror va parallel amal** Readiness va haqiqiy start orasida kod, to‘plam, joy yoki ishchi o‘zgarsa oldingi preview kifoya qilmaydi. Saqlashda kodlar bo‘yicha qulf ostida joriy bandlik yana tekshiriladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-139](../http/part-06.md#api-139) `POST /v1/mobile/admin/production-maps/qolip-validate` · [API-110](../http/part-05.md#api-110) `GET /v1/mobile/admin/production-maps/order-scan-bootstrap` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`required_qolips_for_layout`:78](../../../src/core/qolip/service_shared_sets.rs#L78) · [`prepare_qolip_for_order_start`:359](../../../src/core/qolip/service_impl_parts/part_01.rs#L359)
- **Tranzaksiya belgilari** [`PG_ADVISORY_XACT_LOCK`:184](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L184) · [`FOR SHARE`:275](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L275)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:209](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L209) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:265](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L265) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:286](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L286) |
| [`mini_qolip_effective_product_molds`](../db/part-08.md#db-104) | [`SELECT`:273](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L273) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`SELECT`:281](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L281) |
| [`mini_qolip_product_specs`](../db/part-09.md#db-115) | [`SELECT`:272](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L272) |
| [`mini_qolip_reworks`](../db/part-09.md#db-117) | [`SELECT`:196](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L196) |

**Boshqa murojaatlar** [BR-MAP-004](../rules/map.md#br-map-004) · [BR-QR-005](../rules/qr.md#br-qr-005) · [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) · [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) · [BR-SYNC-007](../rules/sync.md#br-sync-007) · [BR-SYNC-008](../rules/sync.md#br-sync-008) · [BR-PLAN-008](../rules/plan.md#br-plan-008)

## BR-QOLIP-002

[BR-QOLIP-002](../rules/qolip.md#br-qolip-002) Avtomatik qolipni tasdiqlash · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-002)

- **Ijrochi va qaytarish** Sozlamani boshqarish va tanlangan setni tasdiqlab ish boshlash ikki vakolat. Siyosatni qayta yoqish avvalgi revision ni tiklamaydi. Qabul qilingan tarixiy set o‘zgarmaydi.
- **Takror va parallel amal** Sozlama FOR UPDATE, ishni qabul qilish FOR SHARE bilan o‘qiladi. Bir xil qiymat uchun revision oshmaydi. Orada o‘chirib yana yoqilsa eski tasdiqdagi revision mos kelmaydi.
- **V2 konteksti** [`AppRoutes.adminAdditionalSettings`](../navigation.md#route-adminadditionalsettings) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-137](../http/part-06.md#api-137) `GET /v1/mobile/admin/production-maps/qolip-start-settings` · [API-138](../http/part-06.md#api-138) `PUT /v1/mobile/admin/production-maps/qolip-start-settings` · [API-139](../http/part-06.md#api-139) `POST /v1/mobile/admin/production-maps/qolip-validate` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`automatic_qolip_set_fingerprint`:49](../../../src/core/production_map/qolip_start.rs#L49)
- **Tranzaksiya belgilari** [`FOR UPDATE`:26](../../../src/db/postgres_production_map/qolip_start_settings.rs#L26) · [`FOR SHARE`:60](../../../src/db/postgres_production_map/qolip_start_settings.rs#L60) · [`COMMIT`:44](../../../src/db/postgres_production_map/qolip_start_settings.rs#L44)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_engine_events`](../db/part-02.md#db-024) | [`INSERT`:37](../../../src/db/postgres_production_map/qolip_start_settings.rs#L37) |
| [`mini_qolip_start_settings`](../db/part-10.md#db-121) | [`SELECT`:8](../../../src/db/postgres_production_map/qolip_start_settings.rs#L8) · [`UPDATE`:32](../../../src/db/postgres_production_map/qolip_start_settings.rs#L32) |

**Boshqa murojaatlar** [BR-QOLIP-009](../rules/qolip.md#br-qolip-009)

## BR-QOLIP-003

[BR-QOLIP-003](../rules/qolip.md#br-qolip-003) Resume da qolipni qayta olish · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-003)

- **Ijrochi va qaytarish** Yangi ijrochi qayta olinishi kerak bo‘lgan fizik kodlar bo‘yicha tekshiriladi. Tarixiy to‘plam saqlanadi. Oldingi ishchi o‘zida ushlab turgan fizik checkoutni Resume o‘z-o‘zidan ko‘chirmaydi.
- **Takror va parallel amal** Ayni kodlar bilan takror so‘rovda ham joy, open checkout, transfer va amaldagi to‘plam holati muhim. Bir paytda joyga topshirish va ishni davom ettirishni ikki qurilmada tekshirish ochiq.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-139](../http/part-06.md#api-139) `POST /v1/mobile/admin/production-maps/qolip-validate` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`reusable_qolips_for_resume`:4](../../../src/core/production_map/qolip/resume.rs#L4) · [`reusable_specs`:24](../../../src/core/production_map/qolip/resume.rs#L24) · [`prepare_qolip_code_for_order_reacquisition`:432](../../../src/core/qolip/service_impl_parts/part_01.rs#L432)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:67](../../../src/db/postgres_production_map/qolip/returns.rs#L67) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:66](../../../src/db/postgres_production_map/qolip/returns.rs#L66) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:115](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L115) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`SELECT`:113](../../../src/db/postgres_production_map/qolip/session_helpers.rs#L113) |

**Boshqa murojaatlar** [BR-RUN-004](../rules/run.md#br-run-004) · [BR-QOLIP-002](../rules/qolip.md#br-qolip-002)

## BR-QOLIP-004

[BR-QOLIP-004](../rules/qolip.md#br-qolip-004) Qolipni ishchiga berish · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-004)

- **Ijrochi va qaytarish** Beruvchi va issued_to ishchisi alohida. Boshqa ishchi shu QR ni bilishi bilan checkoutni egallamaydi. Jismoniy qaytarish [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) dagi joriy checkoutga tayanadi.
- **Takror va parallel amal** Kod va manbaning joriy qiymatlari tekshiriladi. Takror POST qolgan donaga qarab rad etilishi yoki yana berishi mumkin. V2 ketma-ket bir nechta so‘rov yuborsa oldingi muvaffaqiyatlar mustaqil.
- **V2 konteksti** [`AppRoutes.qolipCheckouts`](../navigation.md#route-qolipcheckouts)
- **So‘rov va qabul** [API-388](../http/part-17.md#api-388) `GET /v1/mobile/qolip/workers` · [API-346](../http/part-15.md#api-346) `GET /v1/mobile/qolip/checkouts` · [API-347](../http/part-15.md#api-347) `POST /v1/mobile/qolip/checkouts`
- **ERP tekshiruvi** [`normalize_checkout`:235](../../../src/core/qolip/normalize.rs#L235) · [`issue_checkout`:94](../../../src/core/qolip/service_impl_parts/part_02.rs#L94)
- **Tranzaksiya belgilari** [`PG_ADVISORY_XACT_LOCK`:28](../../../src/db/postgres_qolip/checkouts.rs#L28) · [`FOR SHARE`:75](../../../src/db/postgres_qolip/checkouts.rs#L75) · [`FOR UPDATE`:120](../../../src/db/postgres_qolip/checkouts.rs#L120)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:73](../../../src/db/postgres_qolip/checkouts.rs#L73) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:37](../../../src/db/postgres_qolip/checkouts.rs#L37) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`INSERT`:161](../../../src/db/postgres_qolip/checkouts.rs#L161) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`SELECT`:118](../../../src/db/postgres_qolip/checkouts.rs#L118) · [`UPDATE`:143](../../../src/db/postgres_qolip/checkouts.rs#L143) · [`DELETE`:153](../../../src/db/postgres_qolip/checkouts.rs#L153) |
| [`mini_qolip_product_specs`](../db/part-09.md#db-115) | [`SELECT`:90](../../../src/db/postgres_qolip/checkouts.rs#L90) |

**Boshqa murojaatlar** [BR-ACCESS-011](../rules/access.md#br-access-011) · [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)

## BR-QOLIP-005

[BR-QOLIP-005](../rules/qolip.md#br-qolip-005) Qolipni joyga qaytarish · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-005)

- **Ijrochi va qaytarish** Ruxsatli qaytaruvchi bilan avval qolipni olgan xodim turlicha bo‘lishi mumkin. Ochiq checkout yopiladi, sessiyaning fizik qulfi bo‘shaydi. Qayta berish uchun yangi amal kerak.
- **Takror va parallel amal** Bir vaqtda ikki qaytarish holatida open sharti ikkinchi miqdor tiklanishiga qarshi turadi. Katak yoki keyingi amal tekshiruvi yiqilsa transaction qaytariladi. Yangi worker Resume da alohida tekshiriladi.
- **V2 konteksti** [`AppRoutes.qolipCheckouts`](../navigation.md#route-qolipcheckouts)
- **So‘rov va qabul** [API-349](../http/part-15.md#api-349) `GET /v1/mobile/qolip/checkouts/return-preview` · [API-348](../http/part-15.md#api-348) `POST /v1/mobile/qolip/checkouts/return`
- **ERP tekshiruvi** [`checkout_return_preview`:118](../../../src/http/handlers/qolip_parts/part_02.rs#L118) · [`checkout_return`:148](../../../src/http/handlers/qolip_parts/part_02.rs#L148)
- **Tranzaksiya belgilari** [`BEGIN`:87](../../../src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs#L87) · [`ROLLBACK`:106](../../../src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs#L106) · [`COMMIT`:148](../../../src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs#L148)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:210](../../../src/db/postgres_production_map/qolip/returns.rs#L210) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:212](../../../src/db/postgres_production_map/qolip/returns.rs#L212) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`UPDATE`:350](../../../src/db/postgres_production_map/qolip/returns.rs#L350) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:211](../../../src/db/postgres_production_map/qolip/returns.rs#L211) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:93](../../../src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs#L93) · [`UPDATE`:113](../../../src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs#L113) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:215](../../../src/db/postgres_production_map/qolip/returns.rs#L215) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:213](../../../src/db/postgres_production_map/qolip/returns.rs#L213) |

**Boshqa murojaatlar** [BR-MAP-013](../rules/map.md#br-map-013) · [BR-QOLIP-004](../rules/qolip.md#br-qolip-004)

## BR-QOLIP-006

[BR-QOLIP-006](../rules/qolip.md#br-qolip-006) Blok va katakni boshqarish · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-006)

- **Ijrochi va qaytarish** Bir blokni boshqarish nishon blokka avtomatik vakolat bermaydi. Katakni ko‘chirish va ishchiga berish alohida. Orqaga ko‘chirish ham joriy manba va nishonga tekshiriladi.
- **Takror va parallel amal** Eski location bilan takror ko‘chirish avvalgi manba o‘zgargach radga tushishi mumkin. Bitta DB batch ichida boshqa element xatosi hammasini to‘xtatadi. Bir nechta batch o‘rtasida umumiy commit ko‘rinmadi.
- **V2 konteksti** [`AppRoutes.qolipBlocks`](../navigation.md#route-qolipblocks) · [`AppRoutes.qolipLocationTransfer`](../navigation.md#route-qoliplocationtransfer)
- **So‘rov va qabul** [API-341](../http/part-15.md#api-341) `GET /v1/mobile/qolip/blocks` · [API-342](../http/part-15.md#api-342) `POST /v1/mobile/qolip/blocks` · [API-343](../http/part-15.md#api-343) `PUT /v1/mobile/qolip/blocks` · [API-340](../http/part-15.md#api-340) `DELETE /v1/mobile/qolip/blocks` · [API-351](../http/part-15.md#api-351) `GET /v1/mobile/qolip/locations` · [API-352](../http/part-15.md#api-352) `POST /v1/mobile/qolip/locations` · [API-353](../http/part-15.md#api-353) `POST /v1/mobile/qolip/locations/move` · [API-354](../http/part-15.md#api-354) `POST /v1/mobile/qolip/locations/move-batch`
- **ERP tekshiruvi** [`normalize_location`:46](../../../src/core/qolip/normalize.rs#L46) · [`normalize_row_letter`:190](../../../src/core/qolip/normalize.rs#L190)
- **Tranzaksiya belgilari** [`BEGIN`:198](../../../src/db/postgres_qolip/locations.rs#L198) · [`COMMIT`:205](../../../src/db/postgres_qolip/locations.rs#L205) · [`PG_ADVISORY_XACT_LOCK`:39](../../../src/db/postgres_qolip/locations.rs#L39) · [`ON CONFLICT`:55](../../../src/db/postgres_qolip/locations.rs#L55) · [`FOR UPDATE`:245](../../../src/db/postgres_qolip/locations.rs#L245)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:51](../../../src/db/postgres_qolip/locations.rs#L51) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`DELETE`:63](../../../src/db/postgres_qolip/locations.rs#L63) · [`INSERT`:74](../../../src/db/postgres_qolip/locations.rs#L74) · [`SELECT`:220](../../../src/db/postgres_qolip/locations.rs#L220) · [`UPDATE`:297](../../../src/db/postgres_qolip/locations.rs#L297) |
| [`mini_qolip_product_specs`](../db/part-09.md#db-115) | [`INSERT`:48](../../../src/db/postgres_qolip/locations.rs#L48) · [`SELECT`:54](../../../src/db/postgres_qolip/locations.rs#L54) |

**Boshqa murojaatlar** [BR-QOLIP-005](../rules/qolip.md#br-qolip-005)

## BR-QOLIP-007

[BR-QOLIP-007](../rules/qolip.md#br-qolip-007) Katak va qolip QR · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-007)

- **Ijrochi va qaytarish** Mahsulot yoki blok bo‘yicha foydalanish doirasi saqlanadi. Boshqa rolning material QR si uchun ruxsati qolip yorlig‘iga o‘tmaydi. Yorliq joyni band qilmaydi.
- **Takror va parallel amal** Takror katak QR so‘rovi mavjud identifikatorni ishlatadi. Offline tayyorlangan nusxa ko‘chirish yoki rework dan keyin eskirishi mumkin. Qayta chop etilgan fizik nusxalar alohida.
- **V2 konteksti** [`AppRoutes.qolipBlocks`](../navigation.md#route-qolipblocks)
- **So‘rov va qabul** [API-380](../http/part-16.md#api-380) `GET /v1/mobile/qolip/scan` · [API-344](../http/part-15.md#api-344) `GET /v1/mobile/qolip/cell-qr` · [API-345](../http/part-15.md#api-345) `POST /v1/mobile/qolip/cell-qr/print` · [API-350](../http/part-15.md#api-350) `POST /v1/mobile/qolip/code-qr/print`
- **ERP tekshiruvi** [`qolip_scan_code_from_qr`:8](../../../src/core/qolip/normalize_qr.rs#L8)
- **Tranzaksiya belgilari** [`ON CONFLICT`:17](../../../src/db/postgres_qolip/cell_qr.rs#L17)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_qolip_cell_qrs`](../db/part-08.md#db-102) | [`INSERT`:12](../../../src/db/postgres_qolip/cell_qr.rs#L12) |

## BR-QOLIP-008

[BR-QOLIP-008](../rules/qolip.md#br-qolip-008) Mahsulot va qolip katalogi · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-008)

- **Ijrochi va qaytarish** Ta’minotchi order mahsulotlarini o‘qisa ham qolipni yaratish, tahrirlash yoki o‘chirish vakolati kelib chiqmaydi. Mahsulot va spec egasining ombori alohida tekshiriladi.
- **Takror va parallel amal** Qidiruv sababli cursor bekor bo‘lishi mumkin. O‘qishdan so‘ng checkout ochilsa o‘chirishga to‘sqinlik qiladi. Bir vaqtdagi ikkita katalog tahriri uchun yagona versiya kafolati aniqlanmagan.
- **V2 konteksti** [`AppRoutes.qolipProducts`](../navigation.md#route-qolipproducts)
- **So‘rov va qabul** [API-370](../http/part-16.md#api-370) `GET /v1/mobile/qolip/products` · [API-376](../http/part-16.md#api-376) `GET /v1/mobile/qolip/products/page` · [API-372](../http/part-16.md#api-372) `GET /v1/mobile/qolip/products/detail` · [API-371](../http/part-16.md#api-371) `GET /v1/mobile/qolip/products/cover` · [API-356](../http/part-15.md#api-356) `POST /v1/mobile/qolip/order-products` · [API-367](../http/part-16.md#api-367) `POST /v1/mobile/qolip/product-specs` · [API-368](../http/part-16.md#api-368) `POST /v1/mobile/qolip/product-specs/batch` · [API-366](../http/part-16.md#api-366) `DELETE /v1/mobile/qolip/product-specs`
- **ERP tekshiruvi** [`normalize_product_spec`:111](../../../src/core/qolip/normalize.rs#L111) · [`upsert_product_specs`:186](../../../src/core/qolip/service_impl_parts/part_01.rs#L186)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_customer_items`](../db/part-02.md#db-022) | [`SELECT`:86](../../../src/db/postgres_qolip/catalog_page.rs#L86) |
| [`mini_customers`](../db/part-02.md#db-023) | [`SELECT`:87](../../../src/db/postgres_qolip/catalog_page.rs#L87) |
| [`mini_item_groups`](../db/part-03.md#db-037) | [`SELECT`:25](../../../src/db/postgres_qolip/catalog_page.rs#L25) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:32](../../../src/db/postgres_qolip/catalog_page.rs#L32) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:48](../../../src/db/postgres_qolip/catalog_page.rs#L48) |
| [`mini_qolip_effective_product_molds`](../db/part-08.md#db-104) | [`SELECT`:59](../../../src/db/postgres_qolip/catalog_page.rs#L59) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`SELECT`:40](../../../src/db/postgres_qolip/catalog_page.rs#L40) |
| [`mini_qolip_product_specs`](../db/part-09.md#db-115) | [`SELECT`:41](../../../src/db/postgres_qolip/catalog_page.rs#L41) |

**Boshqa murojaatlar** [BR-QOLIP-013](../rules/qolip.md#br-qolip-013) · [BR-PLAN-006](../rules/plan.md#br-plan-006) · [BR-PLAN-007](../rules/plan.md#br-plan-007) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## BR-QOLIP-009

[BR-QOLIP-009](../rules/qolip.md#br-qolip-009) To‘plamni tuzish, nomlash va ulashish · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-009)

- **Ijrochi va qaytarish** Muqobil setni boshqa mahsulotda ishlatish asl to‘plam tarixi va ombor doirasini o‘chirmaydi. Nom o‘zgarishi set_id almashtirish yoki avvalgi mahsulotni uzish degani emas.
- **Takror va parallel amal** Yozishda a’zolar va fingerprint qayta solishtiriladi. Parallel tahrirlar bir xil eski suratni ishlata olmaydi. Bog‘lanish va audit birga saqlanadi. Bir xil nom bilan boshqa ID yaratish rad.
- **V2 konteksti** [`AppRoutes.qolipSets`](../navigation.md#route-qolipsets)
- **So‘rov va qabul** [API-381](../http/part-16.md#api-381) `GET /v1/mobile/qolip/sets` · [API-382](../http/part-16.md#api-382) `POST /v1/mobile/qolip/sets` · [API-383](../http/part-16.md#api-383) `POST /v1/mobile/qolip/sets/create` · [API-384](../http/part-16.md#api-384) `POST /v1/mobile/qolip/sets/rename` · [API-385](../http/part-17.md#api-385) `GET /v1/mobile/qolip/shared-sets` · [API-386](../http/part-17.md#api-386) `POST /v1/mobile/qolip/shared-sets` · [API-365](../http/part-16.md#api-365) `POST /v1/mobile/qolip/product-molds`
- **ERP tekshiruvi** [`reuse_shared_set`:146](../../../src/core/qolip/service_shared_sets.rs#L146) · [`edit_product_molds`:75](../../../src/core/qolip/service_management.rs#L75)
- **Tranzaksiya belgilari** [`BEGIN`:119](../../../src/db/postgres_qolip/management.rs#L119) · [`PG_ADVISORY_XACT_LOCK`:120](../../../src/db/postgres_qolip/management.rs#L120) · [`ON CONFLICT`:135](../../../src/db/postgres_qolip/management.rs#L135) · [`COMMIT`:149](../../../src/db/postgres_qolip/management.rs#L149)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_engine_events`](../db/part-02.md#db-024) | [`INSERT`:153](../../../src/db/postgres_qolip/shared_sets.rs#L153) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:108](../../../src/db/postgres_qolip/shared_sets.rs#L108) |
| [`mini_qolip_product_overrides`](../db/part-09.md#db-114) | [`DELETE`:147](../../../src/db/postgres_qolip/shared_sets.rs#L147) |
| [`mini_qolip_set_names`](../db/part-10.md#db-118) | [`INSERT`:134](../../../src/db/postgres_qolip/management.rs#L134) |
| [`mini_qolip_set_products`](../db/part-10.md#db-119) | [`INSERT`:135](../../../src/db/postgres_qolip/shared_sets.rs#L135) · [`SELECT`:140](../../../src/db/postgres_qolip/shared_sets.rs#L140) |
| [`mini_qolip_sets`](../db/part-10.md#db-120) | [`SELECT`:126](../../../src/db/postgres_qolip/management.rs#L126) |

**Boshqa murojaatlar** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008)

## BR-QOLIP-010

[BR-QOLIP-010](../rules/qolip.md#br-qolip-010) Qolipni boshqa mahsulotga o‘tkazish · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-010)

- **Ijrochi va qaytarish** O‘tkazuvchi qolipchi o‘z doirasida ikkala mahsulotni tekshiradi. O‘tkazilgan kodning tarixini o‘chirmaydi. Teskari ko‘chirish ham yangi manba, nishon va amaldagi bandlik bilan tekshiriladi.
- **Takror va parallel amal** Event ID ijrochi va request_id dan. Mavjud hodisada avvalgi so‘rov va qaytgan spec lar doirasi qayta tekshiriladi. Yangi yozuvda to‘plam va fizik kodlar barqaror tartibda qulflanadi.
- **V2 konteksti** [`AppRoutes.qolipProductTransfer`](../navigation.md#route-qolipproducttransfer)
- **So‘rov va qabul** [API-369](../http/part-16.md#api-369) `POST /v1/mobile/qolip/product-transfer`
- **ERP tekshiruvi** [`product_transfer`:5](../../../src/http/handlers/qolip/product_transfer.rs#L5)
- **Tranzaksiya belgilari** [`BEGIN`:13](../../../src/db/postgres_qolip/product_transfer.rs#L13) · [`PG_ADVISORY_XACT_LOCK`:17](../../../src/db/postgres_qolip/product_transfer.rs#L17) · [`FOR UPDATE`:60](../../../src/db/postgres_qolip/product_transfer.rs#L60) · [`COMMIT`:141](../../../src/db/postgres_qolip/product_transfer.rs#L141)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_engine_events`](../db/part-02.md#db-024) | [`SELECT`:23](../../../src/db/postgres_qolip/product_transfer.rs#L23) · [`INSERT`:126](../../../src/db/postgres_qolip/product_transfer.rs#L126) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:59](../../../src/db/postgres_qolip/product_transfer.rs#L59) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:233](../../../src/db/postgres_qolip/product_transfer.rs#L233) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:231](../../../src/db/postgres_qolip/product_transfer.rs#L231) |
| [`mini_qolip_effective_product_molds`](../db/part-08.md#db-104) | [`SELECT`:90](../../../src/db/postgres_qolip/product_transfer.rs#L90) |
| [`mini_qolip_product_overrides`](../db/part-09.md#db-114) | [`DELETE`:115](../../../src/db/postgres_qolip/product_transfer.rs#L115) |
| [`mini_qolip_set_products`](../db/part-10.md#db-119) | [`SELECT`:102](../../../src/db/postgres_qolip/product_transfer.rs#L102) |

## BR-QOLIP-011

[BR-QOLIP-011](../rules/qolip.md#br-qolip-011) Qayta ishlashga yuborish va qaytarish · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-011)

- **Ijrochi va qaytarish** Qaytaruvchi joriy ombor doirasiga kirishi lozim. Yuborish va qaytarish bir-biridan alohida actor bilan yoziladi. Avvalgi tashrifni yopish boshqa tashrif yoki boshqa qolipni qaytarmaydi.
- **Takror va parallel amal** Rework so‘rovi role, ref va request_id bo‘yicha. Action yoki JSON farqi rad, teng bo‘lsa javobdagi ombor huquqi yana tekshiriladi. Qaytarishda yozuvlar ID bo‘yicha qulf ostida. Yangi sikl [BR-QOLIP-014](../rules/qolip.md#br-qolip-014).
- **V2 konteksti** [`AppRoutes.qolipReworks`](../navigation.md#route-qolipreworks)
- **So‘rov va qabul** [API-377](../http/part-16.md#api-377) `GET /v1/mobile/qolip/reworks` · [API-379](../http/part-16.md#api-379) `POST /v1/mobile/qolip/reworks/send` · [API-378](../http/part-16.md#api-378) `POST /v1/mobile/qolip/reworks/return`
- **ERP tekshiruvi** [`require_qolips_available_for_layout`:35](../../../src/core/qolip/service_shared_sets.rs#L35)
- **Tranzaksiya belgilari** [`PG_ADVISORY_XACT_LOCK`:134](../../../src/db/postgres_qolip/reworks.rs#L134) · [`BEGIN`:180](../../../src/db/postgres_qolip/reworks.rs#L180) · [`COMMIT`:240](../../../src/db/postgres_qolip/reworks.rs#L240) · [`FOR UPDATE`:278](../../../src/db/postgres_qolip/reworks.rs#L278)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:215](../../../src/db/postgres_qolip/reworks.rs#L215) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:19](../../../src/db/postgres_production_map/qolip/rework_availability.rs#L19) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:59](../../../src/db/postgres_production_map/qolip/rework_availability.rs#L59) |
| [`mini_qolip_effective_product_molds`](../db/part-08.md#db-104) | [`SELECT`:215](../../../src/db/postgres_qolip/reworks.rs#L215) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`SELECT`:206](../../../src/db/postgres_qolip/reworks.rs#L206) |
| [`mini_qolip_product_specs`](../db/part-09.md#db-115) | [`SELECT`:56](../../../src/db/postgres_production_map/qolip/rework_availability.rs#L56) |
| [`mini_qolip_rework_requests`](../db/part-09.md#db-116) | [`SELECT`:140](../../../src/db/postgres_qolip/reworks.rs#L140) |
| [`mini_qolip_reworks`](../db/part-09.md#db-117) | [`SELECT`:198](../../../src/db/postgres_qolip/reworks.rs#L198) · [`INSERT`:222](../../../src/db/postgres_qolip/reworks.rs#L222) · [`UPDATE`:295](../../../src/db/postgres_qolip/reworks.rs#L295) |

**Boshqa murojaatlar** [BR-QOLIP-010](../rules/qolip.md#br-qolip-010)

## BR-QOLIP-012

[BR-QOLIP-012](../rules/qolip.md#br-qolip-012) Qolip paddoni va arxiv · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-012)

- **Ijrochi va qaytarish** Kod va butun paketni arxivdan qaytarish turlicha. Oldingi muhr saqlanadi. Arxivga yuboruvchining oldingi ruxsati keyingi o‘quvchi yoki tiklovchi o‘rniga ishlamaydi.
- **Takror va parallel amal** Paddon va arxiv amalida request_id bitta actor doirasida. Saqlangan JSON archive bayrog‘ini ham o‘z ichiga oladi. Takror ombor huquqini yana tekshiradi. Yangi buyruqda expected_revision a’zolarning joriy holatiga bog‘liq.
- **V2 konteksti** [`AppRoutes.qolipPaddons`](../navigation.md#route-qolippaddons) · [`AppRoutes.qolipArchive`](../navigation.md#route-qoliparchive)
- **So‘rov va qabul** [API-357](../http/part-15.md#api-357) `GET /v1/mobile/qolip/paddons` · [API-359](../http/part-15.md#api-359) `GET /v1/mobile/qolip/paddons/detail` · [API-363](../http/part-16.md#api-363) `GET /v1/mobile/qolip/paddons/molds` · [API-387](../http/part-17.md#api-387) `GET /v1/mobile/qolip/storage/revision` · [API-358](../http/part-15.md#api-358) `POST /v1/mobile/qolip/paddons/action` · [API-364](../http/part-16.md#api-364) `POST /v1/mobile/qolip/paddons/qr/print` · [API-335](../http/part-14.md#api-335) `GET /v1/mobile/qolip/archive` · [API-336](../http/part-14.md#api-336) `POST /v1/mobile/qolip/archive/action`
- **ERP tekshiruvi** [`storage_revision`:10](../../../src/http/handlers/qolip/paddons.rs#L10) · [`action`:99](../../../src/http/handlers/qolip/paddons.rs#L99) · [`paddon_qr_print`:146](../../../src/http/handlers/qolip/paddons.rs#L146)
- **Tranzaksiya belgilari** [`BEGIN`:51](../../../src/db/postgres_qolip/paddons/actions.rs#L51) · [`PG_ADVISORY_XACT_LOCK`:52](../../../src/db/postgres_qolip/paddons/actions.rs#L52) · [`COMMIT`:63](../../../src/db/postgres_qolip/paddons/actions.rs#L63) · [`FOR UPDATE`:111](../../../src/db/postgres_qolip/paddons/actions.rs#L111)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_qolip_archive_entries`](../db/part-08.md#db-100) | [`SELECT`:229](../../../src/db/postgres_qolip/paddons/actions.rs#L229) |
| [`mini_qolip_paddon_events`](../db/part-09.md#db-109) | [`INSERT`:39](../../../src/db/postgres_qolip/paddons/actions.rs#L39) |
| [`mini_qolip_paddon_members`](../db/part-09.md#db-111) | [`SELECT`:107](../../../src/db/postgres_qolip/paddons/actions.rs#L107) · [`INSERT`:165](../../../src/db/postgres_qolip/paddons/actions.rs#L165) · [`UPDATE`:175](../../../src/db/postgres_qolip/paddons/actions.rs#L175) |
| [`mini_qolip_paddons`](../db/part-09.md#db-112) | [`INSERT`:89](../../../src/db/postgres_qolip/paddons/actions.rs#L89) · [`SELECT`:111](../../../src/db/postgres_qolip/paddons/actions.rs#L111) · [`UPDATE`:131](../../../src/db/postgres_qolip/paddons/actions.rs#L131) |
| [`mini_qolip_storage_requests`](../db/part-10.md#db-122) | [`SELECT`:60](../../../src/db/postgres_qolip/paddons/actions.rs#L60) · [`INSERT`:71](../../../src/db/postgres_qolip/paddons/actions.rs#L71) |

## BR-QOLIP-013

[BR-QOLIP-013](../rules/qolip.md#br-qolip-013) Qolipga tegishli ma’lumot va fayl · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-013)

- **Ijrochi va qaytarish** Ma’lumot egasini o‘zgartirish faylni yangilashdan kelib chiqmaydi. Olib tashlash tanlovi ilovaga tegishli. Qolip yoki paddon tarkibi saqlanadi. Yangi yozuvda actor qayd etiladi.
- **Takror va parallel amal** Birinchi yozishda 0, keyingi yozishda mavjud revision talab qilinadi. Bir qiymatni takror eski versiya bilan yuborish avtomatik muvaffaqiyat emas. Matn va faylni bir vaqtda tahrirlash alohida sinovga muhtoj.
- **V2 konteksti** [`AppRoutes.qolipProducts`](../navigation.md#route-qolipproducts) · [`AppRoutes.qolipPaddons`](../navigation.md#route-qolippaddons) · [`AppRoutes.qolipArchive`](../navigation.md#route-qoliparchive)
- **So‘rov va qabul** [API-373](../http/part-16.md#api-373) `GET /v1/mobile/qolip/products/information` · [API-374](../http/part-16.md#api-374) `PUT /v1/mobile/qolip/products/information` · [API-375](../http/part-16.md#api-375) `GET /v1/mobile/qolip/products/information/attachment` · [API-360](../http/part-15.md#api-360) `GET /v1/mobile/qolip/paddons/information` · [API-361](../http/part-16.md#api-361) `PUT /v1/mobile/qolip/paddons/information` · [API-362](../http/part-16.md#api-362) `GET /v1/mobile/qolip/paddons/information/attachment` · [API-337](../http/part-15.md#api-337) `GET /v1/mobile/qolip/archive/paddons/information` · [API-338](../http/part-15.md#api-338) `PUT /v1/mobile/qolip/archive/paddons/information` · [API-339](../http/part-15.md#api-339) `GET /v1/mobile/qolip/archive/paddons/information/attachment`
- **ERP tekshiruvi** [`MAX_DETAILS_CHARS`:9](../../../src/core/qolip/product_information.rs#L9)
- **Tranzaksiya belgilari** [`ON CONFLICT`:119](../../../src/db/postgres_qolip/product_information.rs#L119)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_qolip_archive_paddon_information`](../db/part-08.md#db-101) | [`KEY`:34](../../../src/db/postgres_qolip/product_information.rs#L34) · [`INSERT`:116](../../../src/db/postgres_qolip/product_information.rs#L116) · [`UPDATE`:135](../../../src/db/postgres_qolip/product_information.rs#L135) |
| [`mini_qolip_paddon_information`](../db/part-09.md#db-110) | [`KEY`:28](../../../src/db/postgres_qolip/product_information.rs#L28) · [`INSERT`:116](../../../src/db/postgres_qolip/product_information.rs#L116) · [`UPDATE`:135](../../../src/db/postgres_qolip/product_information.rs#L135) |
| [`mini_qolip_product_information`](../db/part-09.md#db-113) | [`KEY`:22](../../../src/db/postgres_qolip/product_information.rs#L22) · [`INSERT`:116](../../../src/db/postgres_qolip/product_information.rs#L116) · [`UPDATE`:135](../../../src/db/postgres_qolip/product_information.rs#L135) |

## BR-QOLIP-014

[BR-QOLIP-014](../rules/qolip.md#br-qolip-014) Qolip metrajini yuritish · ERP asosiy · [Test](../coverage/qolip.md#br-qolip-014)

- **Ijrochi va qaytarish** Hissa o‘sha paytdagi chiqish, fizik qolip kodi va siklga bog‘lanadi. Keyingi operatorning Resume qilishi eski hissani unga o‘tkazmaydi. Correction eski sikldagi hissani o‘zgartiradi.
- **Takror va parallel amal** Bir batchning oddiy qayta saqlanishi ikkinchi hissa bermaydi. Tuzatishda eski metr bilan yangi metr orasidagi farq ishlatiladi. Rework qaytishi bilan bir vaqtdagi tuzatishda ikki tranzaksiyaning natijasi amalda sinalmagan.
- **V2 konteksti** [`AppRoutes.qolipProducts`](../navigation.md#route-qolipproducts) · [`AppRoutes.qolipReworks`](../navigation.md#route-qolipreworks)
- **So‘rov va qabul** [API-355](../http/part-15.md#api-355) `GET /v1/mobile/qolip/mileage` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action` · [API-132](../http/part-06.md#api-132) `POST /v1/mobile/admin/production-maps/progress-qr/correct` · [API-378](../http/part-16.md#api-378) `POST /v1/mobile/qolip/reworks/return`
- **ERP tekshiruvi** [`mileage`:9](../../../src/http/handlers/qolip/mileage.rs#L9)
- **Tranzaksiya belgilari** [`FOR UPDATE`:138](../../../src/db/postgres_qolip/mileage.rs#L138) · [`ON CONFLICT`:285](../../../src/db/postgres_qolip/mileage.rs#L285)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:161](../../../src/db/postgres_qolip/mileage.rs#L161) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:138](../../../src/db/postgres_qolip/mileage.rs#L138) |
| [`mini_qolip_mileage_contributions`](../db/part-09.md#db-106) | [`INSERT`:280](../../../src/db/postgres_qolip/mileage.rs#L280) · [`SELECT`:334](../../../src/db/postgres_qolip/mileage.rs#L334) · [`UPDATE`:368](../../../src/db/postgres_qolip/mileage.rs#L368) |
| [`mini_qolip_mileage_cycles`](../db/part-09.md#db-107) | [`SELECT`:36](../../../src/db/postgres_qolip/mileage.rs#L36) · [`UPDATE`:49](../../../src/db/postgres_qolip/mileage.rs#L49) · [`INSERT`:58](../../../src/db/postgres_qolip/mileage.rs#L58) |
