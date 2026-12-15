# Mahsulot va guruh chegarasi

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-catalog) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/catalog.md) · [Kirish va SQL](../trace/catalog.md) · [Sinovlar](../coverage/catalog.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-CATALOG-001

**Mahsulotni ishlab chiqarish uchun qidirish** — buyurtma va material tanlovini rol doirasida berish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`material_taminotchi`](../roles/material_taminotchi.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`GET /v1/mobile/admin/items`](../http/part-02.md#api-045) · [`GET /v1/mobile/admin/items/uoms`](../http/part-03.md#api-053) · [`GET /v1/mobile/admin/items/detail`](../http/part-03.md#api-049) · [`GET /v1/mobile/admin/customers`](../http/part-01.md#api-020) · [`GET /v1/mobile/admin/customers/list`](../http/part-02.md#api-025) · [`GET /v1/mobile/admin/customers/detail`](../http/part-01.md#api-022)
- **Shart va natija** Ro‘yxatga boshlang‘ich CatalogItemRead, CatalogItemCreate yoki GscaleCatalogRead. Oddiy GET uchun CatalogItemRead, material_taminotchi uchun GscaleCatalogRead va tayinlangan guruhlar. UOM va detail uchun AdminAccess yoki CatalogItemRead. Mijoz tanlash uchun CustomerDirectoryRead.
- **Rad va istisno** Savdo yo‘lida tayyor mahsulotdan tashqari guruh yoki detail bloklanadi, customer detail da code tozalanadi. Ta’minotchi ro‘yxatining guruh filtri boshqa endpointda bor deb olinmaydi.
- **Ta’sir va saqlanadigan holat** Oddiy yo‘lda include_combos va Tayyor mahsulot guruhi birga bo‘lsa Combo ham olinadi. include_images qo‘shimcha ko‘rinishni ochadi. O‘qish buyurtma yaratmaydi.
- **ERP** [`src/http/handlers/admin/customers.rs:281`](../../../src/http/handlers/admin/customers.rs#L281) `items` · [`src/http/handlers/admin/customers.rs:349`](../../../src/http/handlers/admin/customers.rs#L349) `items` · [`src/http/handlers/admin/customers.rs:51`](../../../src/http/handlers/admin/customers.rs#L51) `customer_list` · [`src/http/handlers/admin/customers.rs:119`](../../../src/http/handlers/admin/customers.rs#L119) `customer_detail` · [`src/http/handlers/admin/items.rs:101`](../../../src/http/handlers/admin/items.rs#L101) `item_uoms` · [`src/http/handlers/admin/items.rs:123`](../../../src/http/handlers/admin/items.rs#L123) `item_detail`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart:201`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L201) `adminItemsPage` · [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart:409`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L409) `adminItemDetail` · [`lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart:106`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L106) `adminCustomerDetail`
- **Saqlash** [`src/db/postgres_admin_catalog_parts/part_01.rs:181`](../../../src/db/postgres_admin_catalog_parts/part_01.rs#L181) `items_page_in_groups`
- **Tekshiruv** **ERP** [`admin_customers_and_items_read_like_go`:165](../../../src/http/admin_route_tests/suppliers_customers.rs#L165) · o‘tdi [E20](../test-runs.md#e20). [Testlar va yetishmagan ssenariy](../coverage/catalog.md#br-catalog-001) · [Iz](../trace/catalog.md#br-catalog-001)
- **O‘zgarish ta’siri** [BR-PLAN-005](../rules/plan.md#br-plan-005) Ko‘p mahsulotli kadrni hisoblash · [BR-BATCH-001](../rules/batch.md#br-batch-001) GScale material vazifalari va katalogi · [BR-ACCESS-012](../rules/access.md#br-access-012) Ta’minotchi va material guruhini boshqarish

## BR-CATALOG-002

**Mahsulot yaratish** — tayyor mahsulotni mijoz bilan birga kiritish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/admin/items`](../http/part-02.md#api-046)
- **Shart va natija** CatalogItemCreate. Tayyor mahsulotning o‘zi yoki avlodi uchun nom va haqiqiy mijoz majburiy. Kod serverda olinadi, to‘qnashuv bo‘lsa jami besh urinish. Boshqa guruh uchun kod kerak.
- **Rad va istisno** material_taminotchi bu yo‘ldan yarata olmaydi. Sales faqat mijoz talab qiluvchi guruhda. Combo guruhi band, oddiy yaratish bloklanadi. Faqat nomda o‘xshash so‘z bo‘lishi yetmaydi.
- **Ta’sir va saqlanadigan holat** PostgreSQL siyosatni qulflab guruhni qayta tekshiradi, mini_items va kerak bo‘lsa mini_customer_items bir tranzaksiyada. Ikkinchi store bilan sinxronlash undan keyin. Takroriy POST uchun bir xil avtomatik kod kafolati yo‘q.
- **ERP** [`src/http/handlers/admin/customers.rs:390`](../../../src/http/handlers/admin/customers.rs#L390) `items` · [`src/core/admin/service/mutations/items.rs:9`](../../../src/core/admin/service/mutations/items.rs#L9) `create_item` · [`src/core/admin/item_customer_policy.rs:9`](../../../src/core/admin/item_customer_policy.rs#L9) `item_group_requires_customer` · [`src/app/admin_catalog_overlay_writes.rs:136`](../../../src/app/admin_catalog_overlay_writes.rs#L136) `create_item_with_customer`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart:339`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L339) `adminCreateItem`
- **Saqlash** [`src/db/postgres_admin_catalog/item_customer_writes.rs:25`](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L25) `insert_item_with_customer`
- **Tekshiruv** **ERP** [`finished_goods_item_is_assigned_to_customer_on_create`:38](../../../src/core/admin/service/mutations/tests.rs#L38) · o‘tdi [E20](../test-runs.md#e20). [Testlar va yetishmagan ssenariy](../coverage/catalog.md#br-catalog-002) · [Iz](../trace/catalog.md#br-catalog-002)
- **O‘zgarish ta’siri** [BR-PLAN-006](../rules/plan.md#br-plan-006) Combo yaratish yoki yangi revision ochish · [BR-CATALOG-003](../rules/catalog.md#br-catalog-003) Mijozni mahsulotga bog‘lash yoki yechish · [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) Mahsulot guruhi daraxtini o‘zgartirish

## BR-CATALOG-003

**Mijozni mahsulotga bog‘lash yoki yechish** — tayyor mahsulotning oxirgi mijozini saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/customers/items/add`](../http/part-01.md#api-023) · [`DELETE /v1/mobile/admin/customers/items/remove`](../http/part-01.md#api-024)
- **Shart va natija** CustomerItemAssign, amaldagi mijoz va item_code. PostgreSQL INSERT da mavjud bog‘lanish takrori o‘tkaziladi. Olib tashlashda avval servis, keyin store tekshiradi.
- **Rad va istisno** O‘chirilgan mijoz topilmaydi. Mijoz talab qiluvchi mahsulotning oxirgi bog‘lanishini o‘chirish rad. Mavjud bo‘lmagan bog‘lanish uchun tranzaksiya bo‘sh tugashi mumkin.
- **Ta’sir va saqlanadigan holat** Overlay customer_store mavjud bo‘lsa aynan unga yuboradi. O‘chirishda umumiy siyosat va mahsulot satri qulflanadi. Natijada mijoz detail qayta olinadi. Avvalgi Combo keyingi tekshiruvdan o‘tmasligi mumkin.
- **ERP** [`src/http/handlers/admin/customers_mutations.rs:66`](../../../src/http/handlers/admin/customers_mutations.rs#L66) `customer_item_add` · [`src/http/handlers/admin/customers_mutations.rs:90`](../../../src/http/handlers/admin/customers_mutations.rs#L90) `customer_item_remove` · [`src/core/admin/service/mutations/customers.rs:86`](../../../src/core/admin/service/mutations/customers.rs#L86) `unassign_customer_item` · [`src/app/admin_catalog_overlay_writes.rs:86`](../../../src/app/admin_catalog_overlay_writes.rs#L86) `assign_customer_item`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart:103`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L103) `adminAssignCustomerItem` · [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart:129`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L129) `adminRemoveCustomerItem`
- **Saqlash** [`src/db/postgres_customer.rs:173`](../../../src/db/postgres_customer.rs#L173) `assign_customer_item` · [`src/db/postgres_customer.rs:200`](../../../src/db/postgres_customer.rs#L200) `unassign_customer_item_guarded`
- **Tekshiruv** **ERP** [`last_finished_goods_customer_cannot_be_unassigned`:214](../../../src/core/admin/service/mutations/tests.rs#L214) · o‘tdi [E20](../test-runs.md#e20). [Testlar va yetishmagan ssenariy](../coverage/catalog.md#br-catalog-003) · [Iz](../trace/catalog.md#br-catalog-003)
- **O‘zgarish ta’siri** [BR-PLAN-005](../rules/plan.md#br-plan-005) Ko‘p mahsulotli kadrni hisoblash · [BR-PLAN-008](../rules/plan.md#br-plan-008) Combo bilan orderni tekshirish · [BR-CATALOG-007](../rules/catalog.md#br-catalog-007) Mahsulotlarni guruhga ko‘chirish

## BR-CATALOG-004

**Mahsulot kodini yoki nomini tuzatish** — joriy material va asbob ma’lumotlarini mos qoldirish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`PUT /v1/mobile/admin/items/detail`](../http/part-03.md#api-050)
- **Shart va natija** Admin ish maydoni (AdminAccess yoki brigader va BrigaderAccess), original_code, code va name bo‘sh emas. Mavjud mahsulot yangi code va name oladi.
- **Rad va istisno** Begona kod bilan registrdan qat’i nazar dublikat rad. Eski kod topilmasa NotFound. Ayni eski kod bilan qayta yuborish har doim muvaffaqiyatli emas.
- **Ta’sir va saqlanadigan holat** Bir tranzaksiya mini_items va bog‘liq joriy yozuvlarni, jumladan xomashyo, tayyor zaxira, qolip, RPS, mos tezkor andozani yangilaydi. GScale da faqat draft, checkout da open sharti bor. Commitdan keyin detail qayta o‘qiladi. Arxivdagi har bir JSON yangilanadi degan kafolat yo‘q.
- **ERP** [`src/http/handlers/admin/items.rs:165`](../../../src/http/handlers/admin/items.rs#L165) `item_detail` · [`src/core/admin/service/mutations/items.rs:68`](../../../src/core/admin/service/mutations/items.rs#L68) `update_item` · [`src/app/admin_catalog_overlay_writes.rs:154`](../../../src/app/admin_catalog_overlay_writes.rs#L154) `update_item` · [`src/http/handlers/admin/system/auth.rs:52`](../../../src/http/handlers/admin/system/auth.rs#L52) `require_capability` · [`src/core/admin/service/roles.rs:92`](../../../src/core/admin/service/roles.rs#L92) `principal_has_admin_workspace_access`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart:71`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart#L71) `adminUpdateItem`
- **Saqlash** [`src/db/postgres_admin_catalog/helpers.rs:121`](../../../src/db/postgres_admin_catalog/helpers.rs#L121) `update_item_identity` · [`src/db/postgres_admin_catalog/helpers.rs:272`](../../../src/db/postgres_admin_catalog/helpers.rs#L272) `update_operational_item_projections`
- **Tekshiruv** **ERP** [`admin_item_detail_and_update_are_admin_only`:318](../../../src/http/admin_route_tests/admin_edge_cases.rs#L318) · o‘tdi [E20](../test-runs.md#e20). [Testlar va yetishmagan ssenariy](../coverage/catalog.md#br-catalog-004) · [Iz](../trace/catalog.md#br-catalog-004)
- **O‘zgarish ta’siri** [BR-PLAN-001](../rules/plan.md#br-plan-001) Hisob andozasini o‘qish va qayta ishlatish · [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) Mahsulot va qolip katalogi · [BR-BATCH-002](../rules/batch.md#br-batch-002) RPS partiya ochish · [BR-STOCK-012](../rules/stock.md#br-stock-012) Xomashyo qoldig‘i va hodisalarini ko‘rish

## BR-CATALOG-005

**Katalog mahsulotini o‘chirish** — faol ishlab chiqarish havolalarini uzmaslik. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`DELETE /v1/mobile/admin/items/detail`](../http/part-02.md#api-048)
- **Shart va natija** Admin ish maydoni (AdminAccess yoki brigader va BrigaderAccess) va bo‘sh bo‘lmagan mavjud kod. PostgreSQL kod uchun advisory lock, mahsulotni olib tekshirish va DELETE ni bir tranzaksiyada bajaradi.
- **Rad va istisno** Faol order, aktiv qoldiq, kutilayotgan kirim, faol RPS, qolip amali, tezkor andoza yoki ochiq material bog‘lanishi to‘sadi. Sabablar belgilangan tartibda tekshiriladi.
- **Ta’sir va saqlanadigan holat** Rad bo‘lsa mahsulot saqlanadi. V2 bloklanganda detailni yopmaydi. O‘chgan kodning takroriy so‘rovi NotFound bo‘lishi mumkin. Avtomatik qayta yaratish yo‘li aniqlanmadi.
- **ERP** [`src/http/handlers/admin/items.rs:183`](../../../src/http/handlers/admin/items.rs#L183) `item_detail` · [`src/core/admin/service/mutations/items.rs:109`](../../../src/core/admin/service/mutations/items.rs#L109) `delete_item` · [`src/app/admin_catalog_overlay_writes.rs:199`](../../../src/app/admin_catalog_overlay_writes.rs#L199) `delete_item` · [`src/http/handlers/admin/system/auth.rs:52`](../../../src/http/handlers/admin/system/auth.rs#L52) `require_capability` · [`src/core/admin/service/roles.rs:92`](../../../src/core/admin/service/roles.rs#L92) `principal_has_admin_workspace_access`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart:206`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart#L206) `adminDeleteItem`
- **Saqlash** [`src/db/postgres_admin_catalog/helpers.rs:180`](../../../src/db/postgres_admin_catalog/helpers.rs#L180) `delete_item_safely` · [`src/db/postgres_admin_catalog/item_delete_safety.rs:5`](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L5) `item_delete_blocker` · [`src/db/postgres_admin_catalog/item_delete_safety.rs:34`](../../../src/db/postgres_admin_catalog/item_delete_safety.rs#L34) `active_order_uses_item`
- **Tekshiruv** **ERP** [`admin_item_delete_returns_conflict_while_item_is_in_active_order`:415](../../../src/http/admin_route_tests/admin_edge_cases.rs#L415) · o‘tdi [E20](../test-runs.md#e20). [Testlar va yetishmagan ssenariy](../coverage/catalog.md#br-catalog-005) · [Iz](../trace/catalog.md#br-catalog-005)
- **O‘zgarish ta’siri** [BR-PLAN-002](../rules/plan.md#br-plan-002) Tezkor andozani saqlash · [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) Qolipni ishchiga berish · [BR-MATERIAL-002](../rules/material.md#br-material-002) Material bog‘lash · [BR-BATCH-002](../rules/batch.md#br-batch-002) RPS partiya ochish

## BR-CATALOG-006

**Mahsulot guruhi daraxtini o‘zgartirish** — guruh avlodlariga mijoz talabini to‘g‘ri tatbiq etish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`material_taminotchi`](../roles/material_taminotchi.md)
- **Kirish** [`GET /v1/mobile/admin/item-groups/tree`](../http/part-02.md#api-044) · [`GET /v1/mobile/admin/item-groups`](../http/part-02.md#api-041) · [`POST /v1/mobile/admin/item-groups`](../http/part-02.md#api-042) · [`PUT /v1/mobile/admin/item-groups`](../http/part-02.md#api-043)
- **Shart va natija** Ro‘yxatga CatalogItemGroupRead, tree uchun bu yoki GscaleCatalogRead. Ta’minotchi tree da o‘z doirasida. Yozishga CatalogItemGroupManage. Bo‘sh parent uchun All Item Groups.
- **Rad va istisno** Ildizni ko‘chirish, o‘ziga yoki siklga ulash rad. Yangi ota sabab mijozsiz mahsulotga majburiy talab paydo bo‘lsa PostgreSQL ko‘chirishni qaytaradi.
- **Ta’sir va saqlanadigan holat** Parent yozilgach, commitdan oldin butun quyi daraxt qayta tekshiriladi. Mavjud siklni o‘qishda cheksiz yurilmaydi. O‘zgarish guruhga biriktirilgan ta’minotchi doirasiga ham tegadi.
- **ERP** [`src/http/handlers/admin/customers_parts/item_group_tree.rs:1`](../../../src/http/handlers/admin/customers_parts/item_group_tree.rs#L1) `item_group_tree` · [`src/http/handlers/admin/customers.rs:460`](../../../src/http/handlers/admin/customers.rs#L460) `item_groups` · [`src/core/admin/service/mutations/items.rs:119`](../../../src/core/admin/service/mutations/items.rs#L119) `create_item_group` · [`src/core/admin/service/mutations/items.rs:141`](../../../src/core/admin/service/mutations/items.rs#L141) `move_item_group_parent` · [`src/core/admin/item_customer_policy.rs:24`](../../../src/core/admin/item_customer_policy.rs#L24) `item_group_is_descendant_of`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_item_groups.dart:26`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_item_groups.dart#L26) `adminItemGroupTree`
- **Saqlash** [`src/db/postgres_admin_catalog_parts/part_02.rs:125`](../../../src/db/postgres_admin_catalog_parts/part_02.rs#L125) `move_item_group_parent` · [`src/db/postgres_admin_catalog/customer_policy.rs:95`](../../../src/db/postgres_admin_catalog/customer_policy.rs#L95) `customerless_items_in_subtree`
- **Tekshiruv** **ERP** [`admin_item_group_parent_move_returns_item_group_shape`:60](../../../src/http/admin_route_tests/item_groups.rs#L60) · o‘tdi [E18](../test-runs.md#e18). [Testlar va yetishmagan ssenariy](../coverage/catalog.md#br-catalog-006) · [Iz](../trace/catalog.md#br-catalog-006)
- **O‘zgarish ta’siri** [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) Mahsulot yaratish · [BR-CATALOG-007](../rules/catalog.md#br-catalog-007) Mahsulotlarni guruhga ko‘chirish · [BR-ACCESS-012](../rules/access.md#br-access-012) Ta’minotchi va material guruhini boshqarish

## BR-CATALOG-007

**Mahsulotlarni guruhga ko‘chirish** — bir nechta kodga bir xil guruh siyosatini qo‘llash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/items/bulk-move-group`](../http/part-02.md#api-047)
- **Shart va natija** CatalogItemBulkMove, normallashtirilgan kodlar va yangi guruh bo‘sh emas. Mavjud mos kodlar birga yoziladi.
- **Rad va istisno** Mijoz talab qiluvchi guruhda mijozsiz mahsulot operatsiyani to‘xtatadi. Topilmagan kodlar uchun alohida failed natija bor, buni butun tranzaksiya rad bo‘lishi bilan tenglashtirmang.
- **Ta’sir va saqlanadigan holat** PostgreSQL siyosat qulfi ostida mavjud kodlarni qayta tekshiradi. Javob requested_count, updated_count va failed_count ni ajratadi. Yangi guruh keyingi material filtri va order tanloviga ta’sir qiladi.
- **ERP** [`src/http/handlers/admin/system/catalog.rs:3`](../../../src/http/handlers/admin/system/catalog.rs#L3) `items_bulk_move_group` · [`src/core/admin/service/mutations/items.rs:178`](../../../src/core/admin/service/mutations/items.rs#L178) `move_items_to_group` · [`src/app/admin_catalog_overlay_writes.rs:254`](../../../src/app/admin_catalog_overlay_writes.rs#L254) `update_item_groups_bulk` · [`src/core/authz_catalog.rs:221`](../../../src/core/authz_catalog.rs#L221) `Capability::CatalogItemBulkMove`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart:319`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart#L319) `adminMoveItemsToGroup`
- **Saqlash** [`src/db/postgres_admin_catalog/item_customer_writes.rs:138`](../../../src/db/postgres_admin_catalog/item_customer_writes.rs#L138) `update_item_groups_bulk_atomic`
- **Tekshiruv** **ERP** [`customerless_items_cannot_be_reclassified_as_finished_goods`:263](../../../src/core/admin/service/mutations/tests.rs#L263) · o‘tdi [E20](../test-runs.md#e20). [Testlar va yetishmagan ssenariy](../coverage/catalog.md#br-catalog-007) · [Iz](../trace/catalog.md#br-catalog-007)
- **O‘zgarish ta’siri** [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) Mahsulot guruhi daraxtini o‘zgartirish · [BR-CATALOG-003](../rules/catalog.md#br-catalog-003) Mijozni mahsulotga bog‘lash yoki yechish · [BR-STOCK-016](../rules/stock.md#br-stock-016) Materialga mos orderni topish

## BR-CATALOG-008

**Mahsulot muqovasini almashtirish** — buyurtma tarixidagi rasmga tegmasdan katalogni yangilash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`PUT /v1/mobile/admin/items/image`](../http/part-03.md#api-051) · [`GET /v1/mobile/admin/items/image/view`](../http/part-03.md#api-052)
- **Shart va natija** PUT uchun admin ish maydoni (AdminAccess yoki brigader va BrigaderAccess), kod, 1 baytdan 6 MiB gacha yaroqli tasvir va expected_image_id. GET uchun admin ish maydoni (AdminAccess yoki brigader va BrigaderAccess) yoki CatalogItemRead, tegishli kod va image_id.
- **Rad va istisno** Combo yoki tayyor mahsulotga kirmagan guruhda qo‘lda almashtirish yo‘q. Qulf olingach amaldagi qo‘lda yoki avtomatik tanlangan ID qayta o‘qiladi. Mos kelmasa conflict.
- **Ta’sir va saqlanadigan holat** mini_item_manual_covers ga alohida image_id, body va updated_by yoziladi. Asl order va uning tasviri o‘zgarmaydi. Eski ID bilan takroriy PUT ham konfliktga tushishi mumkin.
- **ERP** [`src/http/handlers/admin/items.rs:12`](../../../src/http/handlers/admin/items.rs#L12) `replace_item_cover` · [`src/http/handlers/admin/items.rs:59`](../../../src/http/handlers/admin/items.rs#L59) `item_cover_image` · [`src/http/handlers/admin/system/auth.rs:52`](../../../src/http/handlers/admin/system/auth.rs#L52) `require_capability` · [`src/core/admin/service/roles.rs:92`](../../../src/core/admin/service/roles.rs#L92) `principal_has_admin_workspace_access`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart:25`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart#L25) `adminReplaceItemCover` · [`lib/src/core/api/admin/mobile_api_order_images.dart:25`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_order_images.dart#L25) `adminItemCoverImageUrl`
- **Saqlash** [`src/db/postgres_admin_catalog/helpers.rs:63`](../../../src/db/postgres_admin_catalog/helpers.rs#L63) `save_manual_item_cover` · [`src/db/postgres_admin_catalog/helpers.rs:96`](../../../src/db/postgres_admin_catalog/helpers.rs#L96) `save_manual_item_cover`
- **Tekshiruv** **ERP** [`item_cover_upload_checks_permissions_and_payload`:4](../../../src/http/admin_route_tests/suppliers_customers.rs#L4) · o‘tdi [E20](../test-runs.md#e20). [Testlar va yetishmagan ssenariy](../coverage/catalog.md#br-catalog-008) · [Iz](../trace/catalog.md#br-catalog-008)
- **O‘zgarish ta’siri** [BR-PLAN-004](../rules/plan.md#br-plan-004) Hisob rasmini saqlash va ko‘rish · [BR-HISTORY-013](../rules/history.md#br-history-013) Buyurtma fotosini olish · [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) Mahsulotni ishlab chiqarish uchun qidirish

## BR-CATALOG-009

**Buyurtmaga mijoz ochish** — tayyor mahsulot va reja uchun mijoz ref olish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`sales_manager`](../roles/sales_manager.md)
- **Kirish** [`POST /v1/mobile/admin/customers`](../http/part-01.md#api-021)
- **Shart va natija** CustomerDirectoryManage, bo‘sh bo‘lmagan nom. Telefon bo‘sh bo‘lsa faqat nom bilan yaratish yo‘li. Berilgan telefon normallashtiriladi.
- **Rad va istisno** Yaroqsiz yoki topilgan mijozlar orasida ayni raqam bo‘lsa rad. Tekshiruv 50 talik sahifa bilan cheklangan. Telefon bo‘sh bo‘lganda nomning o‘zi takroriy so‘rovni aniqlovchi kalit emas. PostgreSQL da raqamlardan tuzilgan bo‘sh bo‘lmagan phone_key uchun qisman UNIQUE indeks parallel dublikatni ham to‘sadi. Shu indeks xatosi phone already exists ga o‘giriladi.
- **Ta’sir va saqlanadigan holat** Overlay PostgreSQL ishlatsa mini_customer_ref_seq dan CUST- ref olinadi, mini_customers ga yoziladi. Keyingi mahsulot va order boshqa so‘rovlarda, ular rad etilishi bu yozuvni bekor qilmaydi.
- **ERP** [`src/http/handlers/admin/customers.rs:34`](../../../src/http/handlers/admin/customers.rs#L34) `customers` · [`src/core/admin/service/mutations/customers.rs:8`](../../../src/core/admin/service/mutations/customers.rs#L8) `create_customer_name_only` · [`src/core/admin/service/mutations/customers.rs:24`](../../../src/core/admin/service/mutations/customers.rs#L24) `create_customer` · [`src/app/admin_catalog_overlay_writes.rs:34`](../../../src/app/admin_catalog_overlay_writes.rs#L34) `create_customer`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart:357`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart#L357) `adminCreateCustomer` · [`lib/src/features/directory/data/user_creation_repository.dart:40`](../../../../accord_mobile_v2/lib/src/features/directory/data/user_creation_repository.dart#L40) `createDirectoryCustomer`
- **Saqlash** [`src/db/postgres_customer.rs:78`](../../../src/db/postgres_customer.rs#L78) `create_customer` · [`migrations/postgres/0003_erp_data_integrity.sql:138`](../../../migrations/postgres/0003_erp_data_integrity.sql#L138) `phone_key` · [`migrations/postgres/0003_erp_data_integrity.sql:140`](../../../migrations/postgres/0003_erp_data_integrity.sql#L140) `idx_mini_customers_phone_key_unique` · [`src/db/postgres_customer.rs:271`](../../../src/db/postgres_customer.rs#L271) `map_customer_write_error`
- **Tekshiruv** **ERP** [`sales_creates_only_customers_and_finished_products`:116](../../../src/http/admin_route_tests/sales_permissions.rs#L116) · o‘tdi [E24](../test-runs.md#e24). [Testlar va yetishmagan ssenariy](../coverage/catalog.md#br-catalog-009) · [Iz](../trace/catalog.md#br-catalog-009)
- **O‘zgarish ta’siri** [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) Mahsulot yaratish · [BR-PLAN-005](../rules/plan.md#br-plan-005) Ko‘p mahsulotli kadrni hisoblash · [BR-MAP-014](../rules/map.md#br-map-014) Telegramdan pending qabul qilish · [BR-MAP-006](../rules/map.md#br-map-006) Buyurtma ochish
