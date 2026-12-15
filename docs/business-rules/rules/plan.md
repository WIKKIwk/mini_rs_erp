# Hisob andozasi va birgalikdagi bosma

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-plan) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/plan.md) · [Kirish va SQL](../trace/plan.md) · [Sinovlar](../coverage/plan.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-PLAN-001

**Hisob andozasini o‘qish va qayta ishlatish** — mahsulotga mos avvalgi hisobni olish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`GET /v1/mobile/calculate/orders`](../http/part-10.md#api-235)
- **Shart va natija** Admin ish maydoni, ProductionMapManage, ProductionOrderCreate yoki ProductionOrderEdit. Kalit rol va ref dan. Ro‘yxatda o‘zinikiga qo‘shimcha admin uchun telegram va brigader, brigader uchun admin, telegram va boshqa brigader, sales_manager uchun admin andozalari ko‘rinadi.
- **Rad va istisno** item_code parametri mavjud bo‘lib bo‘sh bo‘lsa rad. Qayta ishlatishda ixtiyoriy customer_ref, exclude_id va manba xaritasi hali mavjudligi tekshiriladi. Avval mos andoza, bo‘lmasa oldingi order snapshoti.
- **Ta’sir va saqlanadigan holat** PostgreSQL ro‘yxati yakka mahsulotning eskirgan nomini ustundan tiklaydi. from_order tasvir yo‘lini o‘zgartiradi. V2 akkaunt o‘zgarganida eski javob bilan keshni almashtirmaydi.
- **ERP** [`src/http/handlers/calculate.rs:70`](../../../src/http/handlers/calculate.rs#L70) `calculate_orders_route` · [`src/http/handlers/calculate.rs:296`](../../../src/http/handlers/calculate.rs#L296) `authorize_calculate_admin` · [`src/http/handlers/calculate.rs:323`](../../../src/http/handlers/calculate.rs#L323) `principal_owner_key`
- **V2** [`lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart:198`](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L198) `calculateOrderTemplates` · [`lib/src/features/production/state/calculate_order_store.dart:95`](../../../../accord_mobile_v2/lib/src/features/production/state/calculate_order_store.dart#L95) `_loadArchive`
- **Saqlash** [`src/db/postgres_calculate_order.rs:93`](../../../src/db/postgres_calculate_order.rs#L93) `list` · [`src/db/postgres_calculate_order.rs:124`](../../../src/db/postgres_calculate_order.rs#L124) `reusable_calculation` · [`src/db/postgres_calculate_order_parts/reusable_order_snapshot.sql:4`](../../../src/db/postgres_calculate_order_parts/reusable_order_snapshot.sql#L4) `mini_orders`
- **Tekshiruv** **ERP** [`calculate_orders_round_trip_on_server_without_kg`:201](../../../src/http/calculate_route_tests.rs#L201) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/plan.md#br-plan-001) · [Iz](../trace/plan.md#br-plan-001)
- **O‘zgarish ta’siri** [BR-CALC-004](../rules/calc.md#br-calc-004) V2 andozani topish · [BR-PLAN-002](../rules/plan.md#br-plan-002) Tezkor andozani saqlash · [BR-PLAN-004](../rules/plan.md#br-plan-004) Hisob rasmini saqlash va ko‘rish · [BR-ACCESS-006](../rules/access.md#br-access-006) Savdodan ishlab chiqarishga kirish

## BR-PLAN-002

**Tezkor andozani saqlash** — asl egani va mahsulot identifikatorini saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/calculate/orders`](../http/part-10.md#api-236)
- **Shart va natija** Hisobga kirish va yaroqli andoza. O‘zidan tashqari brigader admin, telegram va brigader yozuvini, admin esa brigader yozuvini yangilashi mumkin. Variant berilgan bo‘lsa id bilan mos. Bo‘sh code uchun Z- prefiksli kod.
- **Rad va istisno** Nom, mahsulot yoki qatlam materiali va mikron yetishmasa, val o‘lchami nomusbat, flexo_lak Metal usulisiz, eski source_map_id boshqa SKU bilan yoki ID va kod ikki boshqa yozuvni topsa rad. Ko‘rish huquqi yozishni kafolatlamaydi.
- **Ta’sir va saqlanadigan holat** PostgreSQL tranzaksiyasida so‘rovchi kaliti uchun advisory lock. Avvalgi owner va variant saqlanadi, bo‘sh bo‘lmagan item_code almashtirilmaydi. Payload va saved_at yangilanadi. Bu buyurtma ochmaydi. V2 javobni faqat mos akkauntga oladi.
- **ERP** [`src/http/handlers/calculate.rs:101`](../../../src/http/handlers/calculate.rs#L101) `calculate_orders_route` · [`src/core/calculate_orders.rs:132`](../../../src/core/calculate_orders.rs#L132) `template_owner_can_write` · [`src/core/calculate_orders.rs:142`](../../../src/core/calculate_orders.rs#L142) `checked_template_identity` · [`src/core/calculate_orders.rs:246`](../../../src/core/calculate_orders.rs#L246) `validate_template`
- **V2** [`lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart:301`](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L301) `upsertCalculateOrderTemplate` · [`lib/src/features/production/state/calculate_order_store.dart:117`](../../../../accord_mobile_v2/lib/src/features/production/state/calculate_order_store.dart#L117) `upsert`
- **Saqlash** [`src/db/postgres_calculate_order.rs:305`](../../../src/db/postgres_calculate_order.rs#L305) `upsert_template_tx` · [`src/db/postgres_calculate_order_parts/resolve_template_identity_tx.rs:8`](../../../src/db/postgres_calculate_order_parts/resolve_template_identity_tx.rs#L8) `resolve_template_identity_tx`
- **Tekshiruv** **ERP** [`calculate_orders_round_trip_on_server_without_kg`:201](../../../src/http/calculate_route_tests.rs#L201) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/plan.md#br-plan-002) · [Iz](../trace/plan.md#br-plan-002)
- **O‘zgarish ta’siri** [BR-PLAN-001](../rules/plan.md#br-plan-001) Hisob andozasini o‘qish va qayta ishlatish · [BR-PLAN-005](../rules/plan.md#br-plan-005) Ko‘p mahsulotli kadrni hisoblash · [BR-PLAN-008](../rules/plan.md#br-plan-008) Combo bilan orderni tekshirish · [BR-MAP-006](../rules/map.md#br-map-006) Buyurtma ochish

## BR-PLAN-003

**Tezkor andozani o‘chirish** — arxivdan maqsadli andozani olish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/calculate/orders/delete`](../http/part-10.md#api-237)
- **Shart va natija** Hisob huquqi va bo‘sh bo‘lmagan id. PostgreSQL o‘z yozuvini, admin uchun telegram va brigader, brigader uchun admin, telegram, brigader yozuvlarini ham o‘chiradi.
- **Rad va istisno** sales_manager uchun router POST delete ni rad qiladi. PostgreSQL filtriga ham admin andozasi kirmaydi. Ruxsatli mijoz noma’lum ID yuborganda affected rows tekshirilmaydi.
- **Ta’sir va saqlanadigan holat** Faqat mini_quick_order_templates bo‘yicha DELETE. Qayta yuborilganda nol satr ham Ok. V2 lokal ro‘yxatdan olib tashlaydi. Haqiqiy holat qayta yuklashda bilinadi.
- **ERP** [`src/http/handlers/calculate.rs:156`](../../../src/http/handlers/calculate.rs#L156) `calculate_order_delete_route` · [`src/http/router/mobile/sales.rs:109`](../../../src/http/router/mobile/sales.rs#L109) `allows`
- **V2** [`lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart:335`](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L335) `deleteCalculateOrderTemplate` · [`lib/src/features/production/state/calculate_order_store.dart:149`](../../../../accord_mobile_v2/lib/src/features/production/state/calculate_order_store.dart#L149) `delete`
- **Saqlash** [`src/db/postgres_calculate_order.rs:193`](../../../src/db/postgres_calculate_order.rs#L193) `delete`
- **Tekshiruv** **ERP** [`calculate_orders_round_trip_on_server_without_kg`:201](../../../src/http/calculate_route_tests.rs#L201) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/plan.md#br-plan-003) · [Iz](../trace/plan.md#br-plan-003)
- **O‘zgarish ta’siri** [BR-PLAN-001](../rules/plan.md#br-plan-001) Hisob andozasini o‘qish va qayta ishlatish · [BR-PLAN-002](../rules/plan.md#br-plan-002) Tezkor andozani saqlash

## BR-PLAN-004

**Hisob rasmini saqlash va ko‘rish** — andoza faylini mos egaga bog‘lash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/calculate/orders/image`](../http/part-10.md#api-238) · [`GET /v1/mobile/calculate/orders/image/view`](../http/part-10.md#api-239)
- **Shart va natija** Hisob huquqi. Bo‘sh bo‘lmagan 6 MiB gacha JPEG, PNG yoki WebP. O‘lcham, piksel va dekodlash tekshiruvidan so‘ng yangi image_id bilan WebP saqlanadi.
- **Rad va istisno** Buzuq fayl rad. PostgreSQL GET da egadan tashqari admin uchun telegram va brigader, brigader uchun umumiy arxiv ochiq. Sales uchun admin yoki brigader tasviri admin andozasi orqali bog‘langan bo‘lishi kerak.
- **Ta’sir va saqlanadigan holat** Takroriy yuklash yangi ID chiqaradi. Yirik rasm kichrayadi, kichigi kattalashmaydi. Order rasmi uchun boshqa yo‘l bor. Andozaga bog‘lash alohida amal.
- **ERP** [`src/http/handlers/calculate.rs:180`](../../../src/http/handlers/calculate.rs#L180) `calculate_order_image_upload_route` · [`src/http/handlers/calculate.rs:254`](../../../src/http/handlers/calculate.rs#L254) `calculate_order_image_view_route` · [`src/http/handlers/calculate_image.rs:89`](../../../src/http/handlers/calculate_image.rs#L89) `optimize_order_image_for_store`
- **V2** [`lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart:366`](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L366) `uploadCalculateOrderImage`
- **Saqlash** [`src/db/postgres_calculate_order.rs:211`](../../../src/db/postgres_calculate_order.rs#L211) `save_image` · [`src/db/postgres_calculate_order.rs:240`](../../../src/db/postgres_calculate_order.rs#L240) `get_image`
- **Tekshiruv** **ERP** [`calculate_order_image_upload_and_view_are_owner_scoped`:287](../../../src/http/calculate_route_tests.rs#L287) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/plan.md#br-plan-004) · [Iz](../trace/plan.md#br-plan-004)
- **O‘zgarish ta’siri** [BR-HISTORY-013](../rules/history.md#br-history-013) Buyurtma fotosini olish · [BR-PLAN-001](../rules/plan.md#br-plan-001) Hisob andozasini o‘qish va qayta ishlatish · [BR-PLAN-002](../rules/plan.md#br-plan-002) Tezkor andozani saqlash

## BR-PLAN-005

**Ko‘p mahsulotli kadrni hisoblash** — bosma va kesish tartibini yo‘qotmaslik. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/calculate/orders`](../http/part-10.md#api-236) · [`PUT /v1/mobile/admin/production-maps/with-order`](../http/part-07.md#api-162) · [`POST /v1/mobile/admin/production-maps/auto-open`](../http/part-03.md#api-072) · [`POST /v1/mobile/admin/combos`](../http/part-01.md#api-019)
- **Shart va natija** Mahsulotlar berilsa mijoz, ko‘pi bilan 64 blok. Noyob 1–100 baytli ASCII harf, raqam, defis yoki pastki chiziqli satr ID, SKU va nom. En chekli musbat, har bir va jami kadr 1–1024.
- **Rad va istisno** Bir SKU alohida ID bilan takrorlanadi. Takror ID, manfiy chet, cheksiz en rad. validate_multi_product_customer ishlaydigan yo‘lda har noyob komponent tanlangan mijozning tayyor mahsuloti bo‘lishi kerak.
- **Ta’sir va saqlanadigan holat** Foydali en har satr eni va soni ko‘paytmalari yig‘indisi. Chet bir marta qo‘shiladi. Satr tartibi kadrlar va kesish guruhlariga o‘tadi. Oddiy andoza validatsiyasi bilan katalog tekshiruvi alohida.
- **ERP** [`src/core/order_layout.rs:29`](../../../src/core/order_layout.rs#L29) `validate_products` · [`src/core/order_layout.rs:65`](../../../src/core/order_layout.rs#L65) `useful_width` · [`src/core/order_layout.rs:104`](../../../src/core/order_layout.rs#L104) `group_widths` · [`src/core/calculate_orders.rs:283`](../../../src/core/calculate_orders.rs#L283) `validate_template` · [`src/http/handlers/admin/production_maps_save_helpers.rs:364`](../../../src/http/handlers/admin/production_maps_save_helpers.rs#L364) `validate_multi_product_customer`
- **V2** [`lib/src/core/models/order_product.dart:16`](../../../../accord_mobile_v2/lib/src/core/models/order_product.dart#L16) `widthMm`
- **Tekshiruv** **ERP** [`multi_product_width_adds_edge_only_once_and_preserves_order`:24](../../../src/core/order_layout/tests.rs#L24) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/plan.md#br-plan-005) · [Iz](../trace/plan.md#br-plan-005)
- **O‘zgarish ta’siri** [BR-PLAN-006](../rules/plan.md#br-plan-006) Combo yaratish yoki yangi revision ochish · [BR-MAP-006](../rules/map.md#br-map-006) Buyurtma ochish · [BR-CUT-012](../rules/cut.md#br-cut-012) Kadr va variant rejasini tanlash · [BR-CALC-002](../rules/calc.md#br-calc-002) Buyurtma metrajini hisoblash

## BR-PLAN-006

**Combo yaratish yoki yangi revision ochish** — bir bosma uchun mustaqil mahsulot identifikatori berish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/admin/combos`](../http/part-01.md#api-019)
- **Shart va natija** AdminAccess, ProductionMapManage yoki ProductionOrderCreate dan biri va CatalogItemCreate. Mijoz va uning tayyor mahsulotlari, bo‘shliqlari normallashtirilgan 1–160 belgili nom. Fizik tartib, qatlam, rang va rasm fingerprintga kiradi.
- **Rad va istisno** Ichki Combo yoki soxta havola rad. Ayni mijoz va nomdagi boshqa maketga mavjud master ID talab qilinadi. Mijoz yoki master nomini boshqa ID ostida aralashtirish rad.
- **Ta’sir va saqlanadigan holat** Mijoz siyosati hamda mijoz va nom kaliti qulflanadi. Teng fingerprint eski revisionni qaytaradi. Faqat kg, izoh yoki vaqtinchalik satr ID almashishi yangi maket bermaydi. Yangisida revision va katalog elementi bir tranzaksiyada, so‘ng live.
- **ERP** [`src/http/handlers/admin/combos.rs:97`](../../../src/http/handlers/admin/combos.rs#L97) `combos` · [`src/core/combo.rs:39`](../../../src/core/combo.rs#L39) `normalize_name` · [`src/core/combo.rs:49`](../../../src/core/combo.rs#L49) `layout_fingerprint`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_combos.dart:49`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_combos.dart#L49) `adminSaveProductionCombo`
- **Saqlash** [`src/db/postgres_combo.rs:38`](../../../src/db/postgres_combo.rs#L38) `save` · [`src/db/postgres_combo.rs:86`](../../../src/db/postgres_combo.rs#L86) `save` · [`src/db/postgres_combo/validation.rs:32`](../../../src/db/postgres_combo/validation.rs#L32) `components` · [`src/db/postgres_combo/writes.rs:6`](../../../src/db/postgres_combo/writes.rs#L6) `revision`
- **Tekshiruv** **ERP** [`combo_create_requires_catalog_creation_as_well_as_production_permission`:230](../../../src/http/admin_route_tests/combos.rs#L230) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/plan.md#br-plan-006) · [Iz](../trace/plan.md#br-plan-006)
- **O‘zgarish ta’siri** [BR-PLAN-005](../rules/plan.md#br-plan-005) Ko‘p mahsulotli kadrni hisoblash · [BR-PLAN-008](../rules/plan.md#br-plan-008) Combo bilan orderni tekshirish · [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) Mahsulot yaratish · [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) Mahsulot va qolip katalogi

## BR-PLAN-007

**Combo tafsilotini olish** — qolip tayyorlash uchun kerakli maydonlarni ajratish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`qolipchi`](../roles/qolipchi.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`GET /v1/mobile/admin/combos`](../http/part-01.md#api-018)
- **Shart va natija** Dastlab AdminAccess, ProductionMapManage, QolipManage yoki ProductionMapRead. To‘liq ko‘rinish admin ish maydoni, xarita boshqaruvi yoki yaratish huquqli sales_manager uchun.
- **Rad va istisno** Boshqa o‘quvchiga kamida bitta tegishli qolip ombori kerak. Bo‘sh item_code rad. Dastlabki grantni ham o‘tish shart.
- **Ta’sir va saqlanadigan holat** Cheklangan javobda fizik maket va komponentlar, shaxsiy buyurtma maydonlarisiz. Mavjud bo‘lmagan kod topilmaydi. O‘qish yangi revision yaratmaydi.
- **ERP** [`src/http/handlers/admin/combos.rs:139`](../../../src/http/handlers/admin/combos.rs#L139) `combos` · [`src/http/handlers/admin/combos.rs:205`](../../../src/http/handlers/admin/combos.rs#L205) `tooling_template`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_combos.dart:126`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_combos.dart#L126) `adminProductionCombo`
- **Saqlash** [`src/db/postgres_combo.rs:136`](../../../src/db/postgres_combo.rs#L136) `get` · [`src/db/postgres_combo.rs:171`](../../../src/db/postgres_combo.rs#L171) `get_tx`
- **Tekshiruv** **ERP** [`combo_tooling_details_expose_layout_without_private_order_fields`:244](../../../src/http/handlers/admin/combos.rs#L244) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/plan.md#br-plan-007) · [Iz](../trace/plan.md#br-plan-007)
- **O‘zgarish ta’siri** [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) Mahsulot va qolip katalogi · [BR-PLAN-006](../rules/plan.md#br-plan-006) Combo yaratish yoki yangi revision ochish

## BR-PLAN-008

**Combo bilan orderni tekshirish** — ota mahsulot va maketni soxtalashtirishni to‘sish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/calculate/orders`](../http/part-10.md#api-236) · [`PUT /v1/mobile/admin/production-maps/with-order`](../http/part-07.md#api-162) · [`PUT /v1/mobile/admin/production-maps`](../http/part-03.md#api-069)
- **Shart va natija** ID, musbat revision, normallashgan nom, asosiy SKU, product, name, fingerprint va saqlangan mijoz mos. Komponentlar ham qayta tekshiriladi.
- **Rad va istisno** Combo kodi oddiy SKU sifatida yoki ichma-ich berilmaydi. Faqat map tahriri bilan Combo o‘rnatib yoki fizik tartibni almashtirib bo‘lmaydi. Eski yoki soxta reference rad.
- **Ta’sir va saqlanadigan holat** Asosiy maydonlar hydrationdan oldin tekshiriladi. Muvaffaqiyatsiz so‘rov yozmasligi route testida bor. Bosmada ota uchun o‘z qolipi kerak, bolalarning qoliplari uning o‘rnini bosmaydi.
- **ERP** [`src/http/handlers/admin/combos.rs:34`](../../../src/http/handlers/admin/combos.rs#L34) `validate_combo_template` · [`src/http/handlers/admin/combos.rs:66`](../../../src/http/handlers/admin/combos.rs#L66) `validate_combo_map_update` · [`src/core/combo.rs:103`](../../../src/core/combo.rs#L103) `validate_reference`
- **V2** [`lib/src/core/models/production_combo.dart:3`](../../../../accord_mobile_v2/lib/src/core/models/production_combo.dart#L3) `ProductionComboReference`
- **Saqlash** [`src/db/postgres_combo.rs:144`](../../../src/db/postgres_combo.rs#L144) `validate` · [`src/db/postgres_combo/validation.rs:13`](../../../src/db/postgres_combo/validation.rs#L13) `reject_combo_sku`
- **Tekshiruv** **ERP** [`combo_order_rejects_forged_primary_identity_before_hydration_without_writes`:30](../../../src/http/admin_route_tests/combos.rs#L30) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/plan.md#br-plan-008) · [Iz](../trace/plan.md#br-plan-008)
- **O‘zgarish ta’siri** [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) Bosma uchun qolipni tekshirish · [BR-PLAN-006](../rules/plan.md#br-plan-006) Combo yaratish yoki yangi revision ochish · [BR-MAP-001](../rules/map.md#br-map-001) Xarita saqlash

## BR-PLAN-009

**Bosma tomonini andozadan eslash** — oldingi aniq tanlovni bir xil maketda taklif qilish. **IMPLEMENTED** · ERP alohida

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/calculate/print-side`](../http/part-10.md#api-240)
- **Shart va natija** Hisob huquqi. Mijoz, SKU yoki tartibli mahsulotlar, bosma usuli, kadrlar, val, rang va artwork dan kalit. Avval saqlangan qiymat olinadi.
- **Rad va istisno** Mijoz yoki zarur SKU bo‘sh bo‘lsa None. Mos kalit topilmasa va mahsulot kodi bo‘lsa eski orderdan faqat aniq belgilangan, default bo‘lmagan, bir xil kalitli eng yangi qiymat olinadi.
- **Ta’sir va saqlanadigan holat** POST o‘qiydi. Order saqlash yoki Rezka master tomonni o‘zgartirishi layout_key bo‘yicha qiymat yozadi. false ham haqiqiy qiymat. V2 testida mock yo‘l bor, lib da ayni URL topilmadi.
- **ERP** [`src/http/handlers/calculate.rs:59`](../../../src/http/handlers/calculate.rs#L59) `print_side_preference` · [`src/core/mini_orders.rs:76`](../../../src/core/mini_orders.rs#L76) `print_side_layout_key`
- **Saqlash** [`src/db/postgres_mini_order.rs:86`](../../../src/db/postgres_mini_order.rs#L86) `remember_print_side` · [`src/db/postgres_mini_order.rs:104`](../../../src/db/postgres_mini_order.rs#L104) `print_side_preference` · [`src/db/postgres_mini_order_parts/save_order_tx_inner.rs:102`](../../../src/db/postgres_mini_order_parts/save_order_tx_inner.rs#L102) `save_order_tx_inner` · [`src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs:28`](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L28) `set_order_print_side` · [`migrations/postgres/0194_order_print_side_preferences.sql:1`](../../../migrations/postgres/0194_order_print_side_preferences.sql#L1) `mini_order_print_side_preferences`
- **Tekshiruv** Asosiy tarmoq uchun o‘tgan test yo‘q. [Testlar va yetishmagan ssenariy](../coverage/plan.md#br-plan-009) · [Iz](../trace/plan.md#br-plan-009)
- **O‘zgarish ta’siri** [BR-MACHINE-004](../rules/machine.md#br-machine-004) Bosma tomonini tanlash · [BR-PLAN-005](../rules/plan.md#br-plan-005) Ko‘p mahsulotli kadrni hisoblash · [BR-MAP-006](../rules/map.md#br-map-006) Buyurtma ochish
