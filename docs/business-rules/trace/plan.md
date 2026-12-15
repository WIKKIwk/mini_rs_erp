# Hisob andozasi va birgalikdagi bosma · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-plan) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/plan.md) · [Kirish va SQL](../trace/plan.md) · [Sinovlar](../coverage/plan.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-PLAN-001

[BR-PLAN-001](../rules/plan.md#br-plan-001) Hisob andozasini o‘qish va qayta ishlatish · ERP asosiy · [Test](../coverage/plan.md#br-plan-001)

- **Ijrochi va qaytarish** Bir xil andoza turli rolda ko‘rinishi mumkin. O‘qish eski egani almashtirmaydi. Yozish va o‘chirish filtrlari [BR-PLAN-002](../rules/plan.md#br-plan-002) · [BR-PLAN-003](../rules/plan.md#br-plan-003) da.
- **Takror va parallel amal** Avval ko‘ringan andozaning manba xaritasi olib tashlansa qayta ishlatish natijasi o‘zgarishi mumkin. Parallel boshqa akkaunt javobi V2 keshini almashtirmasligi kerak.
- **V2 konteksti** [`AppRoutes.adminCalculateOrders`](../navigation.md#route-admincalculateorders)
- **V2 holati yoki taqdimot** [`_loadArchive`:95](../../../../accord_mobile_v2/lib/src/features/production/state/calculate_order_store.dart#L95)
- **So‘rov va qabul** [API-235](../http/part-10.md#api-235) `GET /v1/mobile/calculate/orders`
- **ERP tekshiruvi** [`calculate_orders_route`:70](../../../src/http/handlers/calculate.rs#L70) · [`authorize_calculate_admin`:296](../../../src/http/handlers/calculate.rs#L296) · [`principal_owner_key`:323](../../../src/http/handlers/calculate.rs#L323)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:132](../../../src/db/postgres_calculate_order.rs#L132) |
| [`mini_order_creation_receipts`](../db/part-04.md#db-050) | [`SELECT`:10](../../../src/db/postgres_calculate_order_parts/reusable_order_snapshot.sql#L10) |
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:4](../../../src/db/postgres_calculate_order_parts/reusable_order_snapshot.sql#L4) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:139](../../../src/db/postgres_calculate_order.rs#L139) |
| [`mini_production_order_creators`](../db/part-08.md#db-094) | [`SELECT`:7](../../../src/db/postgres_calculate_order_parts/reusable_order_snapshot.sql#L7) |
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`SELECT`:108](../../../src/db/postgres_calculate_order.rs#L108) |

**Boshqa murojaatlar** [BR-MAP-015](../rules/map.md#br-map-015) · [BR-PLAN-003](../rules/plan.md#br-plan-003) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## BR-PLAN-002

[BR-PLAN-002](../rules/plan.md#br-plan-002) Tezkor andozani saqlash · ERP asosiy · [Test](../coverage/plan.md#br-plan-002)

- **Ijrochi va qaytarish** Ruxsatli boshqa ijrochi o‘zgartirsa ham saqlangan owner va variant qoladi. Bekor qilishga teng umumiy undo topilmadi. [BR-PLAN-003](../rules/plan.md#br-plan-003) alohida amal.
- **Takror va parallel amal** Bir so‘rovchi kalitida advisory lock bor. Ikkita turli brigader bir egadagi yozuvni tahrirlasa ikkalasi uchun bitta umumiy qulf yoki versiya orqali nizo aniqlanishiga dalil yetarli emas.
- **V2 konteksti** [`AppRoutes.adminCalculate`](../navigation.md#route-admincalculate)
- **V2 holati yoki taqdimot** [`upsert`:117](../../../../accord_mobile_v2/lib/src/features/production/state/calculate_order_store.dart#L117)
- **So‘rov va qabul** [API-236](../http/part-10.md#api-236) `POST /v1/mobile/calculate/orders`
- **ERP tekshiruvi** [`template_owner_can_write`:132](../../../src/core/calculate_orders.rs#L132) · [`checked_template_identity`:142](../../../src/core/calculate_orders.rs#L142) · [`validate_template`:246](../../../src/core/calculate_orders.rs#L246)
- **Tranzaksiya belgilari** [`PG_ADVISORY_XACT_LOCK`:312](../../../src/db/postgres_calculate_order.rs#L312) · [`ON CONFLICT`:343](../../../src/db/postgres_calculate_order.rs#L343)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`INSERT`:339](../../../src/db/postgres_calculate_order.rs#L339) · [`SELECT`:8](../../../src/db/postgres_calculate_order_parts/resolve_template_identity_tx.rs#L8) |

**Boshqa murojaatlar** [BR-PLAN-003](../rules/plan.md#br-plan-003) · [BR-PLAN-004](../rules/plan.md#br-plan-004) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)

## BR-PLAN-003

[BR-PLAN-003](../rules/plan.md#br-plan-003) Tezkor andozani o‘chirish · ERP asosiy · [Test](../coverage/plan.md#br-plan-003)

- **Ijrochi va qaytarish** O‘zgalar yozuvini o‘chirish uchun rol kesimi ishlaydi. O‘chirish buyurtmani qaytarmaydi va oldingi andoza tarixini tiklamaydi.
- **Takror va parallel amal** Takror DELETE nol satr bilan tugashi mumkin. UI dan yo‘qolishi store da nechta yozuv ketganini isbotlamaydi. Parallel tahrirdan keyin ro‘yxat qayta o‘qiladi. [BR-PLAN-001](../rules/plan.md#br-plan-001)
- **V2 konteksti** [`AppRoutes.adminCalculateOrders`](../navigation.md#route-admincalculateorders)
- **V2 holati yoki taqdimot** [`delete`:149](../../../../accord_mobile_v2/lib/src/features/production/state/calculate_order_store.dart#L149)
- **So‘rov va qabul** [API-237](../http/part-10.md#api-237) `POST /v1/mobile/calculate/orders/delete`
- **ERP tekshiruvi** [`calculate_order_delete_route`:156](../../../src/http/handlers/calculate.rs#L156) · [`allows`:109](../../../src/http/router/mobile/sales.rs#L109)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`DELETE`:195](../../../src/db/postgres_calculate_order.rs#L195) |

## BR-PLAN-004

[BR-PLAN-004](../rules/plan.md#br-plan-004) Hisob rasmini saqlash va ko‘rish · ERP asosiy · [Test](../coverage/plan.md#br-plan-004)

- **Ijrochi va qaytarish** Rasmni ko‘rgan brigader yoki sotuvchiga egalik o‘tmaydi. Rasm yuklashni andozani almashtirishdan ajrating. [BR-PLAN-002](../rules/plan.md#br-plan-002).
- **Takror va parallel amal** Bir rasm ikki marta yuklansa ikki ID chiqishi mumkin. Yuklash va andozani saqlash orasida uzilish bo‘lsa rasmning o‘zi andozaga bog‘langanini bildirmaydi.
- **V2 konteksti** [`AppRoutes.adminCalculate`](../navigation.md#route-admincalculate)
- **So‘rov va qabul** [API-238](../http/part-10.md#api-238) `POST /v1/mobile/calculate/orders/image` · [API-239](../http/part-10.md#api-239) `GET /v1/mobile/calculate/orders/image/view`
- **ERP tekshiruvi** [`calculate_order_image_upload_route`:180](../../../src/http/handlers/calculate.rs#L180) · [`calculate_order_image_view_route`:254](../../../src/http/handlers/calculate.rs#L254) · [`optimize_order_image_for_store`:89](../../../src/http/handlers/calculate_image.rs#L89)
- **Tranzaksiya belgilari** [`ON CONFLICT`:221](../../../src/db/postgres_calculate_order.rs#L221)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_quick_order_images`](../db/part-10.md#db-128) | [`INSERT`:218](../../../src/db/postgres_calculate_order.rs#L218) · [`SELECT`:247](../../../src/db/postgres_calculate_order.rs#L247) |
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`SELECT`:254](../../../src/db/postgres_calculate_order.rs#L254) |

**Boshqa murojaatlar** [BR-CATALOG-008](../rules/catalog.md#br-catalog-008)

## BR-PLAN-005

[BR-PLAN-005](../rules/plan.md#br-plan-005) Ko‘p mahsulotli kadrni hisoblash · ERP + V2 · [Test](../coverage/plan.md#br-plan-005)

- **Ijrochi va qaytarish** Hisob xodimga bog‘liq emas. Mijozga mahsulot bog‘langanini darhol talab qiladigan yo‘llar alohida. Qayta hisoblash eski kadr yozuvini o‘chirmaydi. [BR-PLAN-006](../rules/plan.md#br-plan-006) · [BR-PLAN-008](../rules/plan.md#br-plan-008).
- **Takror va parallel amal** Bir xil tartib va sonlar bir xil en beradi. Parallel katalog o‘zgarishi komponentning keyingi tekshiruvdan o‘tishiga ta’sir qiladi. En tengligi fizik tartib bir xil degani emas.
- **V2 konteksti** [`AppRoutes.adminCalculate`](../navigation.md#route-admincalculate)
- **V2 holati yoki taqdimot** [`widthMm`:16](../../../../accord_mobile_v2/lib/src/core/models/order_product.dart#L16)
- **So‘rov va qabul** [API-236](../http/part-10.md#api-236) `POST /v1/mobile/calculate/orders` · [API-162](../http/part-07.md#api-162) `PUT /v1/mobile/admin/production-maps/with-order` · [API-072](../http/part-03.md#api-072) `POST /v1/mobile/admin/production-maps/auto-open` · [API-019](../http/part-01.md#api-019) `POST /v1/mobile/admin/combos`
- **ERP tekshiruvi** [`validate_products`:29](../../../src/core/order_layout.rs#L29) · [`useful_width`:65](../../../src/core/order_layout.rs#L65) · [`group_widths`:104](../../../src/core/order_layout.rs#L104) · [`validate_template`:283](../../../src/core/calculate_orders.rs#L283)

**Boshqa murojaatlar** [BR-PLAN-002](../rules/plan.md#br-plan-002) · [BR-PLAN-009](../rules/plan.md#br-plan-009) · [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) · [BR-CATALOG-003](../rules/catalog.md#br-catalog-003) · [BR-CATALOG-009](../rules/catalog.md#br-catalog-009)

## BR-PLAN-006

[BR-PLAN-006](../rules/plan.md#br-plan-006) Combo yaratish yoki yangi revision ochish · ERP asosiy · [Test](../coverage/plan.md#br-plan-006)

- **Ijrochi va qaytarish** Yangi vakolatli muallif ham mijoz, nom, master va komponentni tekshirtiradi. Oldingi revisionni qayta yozish o‘rniga mos revision qaytadi yoki yangi variant saqlanadi.
- **Takror va parallel amal** Mijoz va nom bo‘yicha qulflanganda bir xil maket qayta topiladi. Boshqa fizik variant uchun master ID kerak. Ikki bir xil yaratishda alohida yangi revision sanash asoslanmagan.
- **V2 konteksti** [`AppRoutes.adminCalculate`](../navigation.md#route-admincalculate)
- **So‘rov va qabul** [API-019](../http/part-01.md#api-019) `POST /v1/mobile/admin/combos`
- **ERP tekshiruvi** [`normalize_name`:39](../../../src/core/combo.rs#L39) · [`layout_fingerprint`:49](../../../src/core/combo.rs#L49)
- **Tranzaksiya belgilari** [`BEGIN`:38](../../../src/db/postgres_combo.rs#L38) · [`PG_ADVISORY_XACT_LOCK`:41](../../../src/db/postgres_combo.rs#L41) · [`COMMIT`:98](../../../src/db/postgres_combo.rs#L98) · [`FOR SHARE`:53](../../../src/db/postgres_combo/validation.rs#L53) · [`ON CONFLICT`:31](../../../src/db/postgres_combo/writes.rs#L31)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_combo_masters`](../db/part-02.md#db-020) | [`SELECT`:63](../../../src/db/postgres_combo.rs#L63) · [`INSERT`:110](../../../src/db/postgres_combo.rs#L110) |
| [`mini_combo_revisions`](../db/part-02.md#db-021) | [`SELECT`:87](../../../src/db/postgres_combo.rs#L87) · [`INSERT`:55](../../../src/db/postgres_combo/writes.rs#L55) |
| [`mini_customer_items`](../db/part-02.md#db-022) | [`SELECT`:73](../../../src/db/postgres_combo/validation.rs#L73) · [`INSERT`:68](../../../src/db/postgres_combo/writes.rs#L68) |
| [`mini_customers`](../db/part-02.md#db-023) | [`SELECT`:37](../../../src/db/postgres_combo/validation.rs#L37) |
| [`mini_item_groups`](../db/part-03.md#db-037) | [`SELECT`:69](../../../src/db/postgres_combo/validation.rs#L69) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:53](../../../src/db/postgres_combo/validation.rs#L53) · [`INSERT`:30](../../../src/db/postgres_combo/writes.rs#L30) |

**Boshqa murojaatlar** [BR-PLAN-007](../rules/plan.md#br-plan-007)

## BR-PLAN-007

[BR-PLAN-007](../rules/plan.md#br-plan-007) Combo tafsilotini olish · ERP asosiy · [Test](../coverage/plan.md#br-plan-007)

- **Ijrochi va qaytarish** Qolip ombori bilan chegaralangan ko‘rish orderning yopiq maydonlarini tahrirlashga yetmaydi. Bu o‘qish aktiv revisionni almashtirmaydi.
- **Takror va parallel amal** Boshqa qurilma yangi revision yaratishi mumkin. Olingan ko‘rinish keyingi orderda reference tekshiruvini bekor qilmaydi. [BR-PLAN-008](../rules/plan.md#br-plan-008)
- **V2 konteksti** [`AppRoutes.adminCalculate`](../navigation.md#route-admincalculate) · [`AppRoutes.qolipProducts`](../navigation.md#route-qolipproducts)
- **So‘rov va qabul** [API-018](../http/part-01.md#api-018) `GET /v1/mobile/admin/combos`
- **ERP tekshiruvi** [`combos`:139](../../../src/http/handlers/admin/combos.rs#L139) · [`tooling_template`:205](../../../src/http/handlers/admin/combos.rs#L205)
- **Tranzaksiya belgilari** [`BEGIN`:137](../../../src/db/postgres_combo.rs#L137) · [`COMMIT`:139](../../../src/db/postgres_combo.rs#L139)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_combo_revisions`](../db/part-02.md#db-021) | [`SELECT`:171](../../../src/db/postgres_combo.rs#L171) |

## BR-PLAN-008

[BR-PLAN-008](../rules/plan.md#br-plan-008) Combo bilan orderni tekshirish · ERP asosiy · [Test](../coverage/plan.md#br-plan-008)

- **Ijrochi va qaytarish** Order yaratuvchisi yoki tahrirlovchi saqlangan fizik maketni oddiy map orqali o‘zgartira olmaydi. Avvalgi Combo ni buzib o‘zgartirish uchun yo‘l topilmadi. [BR-PLAN-006](../rules/plan.md#br-plan-006).
- **Takror va parallel amal** Saqlashda SKU, mijoz va fingerprint yana tekshiriladi. Bir vaqtning o‘zida katalog yoki mijoz bog‘lanishi o‘zgarsa eski tanlovni qabul qilish kafolati yo‘q.
- **V2 konteksti** [`AppRoutes.adminProductionMapTest`](../navigation.md#route-adminproductionmaptest)
- **V2 holati yoki taqdimot** [`ProductionComboReference`:3](../../../../accord_mobile_v2/lib/src/core/models/production_combo.dart#L3)
- **So‘rov va qabul** [API-236](../http/part-10.md#api-236) `POST /v1/mobile/calculate/orders` · [API-162](../http/part-07.md#api-162) `PUT /v1/mobile/admin/production-maps/with-order` · [API-069](../http/part-03.md#api-069) `PUT /v1/mobile/admin/production-maps`
- **ERP tekshiruvi** [`validate_reference`:103](../../../src/core/combo.rs#L103)
- **Tranzaksiya belgilari** [`BEGIN`:145](../../../src/db/postgres_combo.rs#L145) · [`COMMIT`:162](../../../src/db/postgres_combo.rs#L162)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_combo_revisions`](../db/part-02.md#db-021) | [`SELECT`:18](../../../src/db/postgres_combo/validation.rs#L18) |

**Boshqa murojaatlar** [BR-MAP-002](../rules/map.md#br-map-002) · [BR-MAP-006](../rules/map.md#br-map-006) · [BR-PLAN-002](../rules/plan.md#br-plan-002) · [BR-CATALOG-003](../rules/catalog.md#br-catalog-003)

## BR-PLAN-009

[BR-PLAN-009](../rules/plan.md#br-plan-009) Bosma tomonini andozadan eslash · ERP alohida · [Test](../coverage/plan.md#br-plan-009)

- **Ijrochi va qaytarish** Mos kalit bo‘yicha shu ma’lumotdan boshqa xodim foydalanishi mumkin. Qiymatni o‘qish master tanlovini o‘zgartirmaydi. False ni bo‘sh qiymat deb o‘chirib yuborish mumkin emas.
- **Takror va parallel amal** Kalit bo‘yicha yozuv yangilanadi. O‘qishning o‘zi yangi yozuv qo‘shmaydi. Bir kalitga turli tomonni bir vaqtda yozishdagi yakuniy ustuvorlik amalda tekshirilmagan.
- **V2 konteksti** [`AppRoutes.adminCalculate`](../navigation.md#route-admincalculate)
- **So‘rov va qabul** [API-240](../http/part-10.md#api-240) `POST /v1/mobile/calculate/print-side`
- **V2 yo‘li tasdiqlanmagan** [API-240](../http/part-10.md#api-240)
- **ERP tekshiruvi** [`print_side_layout_key`:76](../../../src/core/mini_orders.rs#L76)
- **Tranzaksiya belgilari** [`ON CONFLICT`:94](../../../src/db/postgres_mini_order.rs#L94) · [`FOR UPDATE`:14](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L14) · [`BEGIN`:8](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L8) · [`COMMIT`:31](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L31)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_print_side_preferences`](../db/part-05.md#db-055) | [`INSERT`:93](../../../src/db/postgres_mini_order.rs#L93) · [`SELECT`:111](../../../src/db/postgres_mini_order.rs#L111) · [`DDL`:1](../../../migrations/postgres/0194_order_print_side_preferences.sql#L1) |
| [`mini_order_products`](../db/part-05.md#db-056) | [`DELETE`:114](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L114) · [`INSERT`:123](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L123) |
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:124](../../../src/db/postgres_mini_order.rs#L124) · [`INSERT`:48](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L48) · [`UPDATE`:97](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L97) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:124](../../../src/db/postgres_mini_order.rs#L124) · [`UPDATE`:186](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L186) |
