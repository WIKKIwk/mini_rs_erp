# Xomashyo va inventar harakati · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-stock) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/stock.md) · [Kirish va SQL](../trace/stock.md) · [Sinovlar](../coverage/stock.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-STOCK-001

[BR-STOCK-001](../rules/stock.md#br-stock-001) Inventar va joylarni o‘qish · ERP asosiy · [Test](../coverage/stock.md#br-stock-001)

- **Ijrochi va qaytarish** Mas’ul o‘zgarsa yangi actorning ombor doirasi qo‘llanadi. Ko‘rish joylashuv yoki rezervni o‘zgartirmaydi. [BR-STOCK-002](../rules/stock.md#br-stock-002) · [BR-STOCK-004](../rules/stock.md#br-stock-004).
- **Takror va parallel amal** Sahifalar orasida aktiv siljishi mumkin. Offset va limit yagona holat nusxasini kafolatlamaydi. [BR-STOCK-008](../rules/stock.md#br-stock-008)
- **V2 konteksti** [`AppRoutes.inventoryMovements`](../navigation.md#route-inventorymovements)
- **So‘rov va qabul** [API-033](../http/part-02.md#api-033) `GET /v1/mobile/admin/inventory/locations` · [API-031](../http/part-02.md#api-031) `GET /v1/mobile/admin/inventory/assets` · [API-037](../http/part-02.md#api-037) `GET /v1/mobile/admin/inventory/transfers`
- **ERP tekshiruvi** [`INVENTORY_MOVEMENT_ROLES`:31](../../../src/core/authz_catalog.rs#L31) · [`assets`:62](../../../src/core/inventory_movements_parts/part_02.rs#L62)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`SELECT`:95](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L95) |
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:57](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L57) |
| [`mini_inventory_locations`](../db/part-03.md#db-030) | [`SELECT`:151](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L151) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`SELECT`:153](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L153) |
| [`mini_inventory_transfer_lines`](../db/part-03.md#db-035) | [`SELECT`:388](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L388) |
| [`mini_inventory_transfers`](../db/part-03.md#db-036) | [`SELECT`:371](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L371) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:55](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L55) |
| [`mini_preparation_receipts`](../db/part-07.md#db-085) | [`SELECT`:29](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L29) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`SELECT`:121](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L121) |
| [`mini_raw_material_paddon_units`](../db/part-11.md#db-136) | [`SELECT`:62](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L62) |
| [`mini_raw_material_paddons`](../db/part-11.md#db-137) | [`SELECT`:65](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L65) |
| [`mini_raw_material_split_outputs`](../db/part-11.md#db-139) | [`SELECT`:56](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L56) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:54](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L54) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:66](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L66) |

**Boshqa murojaatlar** [BR-MACHINE-012](../rules/machine.md#br-machine-012) · [BR-MATERIAL-011](../rules/material.md#br-material-011) · [BR-METAL-001](../rules/metal.md#br-metal-001) · [BR-STOCK-008](../rules/stock.md#br-stock-008)

## BR-STOCK-002

[BR-STOCK-002](../rules/stock.md#br-stock-002) Aktivni joylashtirish · ERP asosiy · [Test](../coverage/stock.md#br-stock-002)

- **Ijrochi va qaytarish** Joriy boshqaruvchi ruxsatli joyni tanlaydi. Boshqa omborga o‘tkazish [BR-STOCK-004](../rules/stock.md#br-stock-004) orqali. Omborga qaytarish alohida [BR-STOCK-003](../rules/stock.md#br-stock-003).
- **Takror va parallel amal** Kalit bo‘yicha advisory lock, yangisida aktiv bo‘yicha satr qulfi ishlaydi. Takrorda qaytgan aktiv avvalgi javobdan keyin siljigan bo‘lishi mumkin. Batch ichida indeks ham kalitga kiradi.
- **V2 konteksti** [`AppRoutes.inventoryMovements`](../navigation.md#route-inventorymovements)
- **So‘rov va qabul** [API-034](../http/part-02.md#api-034) `POST /v1/mobile/admin/inventory/relocations` · [API-035](../http/part-02.md#api-035) `POST /v1/mobile/admin/inventory/relocations/batch`
- **ERP tekshiruvi** [`normalize_asset_selectors`:241](../../../src/core/inventory_movements_parts/part_02.rs#L241)
- **Tranzaksiya belgilari** [`BEGIN`:189](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L189) · [`COMMIT`:200](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L200) · [`ON CONFLICT`:244](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L244) · [`Idempotency kaliti`:141](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L141) · [`Raw FOR UPDATE`:476](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L476) · [`Tayyor mahsulot FOR UPDATE`:511](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L511) · [`Qolip FOR UPDATE`:550](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L550)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_movement_events`](../db/part-03.md#db-031) | [`INSERT`:143](../../../src/db/postgres_inventory_movements_parts/part_04.rs#L143) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`INSERT`:239](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L239) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:216](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L216) |

**Boshqa murojaatlar** [BR-MACHINE-010](../rules/machine.md#br-machine-010) · [BR-MACHINE-011](../rules/machine.md#br-machine-011) · [BR-PADDON-013](../rules/paddon.md#br-paddon-013) · [BR-PADDON-014](../rules/paddon.md#br-paddon-014) · [BR-STOCK-001](../rules/stock.md#br-stock-001) · [BR-STOCK-014](../rules/stock.md#br-stock-014)

## BR-STOCK-003

[BR-STOCK-003](../rules/stock.md#br-stock-003) Aktivlarni omborga qaytarish · ERP asosiy · [Test](../coverage/stock.md#br-stock-003)

- **Ijrochi va qaytarish** Aktivni boshqara oladigan yangi mas’ul ham qaytarish shartlaridan o‘tadi. Keyin joyni almashtirish uchun [BR-STOCK-002](../rules/stock.md#br-stock-002) kerak.
- **Takror va parallel amal** Kalit va aktivlar qulflanadi. Bir xil kalitda to‘plam o‘zgarishi rad. Yangi kalit bilan qayta urinishda omborga qaytgan satr endi state manbasi shartidan o‘tmaydi.
- **V2 konteksti** [`AppRoutes.inventoryMovements`](../navigation.md#route-inventorymovements)
- **So‘rov va qabul** [API-036](../http/part-02.md#api-036) `POST /v1/mobile/admin/inventory/returns/batch`
- **ERP tekshiruvi** [`return_to_warehouses_batch`:142](../../../src/core/inventory_movements_parts/part_02.rs#L142)
- **Tranzaksiya belgilari** [`BEGIN`:8](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L8) · [`COMMIT`:30](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L30) · [`ON CONFLICT`:65](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L65) · [`Idempotency kaliti`:141](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L141) · [`Raw FOR UPDATE`:476](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L476) · [`Tayyor mahsulot FOR UPDATE`:511](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L511) · [`Qolip FOR UPDATE`:550](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L550)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_locations`](../db/part-03.md#db-030) | [`SELECT`:46](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L46) |
| [`mini_inventory_movement_events`](../db/part-03.md#db-031) | [`INSERT`:143](../../../src/db/postgres_inventory_movements_parts/part_04.rs#L143) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`INSERT`:60](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L60) |

## BR-STOCK-004

[BR-STOCK-004](../rules/stock.md#br-stock-004) Omborlararo transfer so‘rash · ERP asosiy · [Test](../coverage/stock.md#br-stock-004)

- **Ijrochi va qaytarish** Tomonlar har bosqichda o‘z vakolati bilan ishlaydi. Requested dan chiqish [BR-STOCK-005](../rules/stock.md#br-stock-005) · [BR-STOCK-006](../rules/stock.md#br-stock-006) · [BR-STOCK-007](../rules/stock.md#br-stock-007) orqali.
- **Takror va parallel amal** Kalit bo‘yicha oldingi transfer qidiriladi. Boshqa kalit bilan ayni aktivni ikki marta so‘rashda stock satri qulflanib rezerv tekshiriladi. Barcha qator mos bo‘lmasa qisman rezerv qolmasligi kerak.
- **V2 konteksti** [`AppRoutes.inventoryMovements`](../navigation.md#route-inventorymovements)
- **So‘rov va qabul** [API-038](../http/part-02.md#api-038) `POST /v1/mobile/admin/inventory/transfers`
- **ERP tekshiruvi** [`create_transfer`:153](../../../src/core/inventory_movements_parts/part_02.rs#L153)
- **Tranzaksiya belgilari** [`BEGIN`:119](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L119) · [`COMMIT`:124](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L124) · [`FOR SHARE`:47](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L47) · [`ON CONFLICT`:111](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L111) · [`Idempotency kaliti`:141](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L141) · [`Raw FOR UPDATE`:476](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L476) · [`Tayyor mahsulot FOR UPDATE`:511](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L511) · [`Qolip FOR UPDATE`:550](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L550)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`UPDATE`:101](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L101) |
| [`mini_inventory_transfer_chat_outbox`](../db/part-03.md#db-034) | [`SELECT`:73](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L73) · [`INSERT`:106](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L106) |
| [`mini_inventory_transfer_lines`](../db/part-03.md#db-035) | [`INSERT`:243](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L243) |
| [`mini_inventory_transfers`](../db/part-03.md#db-036) | [`INSERT`:189](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L189) |
| [`mini_preparation_material_warehouse_scopes`](../db/part-06.md#db-077) | [`SELECT`:35](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L35) |
| [`mini_preparation_materials`](../db/part-06.md#db-078) | [`SELECT`:45](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L45) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`UPDATE`:123](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L123) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`UPDATE`:79](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L79) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:27](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L27) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:31](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L31) |

**Boshqa murojaatlar** [BR-STOCK-002](../rules/stock.md#br-stock-002) · [BR-STOCK-003](../rules/stock.md#br-stock-003) · [BR-STOCK-010](../rules/stock.md#br-stock-010)

## BR-STOCK-005

[BR-STOCK-005](../rules/stock.md#br-stock-005) Ichki transfer · ERP asosiy · [Test](../coverage/stock.md#br-stock-005)

- **Ijrochi va qaytarish** Ikkala tayinlov joriy shaxsda bo‘lishi kerak. Avvalgi jo‘natuvchining tayinlovi keyingi operatorga o‘tmaydi. Received dan cancel yo‘q. [BR-STOCK-007](../rules/stock.md#br-stock-007).
- **Takror va parallel amal** Create dagi tez o‘tishlar bitta commitga kiradi. Mavjud transferdan davom etishda transfer satri qulflanadi. Kalitdan ichki dispatch va receive qiymatlari hosil qilinadi.
- **V2 konteksti** [`AppRoutes.inventoryMovements`](../navigation.md#route-inventorymovements)
- **So‘rov va qabul** [API-038](../http/part-02.md#api-038) `POST /v1/mobile/admin/inventory/transfers` · [API-039](../http/part-02.md#api-039) `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · [API-040](../http/part-02.md#api-040) `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`
- **V2 yo‘li tasdiqlanmagan** [API-040](../http/part-02.md#api-040)
- **ERP tekshiruvi** [`can_manage_warehouse`:407](../../../src/core/inventory_movements_parts/part_01.rs#L407) · [`manages_transfer_internally`:419](../../../src/core/inventory_movements_parts/part_01.rs#L419)
- **Tranzaksiya belgilari** [`BEGIN`:10](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L10) · [`COMMIT`:42](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L42) · [`Idempotency kaliti`:141](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L141) · [`Raw FOR UPDATE`:476](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L476) · [`Tayyor mahsulot FOR UPDATE`:511](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L511) · [`Qolip FOR UPDATE`:550](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L550) · [`Transfer FOR UPDATE`:244](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L244)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_transfer_lines`](../db/part-03.md#db-035) | [`INSERT`:243](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L243) |
| [`mini_inventory_transfers`](../db/part-03.md#db-036) | [`INSERT`:189](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L189) |

## BR-STOCK-006

[BR-STOCK-006](../rules/stock.md#br-stock-006) Transferni tasdiqlash, jo‘natish va olish · ERP asosiy · [Test](../coverage/stock.md#br-stock-006)

- **Ijrochi va qaytarish** Jo‘natish va qabul qilishda tomon yangidan tekshiriladi. Keyingi xodim o‘z omboriga mos amalni bajaradi. Qabuldan keyin ushbu oqimda orqaga o‘tish yo‘q.
- **Takror va parallel amal** Bir xil key va boshqa amal yoki transfer rad. Turli kalitlar bir transfer satrida ketma-ket tekshiriladi. Oldin tugagan amal takrorida ikkinchi miqdor yozilmaydi.
- **V2 konteksti** [`AppRoutes.inventoryMovements`](../navigation.md#route-inventorymovements) · [`AppRoutes.preparationTransfers`](../navigation.md#route-preparationtransfers)
- **So‘rov va qabul** [API-039](../http/part-02.md#api-039) `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · [API-040](../http/part-02.md#api-040) `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`
- **V2 yo‘li tasdiqlanmagan** [API-040](../http/part-02.md#api-040)
- **ERP tekshiruvi** [`inventory_transfer_action`:270](../../../src/http/handlers/admin/system/inventory_movements.rs#L270)
- **Tranzaksiya belgilari** [`BEGIN`:10](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L10) · [`COMMIT`:42](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L42) · [`ON CONFLICT`:334](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L334) · [`Idempotency kaliti`:141](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L141) · [`Transfer FOR UPDATE`:244](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L244)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`UPDATE`:220](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L220) |
| [`mini_inventory_movement_events`](../db/part-03.md#db-031) | [`INSERT`:143](../../../src/db/postgres_inventory_movements_parts/part_04.rs#L143) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`INSERT`:329](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L329) |
| [`mini_inventory_transfer_actions`](../db/part-03.md#db-033) | [`INSERT`:205](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L205) |
| [`mini_inventory_transfer_chat_outbox`](../db/part-03.md#db-034) | [`SELECT`:73](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L73) · [`INSERT`:106](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L106) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`UPDATE`:304](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L304) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`UPDATE`:262](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L262) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:86](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L86) |

**Boshqa murojaatlar** [BR-STOCK-005](../rules/stock.md#br-stock-005)

## BR-STOCK-007

[BR-STOCK-007](../rules/stock.md#br-stock-007) Transferni rad etish yoki bekor qilish · ERP asosiy · [Test](../coverage/stock.md#br-stock-007)

- **Ijrochi va qaytarish** Destination rad etadi, source bekor qiladi. O‘sha kalit bilan boshqa tomon bo‘lib urinishda ham huquq kerak. Rejected yoki cancelled ni qayta ochish topilmadi.
- **Takror va parallel amal** Reject va cancel bir paytda kelsa transfer qulfi ostida status solishtiriladi. Birinchi yakuniy holat boshqa amal uchun requested yoki approved shartini yo‘qotadi.
- **V2 konteksti** [`AppRoutes.inventoryMovements`](../navigation.md#route-inventorymovements)
- **So‘rov va qabul** [API-039](../http/part-02.md#api-039) `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · [API-040](../http/part-02.md#api-040) `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`
- **V2 yo‘li tasdiqlanmagan** [API-040](../http/part-02.md#api-040)
- **ERP tekshiruvi** [`inventory_transfer_action`:270](../../../src/http/handlers/admin/system/inventory_movements.rs#L270)
- **Tranzaksiya belgilari** [`BEGIN`:10](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L10) · [`COMMIT`:42](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L42) · [`Idempotency kaliti`:141](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L141) · [`Transfer FOR UPDATE`:244](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L244)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`UPDATE`:169](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L169) |
| [`mini_inventory_transfer_actions`](../db/part-03.md#db-033) | [`INSERT`:205](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L205) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`UPDATE`:187](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L187) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`UPDATE`:151](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L151) |

## BR-STOCK-008

[BR-STOCK-008](../rules/stock.md#br-stock-008) Inventar va ombor o‘zgarishlarini kuzatish · ERP asosiy · [Test](../coverage/stock.md#br-stock-008)

- **Ijrochi va qaytarish** Profil o‘zgarishi eski obunani yangi rolga bermaydi. Oynani tozalash mahsulotni yoki bandlikni qaytarmaydi. [BR-STOCK-001](../rules/stock.md#br-stock-001).
- **Takror va parallel amal** Reconnect yoki lag da faqat signal yetarli emas. Joriy oynani qayta o‘qish va versiya bo‘yicha eski HTTP javobini chiqarish biznes amalini takrorlamaydi.
- **V2 konteksti** [`AppRoutes.inventoryMovements`](../navigation.md#route-inventorymovements) · [`AppRoutes.adminWarehouses`](../navigation.md#route-adminwarehouses)
- **V2 holati yoki taqdimot** [`_openLive`:216](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L216)
- **So‘rov va qabul** [API-032](../http/part-02.md#api-032) `GET /v1/mobile/admin/inventory/live` · [API-219](../http/part-10.md#api-219) `GET /v1/mobile/admin/warehouses/live`
- **ERP tekshiruvi** [`inventory_live`:82](../../../src/http/handlers/admin/system/inventory_live.rs#L82) · [`validate_subscriptions`:111](../../../src/http/handlers/admin/system/inventory_live.rs#L111) · [`warehouse_live`:4](../../../src/http/handlers/admin/warehouse_live.rs#L4)

**Boshqa murojaatlar** [BR-MACHINE-012](../rules/machine.md#br-machine-012)

## BR-STOCK-009

[BR-STOCK-009](../rules/stock.md#br-stock-009) Ombor va rulon ro‘yxati · ERP asosiy · [Test](../coverage/stock.md#br-stock-009)

- **Ijrochi va qaytarish** Bir xil nom turli mas’ulda turli natija berishi mumkin. O‘qish mas’ulni qo‘shmaydi va mahsulotni ko‘chirmaydi. [BR-STOCK-011](../rules/stock.md#br-stock-011).
- **Takror va parallel amal** Assignment va ombor tarkibi o‘qishlar orasida o‘zgarishi mumkin. Avvalgi summary keyingi rolls so‘rovining ruxsatini yoki aynan o‘sha miqdorni kafolatlamaydi.
- **V2 konteksti** [`AppRoutes.adminWarehouses`](../navigation.md#route-adminwarehouses)
- **So‘rov va qabul** [API-212](../http/part-09.md#api-212) `GET /v1/mobile/admin/warehouses` · [API-220](../http/part-10.md#api-220) `GET /v1/mobile/admin/warehouses/summary` · [API-217](../http/part-10.md#api-217) `GET /v1/mobile/admin/warehouses/items` · [API-218](../http/part-10.md#api-218) `GET /v1/mobile/admin/warehouses/items/rolls`
- **ERP tekshiruvi** [`warehouses`:9](../../../src/http/handlers/admin/system/warehouses.rs#L9) · [`warehouse_summaries`:132](../../../src/http/handlers/admin/system/warehouses.rs#L132) · [`warehouse_items`:187](../../../src/http/handlers/admin/system/warehouses.rs#L187) · [`warehouse_item_rolls`:242](../../../src/http/handlers/admin/system/warehouses.rs#L242)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`SELECT`:422](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L422) |
| [`mini_inventory_locations`](../db/part-03.md#db-030) | [`SELECT`:427](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L427) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`SELECT`:424](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L424) |
| [`mini_paddon_receipt_lines`](../db/part-05.md#db-063) | [`SELECT`:421](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L421) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:429](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L429) |

## BR-STOCK-010

[BR-STOCK-010](../rules/stock.md#br-stock-010) Omborni ochish va o‘chirish · ERP asosiy · [Test](../coverage/stock.md#br-stock-010)

- **Ijrochi va qaytarish** Ombor yaratgan shaxsda DELETE vakolati alohida bo‘lishi shart. O‘chirilgan nomni yaratish eski tarkib va mas’ullarni tiklamaydi.
- **Takror va parallel amal** O‘chirishda qulf va tranzaksiya chegarasi bor. Takrorda topilmagan ombor rad. Yangi rezerv va o‘chirish poygasining barcha variantlari real bazada tekshirilmagan.
- **V2 konteksti** [`AppRoutes.adminWarehouses`](../navigation.md#route-adminwarehouses)
- **So‘rov va qabul** [API-213](../http/part-09.md#api-213) `POST /v1/mobile/admin/warehouses` · [API-211](../http/part-09.md#api-211) `DELETE /v1/mobile/admin/warehouses`
- **ERP tekshiruvi** [`normalize_warehouse`:420](../../../src/core/warehouses_parts/part_01.rs#L420)
- **Tranzaksiya belgilari** [`ON CONFLICT`:75](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L75) · [`BEGIN`:122](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L122) · [`FOR UPDATE`:131](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L131) · [`COMMIT`:209](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L209)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`DELETE`:192](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L192) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`INSERT`:71](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L71) · [`SELECT`:129](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L129) · [`DELETE`:200](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L200) |
| [`mini_waste_warehouse_receipts`](../db/part-14.md#db-171) | [`SELECT`:139](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L139) |

**Boshqa murojaatlar** [BR-STOCK-009](../rules/stock.md#br-stock-009)

## BR-STOCK-011

[BR-STOCK-011](../rules/stock.md#br-stock-011) Ombor mas’ulini biriktirish va olish · ERP asosiy · [Test](../coverage/stock.md#br-stock-011)

- **Ijrochi va qaytarish** Tayinlash va olib tashlashni admin bajaradi. Yangi mas’ul o‘z rol va ref i bilan ishlaydi. Olib tashlash eski voqealar egasini almashtirmaydi.
- **Takror va parallel amal** Nom va apparat bo‘yicha alohida kalitlar bor. Bitta kalitda upsert qo‘llanadi. DELETE bilan parallel upsertda yakuniy tayinlov ketma-ketlikka bog‘liq.
- **V2 konteksti** [`AppRoutes.adminWarehouses`](../navigation.md#route-adminwarehouses)
- **So‘rov va qabul** [API-215](../http/part-09.md#api-215) `GET /v1/mobile/admin/warehouses/assignments` · [API-216](../http/part-09.md#api-216) `POST /v1/mobile/admin/warehouses/assignments` · [API-214](../http/part-09.md#api-214) `DELETE /v1/mobile/admin/warehouses/assignments`
- **ERP tekshiruvi** [`assign_warehouse`:348](../../../src/core/warehouses_parts/part_01.rs#L348)
- **Tranzaksiya belgilari** [`ON CONFLICT`:31](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L31)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`INSERT`:26](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L26) · [`DELETE`:80](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L80) |

**Boshqa murojaatlar** [BR-ACCESS-008](../rules/access.md#br-access-008) · [BR-STOCK-010](../rules/stock.md#br-stock-010)

## BR-STOCK-012

[BR-STOCK-012](../rules/stock.md#br-stock-012) Xomashyo qoldig‘i va hodisalarini ko‘rish · ERP asosiy · [Test](../coverage/stock.md#br-stock-012)

- **Ijrochi va qaytarish** Boshqa ta’minotchi avvalgisining owner tarixini avtomatik olmaydi. Ko‘rish tuzatish, o‘chirish yoki foydalanish amallariga yetmaydi. [BR-STOCK-013](../rules/stock.md#br-stock-013) · [BR-STOCK-014](../rules/stock.md#br-stock-014).
- **Takror va parallel amal** Qoldiq va hodisa alohida olinadi. Orada commit bo‘lsa oxirgi ko‘ringan hodisa bilan ro‘yxatdagi miqdor bir vaqtga tegishli bo‘lmasligi mumkin.
- **V2 konteksti** [`AppRoutes.materialHome`](../navigation.md#route-materialhome) · [`AppRoutes.materialHistory`](../navigation.md#route-materialhistory)
- **So‘rov va qabul** [API-180](../http/part-08.md#api-180) `GET /v1/mobile/admin/raw-material-stock` · [API-171](../http/part-08.md#api-171) `GET /v1/mobile/admin/raw-material-history`
- **ERP tekshiruvi** [`raw_material_stock`:1](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L1) · [`raw_material_history`:1](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L1) · [`material_scoped_raw_material_stock`:66](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L66)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:119](../../../src/db/postgres_raw_material_events.rs#L119) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:279](../../../src/db/postgres_gscale_receipt_store.rs#L279) |

**Boshqa murojaatlar** [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-MAP-013](../rules/map.md#br-map-013) · [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-SPLIT-005](../rules/split.md#br-split-005) · [BR-BATCH-007](../rules/batch.md#br-batch-007) · [BR-STOCK-015](../rules/stock.md#br-stock-015) · [BR-STOCK-017](../rules/stock.md#br-stock-017) · [BR-CATALOG-004](../rules/catalog.md#br-catalog-004)

## BR-STOCK-013

[BR-STOCK-013](../rules/stock.md#br-stock-013) Xomashyoni tuzatish · ERP asosiy · [Test](../coverage/stock.md#br-stock-013)

- **Ijrochi va qaytarish** Tegishli ombor va guruh vakolatidagi ta’minotchi tuzatadi. Keyingi tuzatish ham joriy shartlardan o‘tadi. Oldingi tarix saqlanadi.
- **Takror va parallel amal** Ikkinchi yozuvchi qulfdan keyingi status va assignment bilan ishlaydi. Bir qiymatni qayta yuborish audit hodisasini takrorlamasligi tasdiqlanmadi. [BR-STOCK-014](../rules/stock.md#br-stock-014)
- **V2 konteksti** [`AppRoutes.materialHome`](../navigation.md#route-materialhome)
- **So‘rov va qabul** [API-181](../http/part-08.md#api-181) `PUT /v1/mobile/admin/raw-material-stock`
- **ERP tekshiruvi** [`update_raw_material_stock`:92](../../../crates/mini_rs_gscale_domain/src/service/stock.rs#L92)
- **Tranzaksiya belgilari** [`BEGIN`:20](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L20) · [`FOR UPDATE`:30](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L30) · [`COMMIT`:125](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L125)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`UPDATE`:91](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L91) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:41](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L41) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:28](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L28) · [`UPDATE`:59](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L59) |

**Boshqa murojaatlar** [BR-STOCK-012](../rules/stock.md#br-stock-012)

## BR-STOCK-014

[BR-STOCK-014](../rules/stock.md#br-stock-014) Xomashyoni hisobdan yashirish · ERP asosiy · [Test](../coverage/stock.md#br-stock-014)

- **Ijrochi va qaytarish** Joriy ta’minotchi o‘z doirasidagi yozuvni yashiradi. O‘chirish tarixni tozalamaydi. Ushbu yo‘lda deleted dan qayta tiklash topilmadi.
- **Takror va parallel amal** Qator qulfi olinganda boshqa omborga o‘tgan, biriktirilgan yoki allaqachon deleted yozuv rad. Birinchi javob yo‘qolsa tarix va stock holati alohida tekshiriladi.
- **V2 konteksti** [`AppRoutes.materialHome`](../navigation.md#route-materialhome)
- **So‘rov va qabul** [API-179](../http/part-08.md#api-179) `DELETE /v1/mobile/admin/raw-material-stock`
- **ERP tekshiruvi** [`delete_material_scoped_raw_material_stock`:58](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L58)
- **Tranzaksiya belgilari** [`BEGIN`:145](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L145) · [`FOR UPDATE`:155](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L155) · [`COMMIT`:270](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L270)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`UPDATE`:243](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L243) |
| [`mini_inventory_locations`](../db/part-03.md#db-030) | [`SELECT`:183](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L183) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`SELECT`:182](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L182) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:172](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L172) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:153](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L153) · [`UPDATE`:217](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L217) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:185](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L185) |

**Boshqa murojaatlar** [BR-STOCK-012](../rules/stock.md#br-stock-012)

## BR-STOCK-015

[BR-STOCK-015](../rules/stock.md#br-stock-015) Xomashyo yorlig‘ini qayta chop etish · ERP asosiy · [Test](../coverage/stock.md#br-stock-015)

- **Ijrochi va qaytarish** Ayniqsa masterda kirim egasi muhim. Reprint actor i dastlabki kirimni o‘ziga o‘tkazmaydi. Chiqqan yorliqni qaytarish API da yo‘q.
- **Takror va parallel amal** Har prepare yangi kalit berishi mumkin. Tasdiqdagi audit kaliti ikki jismoniy nusxa chiqishini to‘smaydi. Prepare va confirm orasida holat o‘zgarishi ochiq holat.
- **V2 konteksti** [`AppRoutes.materialHome`](../navigation.md#route-materialhome)
- **So‘rov va qabul** [API-183](../http/part-08.md#api-183) `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · [API-182](../http/part-08.md#api-182) `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`
- **ERP tekshiruvi** [`raw_material_stock_reprint_prepare`:15](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L15) · [`raw_material_stock_reprint_confirm`:74](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L74) · [`require_material_reprint_capabilities`:104](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L104) · [`reprintable_material_stock`:122](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L122)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:193](../../../src/db/postgres_gscale_receipt_store.rs#L193) |

## BR-STOCK-016

[BR-STOCK-016](../rules/stock.md#br-stock-016) Materialga mos orderni topish · ERP asosiy · [Test](../coverage/stock.md#br-stock-016)

- **Ijrochi va qaytarish** Ta’minotchi olgan candidate operator uchun avtomatik lookup yoki Start huquqi bermaydi. Qidiruvni yopish assignmentni o‘zgartirmaydi. [BR-MATERIAL-002](../rules/material.md#br-material-002).
- **Takror va parallel amal** Tanlash va saqlash orasida boshqa xodim barcode ni band qilishi mumkin. Eski ro‘yxatga asoslanib shu aktivni ikkinchi marta biriktirishga kafolat yo‘q.
- **V2 konteksti** [`AppRoutes.adminRawMaterialAssignments`](../navigation.md#route-adminrawmaterialassignments)
- **So‘rov va qabul** [API-169](../http/part-08.md#api-169) `GET /v1/mobile/admin/raw-material-assignments/lookup` · [API-166](../http/part-07.md#api-166) `GET /v1/mobile/admin/raw-material-assignments/candidate-orders` · [API-168](../http/part-07.md#api-168) `GET /v1/mobile/admin/raw-material-assignments/diagnostics`
- **ERP tekshiruvi** [`raw_material_assignment_lookup`:167](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L167) · [`raw_material_assignment_diagnostics`:6](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignment_diagnostics.rs#L6) · [`raw_material_assignment_candidate_orders`:239](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignment_diagnostics.rs#L239) · [`raw_material_assignment_candidate_orders`:317](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignment_diagnostics.rs#L317)

**Boshqa murojaatlar** [BR-CATALOG-007](../rules/catalog.md#br-catalog-007)

## BR-STOCK-017

[BR-STOCK-017](../rules/stock.md#br-stock-017) Kirim QR dan hujjatni topish · ERP asosiy · [Test](../coverage/stock.md#br-stock-017)

- **Ijrochi va qaytarish** So‘rovchining kirishi router orqali aniqlanadi. Qaytgan hujjat egasi avtomatik almashtirilmaydi. Hujjatni bekor qilish bu adapter vazifasiga kirmaydi.
- **Takror va parallel amal** Ikki so‘rov tashqi tizimdagi turli holatni qaytarishi mumkin. Adapter javobsiz qolishi bilan topilmagan hujjatni ajratish kerak. Qayta o‘qish kirim yaratmaydi.
- **V2 konteksti** [`AppRoutes.werkaStockEntryLookup`](../navigation.md#route-werkastockentrylookup)
- **So‘rov va qabul** [API-426](../http/part-18.md#api-426) `GET /v1/mobile/stock-entry/lookup`
- **ERP tekshiruvi** [`lookup`:11](../../../src/http/handlers/stock_entry.rs#L11) · [`allows`:101](../../../src/http/router/mobile/brigader.rs#L101)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:166](../../../src/db/postgres_gscale_receipt_store.rs#L166) |
