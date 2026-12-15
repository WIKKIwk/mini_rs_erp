# Miqdor va hisob · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-calc) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/calc.md) · [Kirish va SQL](../trace/calc.md) · [Sinovlar](../coverage/calc.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-CALC-001

[BR-CALC-001](../rules/calc.md#br-calc-001) Rulon netto va qoldiq · ERP asosiy · [Test](../coverage/calc.md#br-calc-001)

- **Ijrochi va qaytarish** Hisob egasi tegishli batch yoki hisobot. Xodim almashsa saqlangan tara siyosati saqlanadi. Qoldiq qaytarish [BR-WIP-006](../rules/wip.md#br-wip-006), chiqishni tuzatish [BR-QR-003](../rules/qr.md#br-qr-003) orqali alohida tekshiriladi.
- **Takror va parallel amal** Ayni gross, tara va siyosatda hisob qaytariladi, yozuv yaratilmaydi. Parallel correction tugasa keyingi SQL natijasi o‘zgarishi mumkin. Nomukammal tarixni nolga tenglashtirmang.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_weightUnits`:23](../../../../accord_mobile_v2/lib/src/features/shared/logic/wip_weights.dart#L23)
- **So‘rov va qabul** [API-112](../http/part-05.md#api-112) `GET /v1/mobile/admin/production-maps/output-stats` · [API-091](../http/part-04.md#api-091) `POST /v1/mobile/admin/production-maps/layer-remainders`
- **V2 yo‘li tasdiqlanmagan** [API-112](../http/part-05.md#api-112)
- **ERP tekshiruvi** [`includes_bobina_in_output_net`:78](../../../src/core/production_map/catalog/definition.rs#L78) · [`layer_remainder_meter`:248](../../../src/core/production_map/layer_remainder.rs#L248)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_progress_batch_corrections`](../db/part-08.md#db-096) | [`SELECT`:28](../../../src/db/postgres_production_map/output_stats.sql#L28) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:8](../../../src/db/postgres_production_map/output_stats.sql#L8) |

**Boshqa murojaatlar** [BR-RUN-007](../rules/run.md#br-run-007) · [BR-QR-003](../rules/qr.md#br-qr-003) · [BR-REZKA-004](../rules/rezka.md#br-rezka-004) · [BR-HISTORY-006](../rules/history.md#br-history-006) · [BR-PADDON-009](../rules/paddon.md#br-paddon-009) · [BR-BATCH-008](../rules/batch.md#br-batch-008)

## BR-CALC-002

[BR-CALC-002](../rules/calc.md#br-calc-002) Buyurtma metrajini hisoblash · ERP asosiy · [Test](../coverage/calc.md#br-calc-002)

- **Ijrochi va qaytarish** Hisoblash huquqi saqlash huquqini bermaydi. Boshqa foydalanuvchida ham ayni formulalar, ammo katalog, mahsulot va saqlanadigan andoza ruxsatlari alohida. [BR-PLAN-001](../rules/plan.md#br-plan-001) · [BR-MAP-006](../rules/map.md#br-map-006).
- **Takror va parallel amal** Bir xil kirish va bir xil katalogda natija qayta hisoblanadi. Material yoki variant parallel tahrir qilinsa keyingi hisob farq qilishi mumkin. Bu so‘rov buyurtmani band qilmaydi.
- **V2 konteksti** [`AppRoutes.adminCalculate`](../navigation.md#route-admincalculate)
- **So‘rov va qabul** [API-234](../http/part-10.md#api-234) `POST /v1/mobile/calculate`
- **ERP tekshiruvi** [`DEFAULT_EDGE_ALLOWANCE_MM`:19](../../../src/core/formula.rs#L19) · [`calculate_with_material_catalog`:36](../../../src/core/formula/calculation.rs#L36) · [`production_lengths`:155](../../../src/core/formula/calculation.rs#L155) · [`derive_width_mm`:200](../../../src/core/formula/calculation.rs#L200)

**Boshqa murojaatlar** [BR-MAP-009](../rules/map.md#br-map-009) · [BR-MAP-016](../rules/map.md#br-map-016) · [BR-MATERIAL-008](../rules/material.md#br-material-008) · [BR-CALC-004](../rules/calc.md#br-calc-004) · [BR-CALC-006](../rules/calc.md#br-calc-006) · [BR-PLAN-005](../rules/plan.md#br-plan-005)

## BR-CALC-003

[BR-CALC-003](../rules/calc.md#br-calc-003) Qatlam variantini tanlash · ERP asosiy · [Test](../coverage/calc.md#br-calc-003)

- **Ijrochi va qaytarish** Variantni aniqlashda rol o‘rniga mos skanlar va qatlam ma’lumotlari olinadi. Xodim almashuvi mavjud o‘lchov tarixini bekor qilmaydi. Qatlamni almashtirish [BR-MATERIAL-008](../rules/material.md#br-material-008).
- **Takror va parallel amal** Takror hisob bir xil skanlar bilan shu tanlovga keladi. Yangi o‘lchov qo‘shilganda amaldagi sarf taxmini o‘zgarishi mumkin. Bir nechta mos kelmagan skan bilan rejani majburiy yangilamaydi.
- **V2 konteksti** [`AppRoutes.adminCalculate`](../navigation.md#route-admincalculate)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action` · [API-245](../http/part-11.md#api-245) `GET /v1/mobile/layer-roll-readings`
- **ERP tekshiruvi** [`select_planned_layers_from_scans`:17](../../../src/core/formula/scan_plan.rs#L17) · [`estimate`:47](../../../src/core/formula/runtime_mix.rs#L47) · [`estimate`:75](../../../src/core/formula/runtime_mix.rs#L75)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:225](../../../src/db/postgres_production_map/layer_roll_readings.rs#L225) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:225](../../../src/db/postgres_production_map/layer_roll_readings.rs#L225) |

**Boshqa murojaatlar** [BR-CALC-006](../rules/calc.md#br-calc-006)

## BR-CALC-004

[BR-CALC-004](../rules/calc.md#br-calc-004) V2 andozani topish · V2 · [Test](../coverage/calc.md#br-calc-004)

- **Ijrochi va qaytarish** Andoza ro‘yxati va mavjud xarita bilan ishlaydigan V2 tanlovi. Boshqa foydalanuvchining ruxsatini tekshirmaydi. Formadan chiqish saqlangan mahsulotni tahrirlamaydi.
- **Takror va parallel amal** Kesh va serverdagi andozalar farqlansa mahalliy moslik qayta yuklanganda o‘zgarishi mumkin. Parallel tahrirga qarshi qulf bu tanlovga tegishli emas.
- **V2 konteksti** [`AppRoutes.adminCalculateOrders`](../navigation.md#route-admincalculateorders)
- **V2 holati yoki taqdimot** [`productionOrderKg`:18](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L18) · [`orderTemplateForMap`:34](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L34) · [`orderTemplateForMap`:62](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L62) · [`baseLengthRequest`:85](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L85)
- **So‘rov va qabul** [API-234](../http/part-10.md#api-234) `POST /v1/mobile/calculate`

**Boshqa murojaatlar** [BR-CALC-007](../rules/calc.md#br-calc-007) · [BR-PLAN-001](../rules/plan.md#br-plan-001)

## BR-CALC-005

[BR-CALC-005](../rules/calc.md#br-calc-005) Yakun metrikalarini tekshirish · ERP asosiy · [Test](../coverage/calc.md#br-calc-005)

- **Ijrochi va qaytarish** Kirim turi uskunaning jarayoni, amali va yakuniy bosqichga qarab tanlanadi. Rol almashgani uchun musbat qiymat va nol istisnosi o‘zgarmaydi. Qayta ochish [BR-CLOSE-002](../rules/close.md#br-close-002).
- **Takror va parallel amal** Bir xil metrikalar ayni kontekstda bir xil tekshiriladi. Tekshiruvning o‘zi yangi chiqish yozmaydi. Takroriy yakun natijasi [BR-RUN-007](../rules/run.md#br-run-007) · [BR-REZKA-002](../rules/rezka.md#br-rezka-002) dagi joriy holatga bog‘liq.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`reported_waste_kg`:63](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L63) · [`validated_progress_metrics`:90](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L90) · [`validated_progress_metrics`:143](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L143) · [`validate_progress_metrics`:271](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L271)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_progress_events`](../db/part-05.md#db-057) | [`DDL`:339](../../../migrations/postgres/0001_mini_erp_foundation.sql#L339) |

**Boshqa murojaatlar** [BR-PAUSE-001](../rules/pause.md#br-pause-001) · [BR-PAINT-002](../rules/paint.md#br-paint-002)

## BR-CALC-006

[BR-CALC-006](../rules/calc.md#br-calc-006) Hisob materiali va variantini saqlash · ERP asosiy · [Test](../coverage/calc.md#br-calc-006)

- **Ijrochi va qaytarish** O‘qish vakolati bilan boshqa shaxs saqlay olmaydi. Tuzatish uchun ID bilan yangi upsert kerak. Sinxronlangan katalog elementi va hisob materiali ikki alohida yozuv.
- **Takror va parallel amal** Bo‘sh ID ga vaqt asosida ID beriladi. Bir xil nom avtomatik takror kafolati emas. PG da saqlash va qayta tartiblash bir jadvalga SHARE ROW EXCLUSIVE qulfi oladi. Katalogdagi oldingi o‘zgarish bu qulfga kirmaydi.
- **V2 konteksti** [`AppRoutes.adminCalculateMaterials`](../navigation.md#route-admincalculatematerials)
- **So‘rov va qabul** [API-014](../http/part-01.md#api-014) `GET /v1/mobile/admin/calculate-materials` · [API-015](../http/part-01.md#api-015) `PUT /v1/mobile/admin/calculate-materials`
- **ERP tekshiruvi** [`normalize_material`:146](../../../src/core/calculate_materials_parts/part_01.rs#L146) · [`ensure_unique_name`:234](../../../src/core/calculate_materials_parts/part_01.rs#L234) · [`normalize_material`:212](../../../src/core/calculate_materials_parts/part_01.rs#L212)
- **Tranzaksiya belgilari** [`BEGIN`:88](../../../src/db/postgres_calculate_material.rs#L88) · [`COMMIT`:105](../../../src/db/postgres_calculate_material.rs#L105) · [`ON CONFLICT`:55](../../../src/db/postgres_calculate_material.rs#L55) · [`SHARE ROW EXCLUSIVE`:93](../../../src/db/postgres_calculate_material.rs#L93)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_calculate_materials`](../db/part-02.md#db-015) | [`INSERT`:52](../../../src/db/postgres_calculate_material.rs#L52) |

## BR-CALC-007

[BR-CALC-007](../rules/calc.md#br-calc-007) Hisob materiallarini tartiblash · ERP asosiy · [Test](../coverage/calc.md#br-calc-007)

- **Ijrochi va qaytarish** Brigaderga ayni tartiblash va materialning o‘zini o‘zgartirish vakolatlari turlicha. Oldingi tartibni qaytarish uchun amaldagi faol ID lar bilan yana yoziladi.
- **Takror va parallel amal** PG da tartiblash va tahrir bitta jadval qulfi bilan ketma-ketlashadi. Qulf olingach ro‘yxat qayta o‘qiladi. Tarkib o‘zgarmasa keyinroq kelgan to‘liq tartib avvalgisini almashtirishi mumkin.
- **V2 konteksti** [`AppRoutes.adminCalculateMaterials`](../navigation.md#route-admincalculatematerials)
- **So‘rov va qabul** [API-016](../http/part-01.md#api-016) `PUT /v1/mobile/admin/calculate-materials/sequence`
- **ERP tekshiruvi** [`reorder_calculate_materials`:407](../../../src/core/calculate_materials_parts/part_01.rs#L407) · [`principal_has_admin_workspace_access`:92](../../../src/core/admin/service/roles.rs#L92)
- **Tranzaksiya belgilari** [`BEGIN`:117](../../../src/db/postgres_calculate_material.rs#L117) · [`COMMIT`:128](../../../src/db/postgres_calculate_material.rs#L128) · [`ON CONFLICT`:55](../../../src/db/postgres_calculate_material.rs#L55) · [`SHARE ROW EXCLUSIVE`:120](../../../src/db/postgres_calculate_material.rs#L120)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_calculate_materials`](../db/part-02.md#db-015) | [`INSERT`:52](../../../src/db/postgres_calculate_material.rs#L52) |
