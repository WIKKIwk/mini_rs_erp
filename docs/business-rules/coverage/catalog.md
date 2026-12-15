# Mahsulot va guruh chegarasi · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-catalog) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/catalog.md) · [Kirish va SQL](../trace/catalog.md) · [Sinovlar](../coverage/catalog.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-CATALOG-001

[BR-CATALOG-001](../rules/catalog.md#br-catalog-001) Mahsulotni ishlab chiqarish uchun qidirish · **VERIFIED** · qisman · rollar qisman

- **Tayanch** [`src/http/admin_route_tests/suppliers_customers.rs:165`](../../../src/http/admin_route_tests/suppliers_customers.rs#L165) `admin_customers_and_items_read_like_go` — o‘tdi [E20](../test-runs.md#e20)
- [`src/http/admin_route_tests/suppliers_customers.rs:243`](../../../src/http/admin_route_tests/suppliers_customers.rs#L243) `admin_customer_list_passes_query_to_read_port` — o‘tdi [E20](../test-runs.md#e20)
- [`src/http/gscale_route_tests/material_receipt.rs:220`](../../../src/http/gscale_route_tests/material_receipt.rs#L220) `material_taminotchi_gscale_items_are_limited_to_assigned_item_groups` — o‘tdi [E06](../test-runs.md#e06)
- [`test/admin_finished_item_detail_image_test.dart:138`](../../../../accord_mobile_v2/test/admin_finished_item_detail_image_test.dart#L138) `finished item list loads visible thumbnails and keeps selection` — o‘tdi [V08](../test-runs.md#v08)

**Tayanch natijasi** Mijozlar javobida CUST-001, guruhdagi ITEM-001 uchun Customer One qaytadi. [`tekshiruv`:174](../../../src/http/admin_route_tests/suppliers_customers.rs#L174) · [`tekshiruv`:197](../../../src/http/admin_route_tests/suppliers_customers.rs#L197) · [`tekshiruv`:198](../../../src/http/admin_route_tests/suppliers_customers.rs#L198)

**Given** GscaleCatalogRead va CatalogItemRead bor ta’minotchi faqat A guruhiga biriktirilgan, B da mavjud kod bor

**When** ro‘yxat va o‘sha kod uchun bevosita GET detail chaqiriladi

**Then** ro‘yxat B ni bermaydi. Detail handlerida CatalogItemRead yetadi, store qaytargan B tafsiloti ta’minotchi guruhiga qayta filtrlanmaydi. Bu farqning biznes talabi UNKNOWN

## BR-CATALOG-002

[BR-CATALOG-002](../rules/catalog.md#br-catalog-002) Mahsulot yaratish · **VERIFIED** · qisman · takror qisman

- **Tayanch** [`src/core/admin/service/mutations/tests.rs:38`](../../../src/core/admin/service/mutations/tests.rs#L38) `finished_goods_item_is_assigned_to_customer_on_create` — o‘tdi [E20](../test-runs.md#e20)
- [`src/core/admin/service/mutations/tests.rs:88`](../../../src/core/admin/service/mutations/tests.rs#L88) `finished_goods_code_retries_a_collision_and_preserves_customer_assignment` — o‘tdi [E20](../test-runs.md#e20)
- [`src/core/admin/service/mutations/tests.rs:138`](../../../src/core/admin/service/mutations/tests.rs#L138) `automatic_finished_goods_code_requires_name_and_other_groups_require_code` — o‘tdi [E20](../test-runs.md#e20)
- [`src/core/admin/service/mutations/tests.rs:162`](../../../src/core/admin/service/mutations/tests.rs#L162) `nested_finished_goods_group_requires_customer_and_uses_same_detail_rule` — o‘tdi [E20](../test-runs.md#e20)
- [`src/http/admin_route_tests/admin_edge_cases.rs:265`](../../../src/http/admin_route_tests/admin_edge_cases.rs#L265) `admin_item_create_returns_conflict_for_duplicate_code` — o‘tdi [E20](../test-runs.md#e20)
- [`test/admin_item_create_screen_test_auto_code_part.dart:5`](../../../../accord_mobile_v2/test/admin_item_create_screen_test_auto_code_part.dart#L5) `$group hides manual code and creates an item without it` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Yaratilgan mahsulot mijozga biriktiriladi. Ikkinchi yaratish alohida kod beradi va tekshirilgan kod 24 belgili. [`tekshiruv`:61](../../../src/core/admin/service/mutations/tests.rs#L61) · [`tekshiruv`:79](../../../src/core/admin/service/mutations/tests.rs#L79) · [`tekshiruv`:81](../../../src/core/admin/service/mutations/tests.rs#L81)

**Given** avtomatik kodli tayyor mahsulot yaratildi, javob yo‘qoldi

**When** o‘sha shakl qayta yuboriladi

**Then** haqiqiy yozuv va mijoz bog‘lanishlari soni qayd etiladi

## BR-CATALOG-003

[BR-CATALOG-003](../rules/catalog.md#br-catalog-003) Mijozni mahsulotga bog‘lash yoki yechish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/core/admin/service/mutations/tests.rs:214`](../../../src/core/admin/service/mutations/tests.rs#L214) `last_finished_goods_customer_cannot_be_unassigned` — o‘tdi [E20](../test-runs.md#e20)
- [`src/db/tests/admin_item.rs:94`](../../../src/db/tests/admin_item.rs#L94) `postgres_admin_item_update_preserves_details_and_live_references` — DB testi bajarilmadi
- [`test/admin_item_detail_screen_test.dart:216`](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L216) `links and unlinks a customer from finished item` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Oxirgi mijozni ajratish rad etiladi, qayta o‘qilganda aynan ikkinchi mijoz biriktirilgan holda qoladi. [`tekshiruv`:244](../../../src/core/admin/service/mutations/tests.rs#L244) · [`tekshiruv`:258](../../../src/core/admin/service/mutations/tests.rs#L258) · [`tekshiruv`:259](../../../src/core/admin/service/mutations/tests.rs#L259)

**Given** tayyor mahsulotning ikki mijozi bor

**When** ikki operator turli bog‘lanishni parallel o‘chiradi

**Then** bir bog‘lanish qoladi, ikkinchi o‘chirish bloklanadi

## BR-CATALOG-004

[BR-CATALOG-004](../rules/catalog.md#br-catalog-004) Mahsulot kodini yoki nomini tuzatish · **VERIFIED** · qisman · tarix qisman

- **Tayanch** [`src/http/admin_route_tests/admin_edge_cases.rs:318`](../../../src/http/admin_route_tests/admin_edge_cases.rs#L318) `admin_item_detail_and_update_are_admin_only` — o‘tdi [E20](../test-runs.md#e20)
- [`src/db/tests/admin_item.rs:94`](../../../src/db/tests/admin_item.rs#L94) `postgres_admin_item_update_preserves_details_and_live_references` — DB testi bajarilmadi
- [`src/db/tests/calculate_order.rs:8`](../../../src/db/tests/calculate_order.rs#L8) `postgres_calculate_reuse_follows_item_rename_and_recovers_only_linked_orders` — DB testi bajarilmadi
- [`test/admin_item_detail_screen_test.dart:35`](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L35) `shows full item details and edits name and code` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Tahrir javobida ITEM-UPDATED va CUST-001 ko‘rinadi, cheklangan so‘rovga 403 qaytadi. [`tekshiruv`:357](../../../src/http/admin_route_tests/admin_edge_cases.rs#L357) · [`tekshiruv`:359](../../../src/http/admin_route_tests/admin_edge_cases.rs#L359) · [`tekshiruv`:369](../../../src/http/admin_route_tests/admin_edge_cases.rs#L369)

**Given** bir materialning draft va yakunlangan kirimi, ochiq va yopiq checkouti bor

**When** code va name tahrirlanadi

**Then** joriy item, draft kirim va open checkout yangi qiymatga o‘tadi, submitted kirim va yopiq checkout tarixidagi eski qiymat ushbu yangilash bilan almashtirilmaydi

## BR-CATALOG-005

[BR-CATALOG-005](../rules/catalog.md#br-catalog-005) Katalog mahsulotini o‘chirish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/http/admin_route_tests/admin_edge_cases.rs:415`](../../../src/http/admin_route_tests/admin_edge_cases.rs#L415) `admin_item_delete_returns_conflict_while_item_is_in_active_order` — o‘tdi [E20](../test-runs.md#e20)
- [`src/db/tests/admin_item.rs:567`](../../../src/db/tests/admin_item.rs#L567) `postgres_admin_item_create_and_delete_safety_guards` — DB testi bajarilmadi
- [`test/admin_item_detail_screen_test.dart:441`](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L441) `asks for confirmation and deletes an unused item` — o‘tdi [V07](../test-runs.md#v07)
- [`test/admin_item_detail_screen_test.dart:491`](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L491) `keeps item detail open when backend blocks deletion` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Faol buyurtmadagi mahsulotni o‘chirish 409 qaytaradi, keyingi ruxsatli o‘chirish 200 oladi. [`tekshiruv`:429](../../../src/http/admin_route_tests/admin_edge_cases.rs#L429) · [`tekshiruv`:430](../../../src/http/admin_route_tests/admin_edge_cases.rs#L430) · [`tekshiruv`:443](../../../src/http/admin_route_tests/admin_edge_cases.rs#L443)

**Given** o‘chirish oldidan kodda to‘siq yo‘q, yangi ochiq material bog‘lanishi tayyorlangan

**When** bog‘lanish oldin commit qilinadi, so‘ng DELETE mahsulotni tekshiradi

**Then** DELETE rad, mahsulot ham, yangi assignment ham saqlanadi, V2 blok sababini ko‘rsatib detailni ochiq qoldiradi

## BR-CATALOG-006

[BR-CATALOG-006](../rules/catalog.md#br-catalog-006) Mahsulot guruhi daraxtini o‘zgartirish · **VERIFIED** · qisman · istisno qisman

- [`src/http/admin_route_tests/item_groups.rs:4`](../../../src/http/admin_route_tests/item_groups.rs#L4) `admin_item_group_tree_returns_parent_shape` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/admin_route_tests/item_groups.rs:23`](../../../src/http/admin_route_tests/item_groups.rs#L23) `admin_item_group_create_returns_item_group_shape` — o‘tdi [E18](../test-runs.md#e18)
- **Tayanch** [`src/http/admin_route_tests/item_groups.rs:60`](../../../src/http/admin_route_tests/item_groups.rs#L60) `admin_item_group_parent_move_returns_item_group_shape` — o‘tdi [E18](../test-runs.md#e18)
- [`src/core/admin/item_customer_policy.rs:98`](../../../src/core/admin/item_customer_policy.rs#L98) `cycles_stop_without_classifying_the_group` — o‘tdi [E20](../test-runs.md#e20)
- [`src/core/admin/service/mutations/tests.rs:263`](../../../src/core/admin/service/mutations/tests.rs#L263) `customerless_items_cannot_be_reclassified_as_finished_goods` — o‘tdi [E20](../test-runs.md#e20)
- [`test/admin_item_group_customer_policy_test.dart:42`](../../../../accord_mobile_v2/test/admin_item_group_customer_policy_test.dart#L42) `customer rule terminates safely on cyclic group data` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Xomashyo guruhi muvaffaqiyatli ko‘chadi, bilvosita sikl yaratish 400 oladi. [`tekshiruv`:73](../../../src/http/admin_route_tests/item_groups.rs#L73) · [`tekshiruv`:75](../../../src/http/admin_route_tests/item_groups.rs#L75) · [`tekshiruv`:119](../../../src/http/admin_route_tests/item_groups.rs#L119)

**Given** ota bo‘sh, ikki pog‘ona pastda mijozsiz mahsulot bor

**When** ota Tayyor mahsulot ostiga o‘tkaziladi

**Then** eski parent saqlanadi va quyi daraxt buzilmaydi

## BR-CATALOG-007

[BR-CATALOG-007](../rules/catalog.md#br-catalog-007) Mahsulotlarni guruhga ko‘chirish · **VERIFIED** · qisman

- **Tayanch** [`src/core/admin/service/mutations/tests.rs:263`](../../../src/core/admin/service/mutations/tests.rs#L263) `customerless_items_cannot_be_reclassified_as_finished_goods` — o‘tdi [E20](../test-runs.md#e20)
- [`test/admin_item_detail_screen_test.dart:137`](../../../../accord_mobile_v2/test/admin_item_detail_screen_test.dart#L137) `changes item group and refreshes finished goods state` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Mijozsiz mahsulotni ommaviy ko‘chirish va ota guruhni o‘zgartirish rad etiladi. Upsert urinishidan so‘ng ham ota guruh All Item Groups bo‘lib qoladi. [`tekshiruv`:283](../../../src/core/admin/service/mutations/tests.rs#L283) · [`tekshiruv`:300](../../../src/core/admin/service/mutations/tests.rs#L300) · [`tekshiruv`:328](../../../src/core/admin/service/mutations/tests.rs#L328)

**Given** A, A va B kodlaridan faqat A mavjud, A boshqa guruhda

**When** mijoz talab qilmaydigan guruhga uchala yozuv yuboriladi

**Then** requested_count = 2, updated_count = 1, failed_count = 1, faqat A ko‘chadi, B topilmagani alohida qaytadi

## BR-CATALOG-008

[BR-CATALOG-008](../rules/catalog.md#br-catalog-008) Mahsulot muqovasini almashtirish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/http/admin_route_tests/suppliers_customers.rs:4`](../../../src/http/admin_route_tests/suppliers_customers.rs#L4) `item_cover_upload_checks_permissions_and_payload` — o‘tdi [E20](../test-runs.md#e20)
- [`test/admin_finished_item_detail_image_test.dart:57`](../../../../accord_mobile_v2/test/admin_finished_item_detail_image_test.dart#L57) `cover replacement saves only after confirmation` — o‘tdi [V08](../test-runs.md#v08)

**Tayanch natijasi** Ruxsatga qarab javob kodi tekshiriladi, yaroqsiz rasm item_cover_invalid_image va katta yuklama 413 qaytaradi. [`tekshiruv`:17](../../../src/http/admin_route_tests/suppliers_customers.rs#L17) · [`tekshiruv`:19](../../../src/http/admin_route_tests/suppliers_customers.rs#L19) · [`tekshiruv`:25](../../../src/http/admin_route_tests/suppliers_customers.rs#L25)

**Given** ikki administrator bir avtomatik ID ni ko‘rgan

**When** birinchi qo‘lda muqova qo‘ygach ikkinchisi yozadi

**Then** ikkinchi yozuv rad, order rasmi va yangi muqova saqlanadi

## BR-CATALOG-009

[BR-CATALOG-009](../rules/catalog.md#br-catalog-009) Buyurtmaga mijoz ochish · **VERIFIED** · faqat ijobiy misol · ijobiy

- **Tayanch** [`src/http/admin_route_tests/sales_permissions.rs:116`](../../../src/http/admin_route_tests/sales_permissions.rs#L116) `sales_creates_only_customers_and_finished_products` — o‘tdi [E24](../test-runs.md#e24)

**Tayanch natijasi** SalesManager nom va telefon bilan mijoz yaratganda 200, CUST-NEW va yuborilgan nom qaytadi. [`tekshiruv`:145](../../../src/http/admin_route_tests/sales_permissions.rs#L145) · [`tekshiruv`:146](../../../src/http/admin_route_tests/sales_permissions.rs#L146) · [`tekshiruv`:147](../../../src/http/admin_route_tests/sales_permissions.rs#L147)

**Given** PostgreSQL sinovida bitta raqam bo‘shliqli va bo‘shliqsiz shaklda ikki so‘rovga kiritilgan, dastlabki qidiruv ikkalasida ham bo‘sh

**When** ikki yaratish tranzaksiyasi parallel saqlanadi

**Then** bo‘sh bo‘lmagan phone_key uchun birgina CUST- yozuvi, ikkinchi INSERT phone already exists xatosi. Faqat mijoz ochish bilan mahsulot yoki xarita yaratilmaydi
