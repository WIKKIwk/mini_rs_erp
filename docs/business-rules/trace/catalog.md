# Mahsulot va guruh chegarasi · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-catalog) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/catalog.md) · [Kirish va SQL](../trace/catalog.md) · [Sinovlar](../coverage/catalog.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-CATALOG-001

[BR-CATALOG-001](../rules/catalog.md#br-catalog-001) Mahsulotni ishlab chiqarish uchun qidirish · ERP asosiy · [Test](../coverage/catalog.md#br-catalog-001)

- **Ijrochi va qaytarish** Qidiruv bergan tanlovlar joriy rol va endpointga bog‘liq. Yangi foydalanuvchi eski ro‘yxat asosida mahsulotga egalik qilmaydi. Hech narsa band qilinmaydi.
- **Takror va parallel amal** Mahsulot boshqa guruhga ko‘chsa yoki qayta nomlansa keyingi so‘rovda tarkib o‘zgaradi. Oldingi detail yozish uchun kafolat bermaydi.
- **V2 konteksti** [`AppRoutes.adminSuppliers`](../navigation.md#route-adminsuppliers) · [`AppRoutes.adminItemDetail`](../navigation.md#route-adminitemdetail)
- **So‘rov va qabul** [API-045](../http/part-02.md#api-045) `GET /v1/mobile/admin/items` · [API-053](../http/part-03.md#api-053) `GET /v1/mobile/admin/items/uoms` · [API-049](../http/part-03.md#api-049) `GET /v1/mobile/admin/items/detail` · [API-020](../http/part-01.md#api-020) `GET /v1/mobile/admin/customers` · [API-025](../http/part-02.md#api-025) `GET /v1/mobile/admin/customers/list` · [API-022](../http/part-01.md#api-022) `GET /v1/mobile/admin/customers/detail`
- **V2 yo‘li tasdiqlanmagan** [API-020](../http/part-01.md#api-020)
- **ERP tekshiruvi** [`items`:281](../../../src/http/handlers/admin/customers.rs#L281) · [`items`:349](../../../src/http/handlers/admin/customers.rs#L349) · [`customer_list`:51](../../../src/http/handlers/admin/customers.rs#L51) · [`customer_detail`:119](../../../src/http/handlers/admin/customers.rs#L119)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_customer_items`](../db/part-02.md#db-022) | [`SELECT`:208](../../../src/db/postgres_admin_catalog_parts/part_01.rs#L208) |
| [`mini_customers`](../db/part-02.md#db-023) | [`SELECT`:209](../../../src/db/postgres_admin_catalog_parts/part_01.rs#L209) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:213](../../../src/db/postgres_admin_catalog_parts/part_01.rs#L213) |

**Boshqa murojaatlar** [BR-CATALOG-008](../rules/catalog.md#br-catalog-008)

## BR-CATALOG-002

[BR-CATALOG-002](../rules/catalog.md#br-catalog-002) Mahsulot yaratish · ERP asosiy · [Test](../coverage/catalog.md#br-catalog-002)

- **Ijrochi va qaytarish** Yaratish vakolati va mijoz talabi alohida tekshiriladi. Rad etilgan keyingi order yaratilgan mahsulotni olib tashlamaydi. [BR-CATALOG-005](../rules/catalog.md#br-catalog-005).
- **Takror va parallel amal** Avtomatik kod tanlashdagi besh urinish bir so‘rov ichida. Tarmoqdan takror kelgan POST uchun ayni kalit kafolati yo‘q. PostgreSQL commit va ikkinchi store yangilanishi alohida.
- **V2 konteksti** [`AppRoutes.adminItemCreate`](../navigation.md#route-adminitemcreate)
- **So‘rov va qabul** [API-046](../http/part-02.md#api-046) `POST /v1/mobile/admin/items`
- **ERP tekshiruvi** [`create_item`:9](../../../src/core/admin/service/mutations/items.rs#L9) · [`item_group_requires_customer`:9](../../../src/core/admin/item_customer_policy.rs#L9)
- **Tranzaksiya belgilari** [`BEGIN`:52](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L52) · [`PG_ADVISORY_XACT_LOCK`:76](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L76) · [`ON CONFLICT`:97](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L97) · [`COMMIT`:124](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L124)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_customer_items`](../db/part-02.md#db-022) | [`INSERT`:115](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L115) |
| [`mini_customers`](../db/part-02.md#db-023) | [`SELECT`:66](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L66) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:82](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L82) · [`INSERT`:94](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L94) |

**Boshqa murojaatlar** [BR-MAP-014](../rules/map.md#br-map-014) · [BR-CATALOG-009](../rules/catalog.md#br-catalog-009)

## BR-CATALOG-003

[BR-CATALOG-003](../rules/catalog.md#br-catalog-003) Mijozni mahsulotga bog‘lash yoki yechish · ERP asosiy · [Test](../coverage/catalog.md#br-catalog-003)

- **Ijrochi va qaytarish** Bog‘lanishni tegishli grantli shaxs qo‘shadi yoki yechadi. Boshqa shaxs oxirgi zarur mijozni yecha olmaydi. Yechilgan mijozni qayta bog‘lashda ham grant zarur.
- **Takror va parallel amal** Qo‘shishdagi bir xil juftlik conflict bilan boshqariladi. Ikki bog‘lanishni parallel yechishda siyosat va mahsulot qulfi ostida oxirgi mijoz sharti qayta tekshiriladi.
- **V2 konteksti** [`AppRoutes.adminCustomerDetail`](../navigation.md#route-admincustomerdetail)
- **So‘rov va qabul** [API-023](../http/part-01.md#api-023) `POST /v1/mobile/admin/customers/items/add` · [API-024](../http/part-01.md#api-024) `DELETE /v1/mobile/admin/customers/items/remove`
- **ERP tekshiruvi** [`unassign_customer_item`:86](../../../src/core/admin/service/mutations/customers.rs#L86)
- **Tranzaksiya belgilari** [`ON CONFLICT`:181](../../../src/db/postgres_customer.rs#L181) · [`BEGIN`:207](../../../src/db/postgres_customer.rs#L207) · [`FOR UPDATE`:215](../../../src/db/postgres_customer.rs#L215) · [`COMMIT`:236](../../../src/db/postgres_customer.rs#L236)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_customer_items`](../db/part-02.md#db-022) | [`INSERT`:179](../../../src/db/postgres_customer.rs#L179) · [`SELECT`:225](../../../src/db/postgres_customer.rs#L225) · [`DELETE`:256](../../../src/db/postgres_customer.rs#L256) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:213](../../../src/db/postgres_customer.rs#L213) |

**Boshqa murojaatlar** [BR-CATALOG-002](../rules/catalog.md#br-catalog-002)

## BR-CATALOG-004

[BR-CATALOG-004](../rules/catalog.md#br-catalog-004) Mahsulot kodini yoki nomini tuzatish · ERP asosiy · [Test](../coverage/catalog.md#br-catalog-004)

- **Ijrochi va qaytarish** Keyingi vakolatli tahrirchi joriy kodni ko‘rsatadi. Eski qiymatga qaytish yangi tahrir bo‘lib, orada eski kod band bo‘lgan bo‘lishi mumkin.
- **Takror va parallel amal** Bir xil original_code bilan parallel so‘rovda birinchisi kodni almashtirsa ikkinchisi eski kodni topmasligi mumkin. Javobdagi detail xatosi commitni qaytarmaydi.
- **V2 konteksti** [`AppRoutes.adminItemDetail`](../navigation.md#route-adminitemdetail)
- **So‘rov va qabul** [API-050](../http/part-03.md#api-050) `PUT /v1/mobile/admin/items/detail`
- **ERP tekshiruvi** [`update_item`:68](../../../src/core/admin/service/mutations/items.rs#L68) · [`principal_has_admin_workspace_access`:92](../../../src/core/admin/service/roles.rs#L92)
- **Tranzaksiya belgilari** [`BEGIN`:132](../../../src/db/postgres_admin_catalog/helpers.rs#L132) · [`COMMIT`:174](../../../src/db/postgres_admin_catalog/helpers.rs#L174)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`UPDATE`:304](../../../src/db/postgres_admin_catalog/helpers.rs#L304) |
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`UPDATE`:294](../../../src/db/postgres_admin_catalog/helpers.rs#L294) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:137](../../../src/db/postgres_admin_catalog/helpers.rs#L137) · [`UPDATE`:152](../../../src/db/postgres_admin_catalog/helpers.rs#L152) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`UPDATE`:319](../../../src/db/postgres_admin_catalog/helpers.rs#L319) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`UPDATE`:309](../../../src/db/postgres_admin_catalog/helpers.rs#L309) |
| [`mini_qolip_product_specs`](../db/part-09.md#db-115) | [`UPDATE`:314](../../../src/db/postgres_admin_catalog/helpers.rs#L314) |
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`UPDATE`:335](../../../src/db/postgres_admin_catalog/helpers.rs#L335) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`UPDATE`:279](../../../src/db/postgres_admin_catalog/helpers.rs#L279) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`UPDATE`:299](../../../src/db/postgres_admin_catalog/helpers.rs#L299) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`UPDATE`:358](../../../src/db/postgres_admin_catalog/helpers.rs#L358) |

## BR-CATALOG-005

[BR-CATALOG-005](../rules/catalog.md#br-catalog-005) Katalog mahsulotini o‘chirish · ERP asosiy · [Test](../coverage/catalog.md#br-catalog-005)

- **Ijrochi va qaytarish** Boshqa administrator ham faol bog‘lanishlarni chetlab o‘ta olmaydi. Yangi mahsulot yaratish o‘chgan tarixiy bog‘lanishlarni avtomatik tiklamaydi.
- **Takror va parallel amal** Kod bo‘yicha advisory lock va mahsulot satri qulfi bor. Birinchi o‘chirishdan keyingi so‘rov topilmagan kodga boradi. Parallel yangi bog‘lanishning har bir turi alohida sinalmagan.
- **V2 konteksti** [`AppRoutes.adminItemDetail`](../navigation.md#route-adminitemdetail)
- **So‘rov va qabul** [API-048](../http/part-02.md#api-048) `DELETE /v1/mobile/admin/items/detail`
- **ERP tekshiruvi** [`delete_item`:109](../../../src/core/admin/service/mutations/items.rs#L109) · [`principal_has_admin_workspace_access`:92](../../../src/core/admin/service/roles.rs#L92)
- **Tranzaksiya belgilari** [`BEGIN`:189](../../../src/db/postgres_admin_catalog/helpers.rs#L189) · [`PG_ADVISORY_XACT_LOCK`:192](../../../src/db/postgres_admin_catalog/helpers.rs#L192) · [`FOR UPDATE`:203](../../../src/db/postgres_admin_catalog/helpers.rs#L203) · [`COMMIT`:224](../../../src/db/postgres_admin_catalog/helpers.rs#L224)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:199](../../../src/db/postgres_admin_catalog/helpers.rs#L199) · [`DELETE`:214](../../../src/db/postgres_admin_catalog/helpers.rs#L214) |
| [`mini_order_products`](../db/part-05.md#db-056) | [`SELECT`:51](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L51) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:83](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L83) |
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:43](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L43) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:64](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L64) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:89](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L89) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:95](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L95) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:73](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L73) |

## BR-CATALOG-006

[BR-CATALOG-006](../rules/catalog.md#br-catalog-006) Mahsulot guruhi daraxtini o‘zgartirish · ERP asosiy · [Test](../coverage/catalog.md#br-catalog-006)

- **Ijrochi va qaytarish** Guruhga qarash bilan ota guruhni tanlash huquqi boshqa. Oldingi ota orqali qaytarishda ham joriy daraxt va mijozlar talabi qayta tekshiriladi.
- **Takror va parallel amal** Qayta ko‘chirishda o‘ziga ulash va sikl cheklovlari qoladi. Parallel ikki ota almashtirish bo‘yicha amaldagi izolyatsiya tekshirilmagan.
- **V2 konteksti** [`AppRoutes.adminItemGroupCreate`](../navigation.md#route-adminitemgroupcreate)
- **So‘rov va qabul** [API-044](../http/part-02.md#api-044) `GET /v1/mobile/admin/item-groups/tree` · [API-041](../http/part-02.md#api-041) `GET /v1/mobile/admin/item-groups` · [API-042](../http/part-02.md#api-042) `POST /v1/mobile/admin/item-groups` · [API-043](../http/part-02.md#api-043) `PUT /v1/mobile/admin/item-groups`
- **ERP tekshiruvi** [`create_item_group`:119](../../../src/core/admin/service/mutations/items.rs#L119) · [`move_item_group_parent`:141](../../../src/core/admin/service/mutations/items.rs#L141) · [`item_group_is_descendant_of`:24](../../../src/core/admin/item_customer_policy.rs#L24)
- **Tranzaksiya belgilari** [`BEGIN`:132](../../../src/db/postgres_admin_catalog_parts/part_02.rs#L132) · [`COMMIT`:157](../../../src/db/postgres_admin_catalog_parts/part_02.rs#L157)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_customer_items`](../db/part-02.md#db-022) | [`SELECT`:127](../../../src/db/postgres_admin_catalog/customer_policy.rs#L127) |
| [`mini_item_groups`](../db/part-03.md#db-037) | [`UPDATE`:137](../../../src/db/postgres_admin_catalog_parts/part_02.rs#L137) · [`SELECT`:102](../../../src/db/postgres_admin_catalog/customer_policy.rs#L102) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:112](../../../src/db/postgres_admin_catalog/customer_policy.rs#L112) |

## BR-CATALOG-007

[BR-CATALOG-007](../rules/catalog.md#br-catalog-007) Mahsulotlarni guruhga ko‘chirish · ERP asosiy · [Test](../coverage/catalog.md#br-catalog-007)

- **Ijrochi va qaytarish** Vakolatli boshqa xodim qayta ko‘chirsa yangi nishon siyosati qo‘llanadi. Oldingi turli guruhlarni bitta avtomatik bekor qilish bilan tiklash ko‘rinmadi.
- **Takror va parallel amal** Mavjud kodlar qulf ostida ko‘riladi. Qaytgan failed qatorlar boshqa qatorlarning saqlanmaganini anglatmaydi. Takrordan oldin joriy guruh va muvaffaqiyatsiz kodlar ajratiladi.
- **V2 konteksti** [`AppRoutes.adminItemBulkMove`](../navigation.md#route-adminitembulkmove)
- **So‘rov va qabul** [API-047](../http/part-02.md#api-047) `POST /v1/mobile/admin/items/bulk-move-group`
- **ERP tekshiruvi** [`move_items_to_group`:178](../../../src/core/admin/service/mutations/items.rs#L178) · [`Capability::CatalogItemBulkMove`:221](../../../src/core/authz_catalog.rs#L221)
- **Tranzaksiya belgilari** [`BEGIN`:155](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L155) · [`FOR UPDATE`:164](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L164) · [`COMMIT`:198](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L198)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:161](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L161) · [`UPDATE`:180](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L180) |

## BR-CATALOG-008

[BR-CATALOG-008](../rules/catalog.md#br-catalog-008) Mahsulot muqovasini almashtirish · ERP asosiy · [Test](../coverage/catalog.md#br-catalog-008)

- **Ijrochi va qaytarish** Tahrirchi o‘zgarishi eski expected_image_id ni yaroqli qilmaydi. Qayta almashtirishda joriy ID kerak. Buyurtma rasmini tiklash bu yo‘lga kirmaydi.
- **Takror va parallel amal** Bir xil boshlang‘ich ID bilan ikkita yozishda qulfdan keyingi tekshiruv yangi tanlovni ko‘radi. Birinchisi ID ni o‘zgartirgan bo‘lsa eski kutilma conflict beradi.
- **V2 konteksti** [`AppRoutes.adminItemDetail`](../navigation.md#route-adminitemdetail)
- **So‘rov va qabul** [API-051](../http/part-03.md#api-051) `PUT /v1/mobile/admin/items/image` · [API-052](../http/part-03.md#api-052) `GET /v1/mobile/admin/items/image/view`
- **ERP tekshiruvi** [`principal_has_admin_workspace_access`:92](../../../src/core/admin/service/roles.rs#L92)
- **Tranzaksiya belgilari** [`BEGIN`:70](../../../src/db/postgres_admin_catalog/helpers.rs#L70) · [`FOR UPDATE`:73](../../../src/db/postgres_admin_catalog/helpers.rs#L73) · [`ON CONFLICT`:103](../../../src/db/postgres_admin_catalog/helpers.rs#L103) · [`COMMIT`:114](../../../src/db/postgres_admin_catalog/helpers.rs#L114)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_item_manual_covers`](../db/part-03.md#db-038) | [`SELECT`:89](../../../src/db/postgres_admin_catalog/helpers.rs#L89) · [`INSERT`:101](../../../src/db/postgres_admin_catalog/helpers.rs#L101) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:73](../../../src/db/postgres_admin_catalog/helpers.rs#L73) |

## BR-CATALOG-009

[BR-CATALOG-009](../rules/catalog.md#br-catalog-009) Buyurtmaga mijoz ochish · ERP asosiy · [Test](../coverage/catalog.md#br-catalog-009)

- **Ijrochi va qaytarish** CustomerDirectoryManage bilan yaratilgan ref keyingi mahsulot va buyurtmada alohida ishlatiladi. Ular bekor qilinsa mijoz yozuvi o‘zi o‘chmaydi.
- **Takror va parallel amal** Telefonli ikki so‘rov dastlabki tekshiruvdan o‘tsa ham PostgreSQL da bir xil bo‘sh bo‘lmagan phone_key noyob. Faqat nom bilan yuborilganda bu kafolat yo‘q.
- **V2 konteksti** [`AppRoutes.adminCustomerCreate`](../navigation.md#route-admincustomercreate)
- **V2 holati yoki taqdimot** [`createDirectoryCustomer`:40](../../../../accord_mobile_v2/lib/src/features/directory/data/user_creation_repository.dart#L40)
- **So‘rov va qabul** [API-021](../http/part-01.md#api-021) `POST /v1/mobile/admin/customers`
- **ERP tekshiruvi** [`create_customer_name_only`:8](../../../src/core/admin/service/mutations/customers.rs#L8) · [`create_customer`:24](../../../src/core/admin/service/mutations/customers.rs#L24)
- **Tranzaksiya belgilari** [`BEGIN`:92](../../../src/db/postgres_customer.rs#L92) · [`COMMIT`:111](../../../src/db/postgres_customer.rs#L111)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_customers`](../db/part-02.md#db-023) | [`INSERT`:101](../../../src/db/postgres_customer.rs#L101) |
