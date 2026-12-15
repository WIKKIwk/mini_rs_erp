# Inventar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Ombor mas’uli, apparat scope va olib tashlash](../operations/14-inventar.md#whassign) | 37 | 5 | 29 | 3 | 0 | 0 | 5 |
| [Inventar, vaqtinchalik joy va omborga qaytarish](../operations/14-inventar.md#place) | 48 | 5 | 24 | 19 | 0 | 0 | 5 |
| [Rulon yoki aktivni boshqa omborga so‘rash](../operations/14-inventar.md#transreq) | 48 | 5 | 29 | 14 | 0 | 0 | 5 |
| [Ikki tomonlama tasdiq, jo‘natish va qabul](../operations/14-inventar.md#transit) | 60 | 10 | 11 | 39 | 0 | 0 | 10 |
| [Transferni rad etish, bekor qilish va takrorlash](../operations/14-inventar.md#transvoid) | 56 | 1 | 22 | 33 | 0 | 0 | 1 |
| [Xomashyo qoldig‘i, voqealar va orderga nomzod](../operations/14-inventar.md#stock) | 17 | 0 | 12 | 5 | 0 | 0 | 0 |
| [Mavjud xomashyoni tuzatish yoki yashirish](../operations/14-inventar.md#stockedit) | 16 | 0 | 8 | 8 | 0 | 0 | 0 |
| [Xomashyo yorlig‘ini qayta chiqarish va tasdiq](../operations/14-inventar.md#stockprint) | 33 | 4 | 11 | 18 | 0 | 0 | 4 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## WHASSIGN

### Ombor mas’uli, apparat scope va olib tashlash

**Flutter va state** · [`_loadAssignedWarehouses` · admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart:11](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart#L11) · [`_save` · admin_warehouses_screen_widgets_part_01.dart:244](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen_widgets_part_01.dart#L244) · [`adminWarehouseItemRolls` · mobile_api_admin_items_MobileApiAdminItems_methods_01.dart:291](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L291) · [`adminCreateWarehouse` · mobile_api_admin_items_MobileApiAdminItems_methods_03.dart:137](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L137) · [`adminDeleteWarehouse` · mobile_api_admin_items_MobileApiAdminItems_methods_03.dart:219](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L219) · [`adminAssignWarehouse` · mobile_api_admin_items_MobileApiAdminItems_methods_03.dart:310](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L310) · [`adminWarehouseSummaries` · mobile_api_admin_items_MobileApiAdminItems_methods_02.dart:203](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L203) · [`adminWarehouseItemsPage` · mobile_api_admin_items_MobileApiAdminItems_methods_01.dart:244](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart#L244) · [`adminWarehouseAssignments` · mobile_api_admin_items_MobileApiAdminItems_methods_03.dart:253](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L253) · [`inventoryAssets` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart:129](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L129)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/warehouses` · `GET /v1/mobile/admin/warehouses/summary` · `GET /v1/mobile/admin/warehouses/items` · `GET /v1/mobile/admin/warehouses/items/rolls` · `POST /v1/mobile/admin/warehouses` · `DELETE /v1/mobile/admin/warehouses` · `GET /v1/mobile/admin/warehouses/assignments` · `POST /v1/mobile/admin/warehouses/assignments` · `DELETE /v1/mobile/admin/warehouses/assignments` · `GET /v1/mobile/admin/inventory/assets`

**Router** · [`inventory_and_system_routes` · inventory_and_system.rs:35](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L35) · [`inventory_and_system_routes` · inventory_and_system.rs:41](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L41) · [`inventory_and_system_routes` · inventory_and_system.rs:45](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L45) · [`inventory_and_system_routes` · inventory_and_system.rs:49](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L49) · [`inventory_and_system_routes` · inventory_and_system.rs:53](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L53) · [`inventory_and_system_routes` · inventory_and_system.rs:8](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L8)

**Ruxsat** · Warehouse yaratishda map.manage, chiqindi uchun qo‘shimcha admin.access. DELETE va assignments POST/DELETE admin workspace. warehouse nomi va apparatus ID mustaqil.

**ERP, domen va saqlash** · [`validate_warehouse_assignee` · warehouses.rs:382](../../../src/http/handlers/admin/system/warehouses.rs#L382) · [`warehouse_list_scope` · warehouses.rs:426](../../../src/http/handlers/admin/system/warehouses.rs#L426) · [`assign_warehouse` · part_01.rs:349](../../../src/core/warehouses_parts/part_01.rs#L349) · [`warehouses` · warehouses.rs:9](../../../src/http/handlers/admin/system/warehouses.rs#L9) · [`warehouse_summaries` · warehouses.rs:132](../../../src/http/handlers/admin/system/warehouses.rs#L132) · [`warehouse_items` · warehouses.rs:187](../../../src/http/handlers/admin/system/warehouses.rs#L187) · [`warehouse_item_rolls` · warehouses.rs:242](../../../src/http/handlers/admin/system/warehouses.rs#L242) · [`assigned_warehouse_scope` · warehouses.rs:439](../../../src/http/handlers/admin/system/warehouses.rs#L439) · [`warehouses` · warehouses.rs:32](../../../src/http/handlers/admin/system/warehouses.rs#L32) · [`warehouses` · warehouses.rs:45](../../../src/http/handlers/admin/system/warehouses.rs#L45) · [`normalize_warehouse` · part_01.rs:420](../../../src/core/warehouses_parts/part_01.rs#L420) · [`warehouse_assignments` · warehouses.rs:300](../../../src/http/handlers/admin/system/warehouses.rs#L300) · [`assign_warehouse` · part_01.rs:348](../../../src/core/warehouses_parts/part_01.rs#L348) · [`warehouse_stock_rolls` · part_01.rs:390](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L390) · [`put_warehouse` · part_01.rs:62](../../../src/db/postgres_warehouse_impl_parts/part_01.rs#L62) · [`delete_warehouse` · part_02.rs:111](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L111) · [`put_warehouse_assignment` · part_02.rs:3](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L3) · [`delete_warehouse_assignment` · part_02.rs:72](../../../src/db/postgres_warehouse_impl_parts/part_02.rs#L72)

**Yaqin testlar** · [`warehouse_items_are_filtered_searched_and_paginated_on_the_backend` · warehouses_groups.rs:45](../../../src/http/admin_route_tests/warehouses_groups.rs#L45) · [`material_taminotchi_warehouses_are_limited_to_assigned_warehouses` · warehouses_groups.rs:905](../../../src/http/admin_route_tests/warehouses_groups.rs#L905) · [`werka_without_assignment_gets_an_empty_warehouse_catalog` · warehouses_groups.rs:1010](../../../src/http/admin_route_tests/warehouses_groups.rs#L1010) · [`material_taminotchi_warehouse_summary_uses_assigned_warehouses_only` · warehouses_groups.rs:1032](../../../src/http/admin_route_tests/warehouses_groups.rs#L1032) · [`werka_warehouse_summary_and_items_use_assigned_warehouse_scope` · warehouses_groups.rs:1067](../../../src/http/admin_route_tests/warehouses_groups.rs#L1067) · [`admin_can_create_general_warehouse_and_list_it_for_gscale` · warehouses_groups.rs:573](../../../src/http/admin_route_tests/warehouses_groups.rs#L573) · [`admin_deletes_empty_warehouse_and_its_assignments` · warehouses_groups.rs:794](../../../src/http/admin_route_tests/warehouses_groups.rs#L794) · [`warehouse_products_require_confirmation_and_active_reservations_block_delete` · warehouses_groups.rs:845](../../../src/http/admin_route_tests/warehouses_groups.rs#L845) · [`apparatus_compatibility_scope_survives_display_name_rename` · warehouses_groups.rs:421](../../../src/http/admin_route_tests/warehouses_groups.rs#L421) · [`legacy_true_warehouse_scope_remains_name_keyed` · warehouses_groups.rs:500](../../../src/http/admin_route_tests/warehouses_groups.rs#L500) · [`apparatus_assignment_rejects_syntactically_valid_nonexistent_id` · warehouses_groups.rs:629](../../../src/http/admin_route_tests/warehouses_groups.rs#L629) · [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662) · [`admin_can_remove_one_warehouse_assignment` · warehouses_groups.rs:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735) · [`material_taminotchi_sees_only_own_warehouse_assignments` · warehouses_groups.rs:1219](../../../src/http/admin_route_tests/warehouses_groups.rs#L1219)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Inventar, vaqtinchalik joy va omborga qaytarish](../operations/14-inventar.md#place)

**Obyektlar** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-WHASSIGN-001](../operations/14-inventar.md#cr-whassign-001) | D1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-WHASSIGN-002](../operations/14-inventar.md#cr-whassign-002) | D1 → W1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-003](../operations/14-inventar.md#cr-whassign-003) | D1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-WHASSIGN-004](../operations/14-inventar.md#cr-whassign-004) | D1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-WHASSIGN-005](../operations/14-inventar.md#cr-whassign-005) | D1 → C1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WHASSIGN-006](../operations/14-inventar.md#cr-whassign-006) | G1 → C1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WHASSIGN-007](../operations/14-inventar.md#cr-whassign-007) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-008](../operations/14-inventar.md#cr-whassign-008) | D1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-009](../operations/14-inventar.md#cr-whassign-009) | D1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-010](../operations/14-inventar.md#cr-whassign-010) | D1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-011](../operations/14-inventar.md#cr-whassign-011) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-012](../operations/14-inventar.md#cr-whassign-012) | D1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-013](../operations/14-inventar.md#cr-whassign-013) | G1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-014](../operations/14-inventar.md#cr-whassign-014) | G1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-015](../operations/14-inventar.md#cr-whassign-015) | G1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-016](../operations/14-inventar.md#cr-whassign-016) | G1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-017](../operations/14-inventar.md#cr-whassign-017) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-018](../operations/14-inventar.md#cr-whassign-018) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-019](../operations/14-inventar.md#cr-whassign-019) | G1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-020](../operations/14-inventar.md#cr-whassign-020) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-021](../operations/14-inventar.md#cr-whassign-021) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-022](../operations/14-inventar.md#cr-whassign-022) | D1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-023](../operations/14-inventar.md#cr-whassign-023) | D1 → B1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-024](../operations/14-inventar.md#cr-whassign-024) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-025](../operations/14-inventar.md#cr-whassign-025) | G1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-026](../operations/14-inventar.md#cr-whassign-026) | G1 → B1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-027](../operations/14-inventar.md#cr-whassign-027) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-WHASSIGN-028](../operations/14-inventar.md#cr-whassign-028) | D1 → D1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-WHASSIGN-029](../operations/14-inventar.md#cr-whassign-029) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-030](../operations/14-inventar.md#cr-whassign-030) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-031](../operations/14-inventar.md#cr-whassign-031) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-032](../operations/14-inventar.md#cr-whassign-032) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-033](../operations/14-inventar.md#cr-whassign-033) | P1 → D1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-034](../operations/14-inventar.md#cr-whassign-034) | Q1 → G1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-035](../operations/14-inventar.md#cr-whassign-035) | T1 → D1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-036](../operations/14-inventar.md#cr-whassign-036) | W1 → D1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WHASSIGN-037](../operations/14-inventar.md#cr-whassign-037) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-WHASSIGN-001

**admin#1 → material_taminotchi#1** · P1 · COVERED

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. P bitta haqiqiy omborga biriktirilgan.

**When** material_taminotchi#1 tegishli kirish bilan ombor va mas’ullarni qayta o‘qiydi.

**Then** List, summary va assignment bo‘yicha o‘z doirasi. P va W faqat assignment scope dagi ro‘yxatni ko‘radi. Haqiqiy ombor nomi canonical apparatus ID bilan almashtirilmaydi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `GET /v1/mobile/admin/warehouses` · `GET /v1/mobile/admin/warehouses/summary` · `GET /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#whassign).

Aniq dalil — [`material_taminotchi_warehouses_are_limited_to_assigned_warehouses` · warehouses_groups.rs:905](../../../src/http/admin_route_tests/warehouses_groups.rs#L905) · [`material_taminotchi_warehouse_summary_uses_assigned_warehouses_only` · warehouses_groups.rs:1032](../../../src/http/admin_route_tests/warehouses_groups.rs#L1032) · [`material_taminotchi_sees_only_own_warehouse_assignments` · warehouses_groups.rs:1219](../../../src/http/admin_route_tests/warehouses_groups.rs#L1219). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-WHASSIGN-002

**admin#1 → werka#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Mas’ul ombori yo‘q.

**When** werka#1 tegishli kirish bilan ombor va mas’ullarni qayta o‘qiydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Bo‘sh ro‘yxat, yashirin umumiy ruxsat yo‘q. P va W faqat assignment scope dagi ro‘yxatni ko‘radi. Haqiqiy ombor nomi canonical apparatus ID bilan almashtirilmaydi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** W1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `GET /v1/mobile/admin/warehouses` · `GET /v1/mobile/admin/warehouses/summary` · `GET /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`werka_without_assignment_gets_an_empty_warehouse_catalog` · warehouses_groups.rs:1010](../../../src/http/admin_route_tests/warehouses_groups.rs#L1010).

#### CR-WHASSIGN-003

**admin#1 → aparatchi#1** · P1 · COVERED

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. A1 profili worker.level=Brigader, lokal warehouse.

**When** admin#1 aynan aparatchi#1 ni omborga biriktiradi.

**Then** Bu G loginidan alohida. Assignment saqlanadi. A login G ga aylanmaydi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#whassign).

Aniq dalil — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-WHASSIGN-004

**admin#1 → aparatchi#1** · P1 · COVERED

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. A1 profili worker.level=Master.

**When** admin#1 aynan aparatchi#1 ni mas’ul qiladi.

**Then** Nomi yaqin bo‘lsa ham ruxsatli daraja emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#whassign).

Aniq dalil — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:701](../../../src/http/admin_route_tests/warehouses_groups.rs#L701). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-WHASSIGN-005

**admin#1 → chiqindi_qabulchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Chiqindi uchun mas’ul va mavjud profil.

**When** admin#1 chiqindi_qabulchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Faqat waste ombor. Oddiy ombor yoki apparat assignment turi emas. C ning faol quti siklidagi qabul yo‘li real warehouse bilan cheklanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_items_are_filtered_searched_and_paginated_on_the_backend` · warehouses_groups.rs:45](../../../src/http/admin_route_tests/warehouses_groups.rs#L45) · [`material_taminotchi_warehouses_are_limited_to_assigned_warehouses` · warehouses_groups.rs:905](../../../src/http/admin_route_tests/warehouses_groups.rs#L905). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WHASSIGN-006

**brigader#1 → chiqindi_qabulchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Chiqindi uchun mas’ul va mavjud profil.

**When** brigader#1 chiqindi_qabulchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Faqat waste ombor. Oddiy ombor yoki apparat assignment turi emas. C ning faol quti siklidagi qabul yo‘li real warehouse bilan cheklanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_items_are_filtered_searched_and_paginated_on_the_backend` · warehouses_groups.rs:45](../../../src/http/admin_route_tests/warehouses_groups.rs#L45) · [`material_taminotchi_warehouses_are_limited_to_assigned_warehouses` · warehouses_groups.rs:905](../../../src/http/admin_route_tests/warehouses_groups.rs#L905). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WHASSIGN-007

**admin#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 qolipchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-008

**admin#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 tayyorlov_masteri#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-009

**admin#1 → homashyo_rezkachi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 homashyo_rezkachi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-010

**admin#1 → metalayzer#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 metalayzer#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-011

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 brigader#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-012

**admin#1 → werka#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** admin#1 werka#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-013

**brigader#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 qolipchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-014

**brigader#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 tayyorlov_masteri#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-015

**brigader#1 → homashyo_rezkachi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 homashyo_rezkachi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-016

**brigader#1 → metalayzer#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 metalayzer#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-017

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 brigader#1 ni mas’ul qiladi.

**Then** Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-018

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 brigader#2 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-019

**brigader#1 → werka#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 werka#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-020

**brigader#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Maqsad rol validate_warehouse_assignee orqali o‘tadi.

**When** brigader#1 material_taminotchi#1 ni mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Warehouse mavjudligi, tur va rol bo‘yicha tekshiriladi. Biriktirish avtomatik inventory.movement.manage bermaydi. Mas’ul yozuvi saqlanadi va warehouse_assignment xabari chiqariladi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-021

**admin#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** admin#1 rezka_master#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-022

**admin#1 → tayyorlov_ishchisi#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** admin#1 tayyorlov_ishchisi#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-023

**admin#1 → boyoqchi#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** admin#1 boyoqchi#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-024

**brigader#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** brigader#1 rezka_master#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-025

**brigader#1 → tayyorlov_ishchisi#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** brigader#1 tayyorlov_ishchisi#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-026

**brigader#1 → boyoqchi#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Mazkur login warehouse assignee sifatida tanlandi.

**When** brigader#1 boyoqchi#1 ni omborga mas’ul qiladi.

**Then** validate_warehouse_assignee ro‘yxatida yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers` · warehouses_groups.rs:662](../../../src/http/admin_route_tests/warehouses_groups.rs#L662).

#### CR-WHASSIGN-027

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Bo‘sh ombor, assignment mavjud.

**When** admin#1 bo‘sh omborni o‘chiradi.

**Then** Omborni o‘chirganda tegishli assignment ham ketadi. Keyingi ro‘yxat va assignmentda nom qaytmaydi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `DELETE /v1/mobile/admin/warehouses`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#whassign).

Aniq dalil — [`admin_deletes_empty_warehouse_and_its_assignments` · warehouses_groups.rs:794](../../../src/http/admin_route_tests/warehouses_groups.rs#L794). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-WHASSIGN-028

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Mahsulotning faol rezervi mavjud.

**When** admin#1 omborni o‘chiradi.

**Then** Tasdiq ham faol rezervni chetlab o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/warehouses`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#whassign).

Aniq dalil — [`warehouse_products_require_confirmation_and_active_reservations_block_delete` · warehouses_groups.rs:845](../../../src/http/admin_route_tests/warehouses_groups.rs#L845). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-WHASSIGN-029

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Bitta aniq assignmentni olib tashlash.

**When** brigader#1 assignmentni o‘chiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Ombor va apparat kaliti chalkashmasligi kerak. Faqat tanlangan bog‘lanish ketadi. Oldingi harakatlar va actor saqlanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `DELETE /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`admin_can_remove_one_warehouse_assignment` · warehouses_groups.rs:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735).

#### CR-WHASSIGN-030

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Bitta aniq assignmentni olib tashlash.

**When** admin#1 assignmentni o‘chiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Ombor va apparat kaliti chalkashmasligi kerak. Faqat tanlangan bog‘lanish ketadi. Oldingi harakatlar va actor saqlanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `DELETE /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`admin_can_remove_one_warehouse_assignment` · warehouses_groups.rs:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735).

#### CR-WHASSIGN-031

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 omborni yoki unga tegishli rolni tayyorlagan. Bitta aniq assignmentni olib tashlash.

**When** admin#2 assignmentni o‘chiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Ombor va apparat kaliti chalkashmasligi kerak. Faqat tanlangan bog‘lanish ketadi. Oldingi harakatlar va actor saqlanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** D2 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `DELETE /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`admin_can_remove_one_warehouse_assignment` · warehouses_groups.rs:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735).

#### CR-WHASSIGN-032

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. Bitta aniq assignmentni olib tashlash.

**When** brigader#2 assignmentni o‘chiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Ombor va apparat kaliti chalkashmasligi kerak. Faqat tanlangan bog‘lanish ketadi. Oldingi harakatlar va actor saqlanadi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G2 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `DELETE /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`admin_can_remove_one_warehouse_assignment` · warehouses_groups.rs:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735).

#### CR-WHASSIGN-033

**material_taminotchi#1 → admin#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 omborni yoki unga tegishli rolni tayyorlagan. Orada ayni warehouse uchun so‘nggi ruxsat olib tashlandi.

**When** material_taminotchi#1 olib tashlangan warehouse bo‘yicha assets so‘raydi.

**Then** Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/inventory/assets`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`admin_can_remove_one_warehouse_assignment` · warehouses_groups.rs:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735).

#### CR-WHASSIGN-034

**qolipchi#1 → brigader#1 → qolipchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 omborni yoki unga tegishli rolni tayyorlagan. Orada ayni warehouse uchun so‘nggi ruxsat olib tashlandi.

**When** qolipchi#1 olib tashlangan warehouse bo‘yicha assets so‘raydi.

**Then** Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/inventory/assets`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`admin_can_remove_one_warehouse_assignment` · warehouses_groups.rs:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735).

#### CR-WHASSIGN-035

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 omborni yoki unga tegishli rolni tayyorlagan. Orada ayni warehouse uchun so‘nggi ruxsat olib tashlandi.

**When** tayyorlov_masteri#1 olib tashlangan warehouse bo‘yicha assets so‘raydi.

**Then** Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/inventory/assets`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`admin_can_remove_one_warehouse_assignment` · warehouses_groups.rs:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735).

#### CR-WHASSIGN-036

**werka#1 → admin#1 → werka#1** · P1 · PARTIALLY_COVERED

**Given** werka#1 omborni yoki unga tegishli rolni tayyorlagan. Orada ayni warehouse uchun so‘nggi ruxsat olib tashlandi.

**When** werka#1 olib tashlangan warehouse bo‘yicha assets so‘raydi.

**Then** Eski ro‘yxatdan ayni warehouse bilan yangi inventar so‘rovi bloklanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/inventory/assets`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`admin_can_remove_one_warehouse_assignment` · warehouses_groups.rs:735](../../../src/http/admin_route_tests/warehouses_groups.rs#L735).

#### CR-WHASSIGN-037

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 omborni yoki unga tegishli rolni tayyorlagan. G1 A1 ga ombor tayinlaydi. A1 darajasi Brigader va login faol.

**When** brigader#1 aparatchi#1 ni omborga mas’ul qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — G ning manager doirasi, ombor turi va A ning haqiqiy darajasi tekshiriladi. P va W faqat assignment scope dagi ro‘yxatni ko‘radi. Haqiqiy ombor nomi canonical apparatus ID bilan almashtirilmaydi. Mas’ulni olib tashlagach eski QR bilan keyingi yozish huquqi qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** biriktirish nishoni va joriy doira · **Keyin** shart bajarilsa assignment alohida, sessiya egasi avtomatik almashmaydi.

**So‘rov** · `POST /v1/mobile/admin/warehouses/assignments`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#whassign).

Yaqin test — [`warehouse_items_are_filtered_searched_and_paginated_on_the_backend` · warehouses_groups.rs:45](../../../src/http/admin_route_tests/warehouses_groups.rs#L45) · [`material_taminotchi_warehouses_are_limited_to_assigned_warehouses` · warehouses_groups.rs:905](../../../src/http/admin_route_tests/warehouses_groups.rs#L905). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PLACE

### Inventar, vaqtinchalik joy va omborga qaytarish

**Flutter va state** · [`_relocateSelectedAssets` · inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart:260](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L260) · [`_relocate` · inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart:334](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L334) · [`inventoryAssets` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart:129](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L129) · [`inventoryRelocate` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart:230](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L230) · [`inventoryRelocateBatch` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart:340](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L340) · [`inventoryReturnToWarehousesBatch` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart:87](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L87) · [`_openLive` · inventory_view_store.dart:216](../../../../accord_mobile_v2/lib/src/core/inventory/inventory_view_store.dart#L216) · [`inventoryLocations` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart:19](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart#L19) · [`inventoryTransfers` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart:150](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L150) · [`inventoryCreateTransfer` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart:293](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L293) · [`adminWarehouseLiveUri` · mobile_api.dart:496](../../../../accord_mobile_v2/lib/src/core/api/mobile_api.dart#L496)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/inventory/locations` · `GET /v1/mobile/admin/inventory/assets` · `GET /v1/mobile/admin/inventory/transfers` · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch` · `GET /v1/mobile/admin/inventory/live` · `GET /v1/mobile/admin/warehouses/live`

**Router** · [`inventory_and_system_routes` · inventory_and_system.rs:4](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L4) · [`inventory_and_system_routes` · inventory_and_system.rs:8](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L8) · [`inventory_and_system_routes` · inventory_and_system.rs:28](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L28) · [`inventory_and_system_routes` · inventory_and_system.rs:16](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L16) · [`inventory_and_system_routes` · inventory_and_system.rs:20](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L20) · [`inventory_and_system_routes` · inventory_and_system.rs:24](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L24) · [`inventory_and_system_routes` · inventory_and_system.rs:12](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L12) · [`inventory_and_system_routes` · inventory_and_system.rs:37](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L37)

**Ruxsat** · inventory.movement.manage bilan D/G, P, Q, mos A yoki W. T uchun preparation.access va faqat raw_material. Amaldagi ombor nomi va admin workspace alohida. A ning warehouse assignmentida worker.level=Brigader talab qilinadi.  T da relocation va return POST alohida yopiq.

**ERP, domen va saqlash** · [`inventory_actor` · inventory_movements.rs:298](../../../src/http/handlers/admin/system/inventory_movements.rs#L298) · [`require_inventory_access` · inventory_movements.rs:316](../../../src/http/handlers/admin/system/inventory_movements.rs#L316) · [`can_manage_warehouse` · part_01.rs:407](../../../src/core/inventory_movements_parts/part_01.rs#L407) · [`authz_catalog` · authz_catalog.rs:31](../../../src/core/authz_catalog.rs#L31) · [`inventory_relocations` · inventory_movements.rs:158](../../../src/http/handlers/admin/system/inventory_movements.rs#L158) · [`inventory_returns_batch` · inventory_movements.rs:212](../../../src/http/handlers/admin/system/inventory_movements.rs#L212) · [`inventory_asset_rows` · inventory_movements.rs:42](../../../src/http/handlers/admin/system/inventory_movements.rs#L42) · [`assets` · part_02.rs:62](../../../src/core/inventory_movements_parts/part_02.rs#L62) · [`inventory_relocations` · inventory_movements.rs:151](../../../src/http/handlers/admin/system/inventory_movements.rs#L151) · [`inventory_relocations_batch` · inventory_movements.rs:175](../../../src/http/handlers/admin/system/inventory_movements.rs#L175) · [`normalize_asset_selectors` · part_02.rs:241](../../../src/core/inventory_movements_parts/part_02.rs#L241) · [`inventory_returns_batch` · inventory_movements.rs:205](../../../src/http/handlers/admin/system/inventory_movements.rs#L205) · [`return_to_warehouses_batch` · part_02.rs:142](../../../src/core/inventory_movements_parts/part_02.rs#L142) · [`inventory_live` · inventory_live.rs:82](../../../src/http/handlers/admin/system/inventory_live.rs#L82) · [`validate_subscriptions` · inventory_live.rs:111](../../../src/http/handlers/admin/system/inventory_live.rs#L111) · [`warehouse_live` · warehouse_live.rs:4](../../../src/http/handlers/admin/warehouse_live.rs#L4) · [`assets` · part_01.rs:128](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L128) · [`transfers` · part_02.rs:344](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L344) · [`relocate` · part_01.rs:184](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L184) · [`relocate_batch` · part_01.rs:307](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L307) · [`relocate_batch_assets_tx` · part_01.rs:342](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L342) · [`ensure_asset_available` · part_01.rs:562](../../../src/db/postgres_inventory_movements_parts/part_01.rs#L562) · [`return_to_warehouses_batch` · part_02.rs:3](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L3) · [`return_to_warehouses_batch` · part_02.rs:39](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L39) · [`warehouse_location_id_tx` · part_03.rs:46](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L46)

**Yaqin testlar** · [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4) · [`inventory_list_metadata_is_opt_in` · inventory_list_metadata_tests.rs:50](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L50) · [`test · state assets are shared regardless of who placed them` · inventory_movements_test.dart:182](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L182) · [`batch_relocation_is_atomic_when_an_asset_is_unavailable` · inventory_movements_inline_tests.rs:279](../../../src/core/inventory_movements_inline_tests.rs#L279) · [`relocation_cannot_change_custody_warehouse` · inventory_movements_inline_tests.rs:487](../../../src/core/inventory_movements_inline_tests.rs#L487) · [`state_relocation_preserves_custody_and_quantity` · inventory_movements.rs:222](../../../src/http/admin_route_tests/inventory_movements.rs#L222) · [`test · state relocation preserves quantity and custody` · inventory_movements_test.dart:164](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L164) · [`postgres_material_relocations_return_committed_assets_and_replay_safely` · inventory_movements.rs:114](../../../src/db/tests/inventory_movements.rs#L114) · [`batch_return_sends_each_state_asset_to_its_custody_warehouse` · inventory_movements_inline_tests.rs:387](../../../src/core/inventory_movements_inline_tests.rs#L387) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116) · [`test · selected state assets return to their own warehouses` · inventory_movements_test.dart:1048](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L1048) · [`inventory_live_delta_replaces_only_changed_rows_and_backfills_window` · inventory_live_tests.rs:6](../../../src/http/handlers/admin/system/inventory_live_tests.rs#L6) · [`inventory_live_bounds_and_fingerprints_are_scope_and_query_sensitive` · inventory_live_tests.rs:31](../../../src/http/handlers/admin/system/inventory_live_tests.rs#L31) · [`inventory_live_material_scope_deltas_resume_and_revocation` · inventory_live.rs:144](../../../src/http/admin_route_tests/inventory_live.rs#L144) · [`test · committed write cancels stale initial HTTP before publishing` · inventory_view_store_test.dart:245](../../../../accord_mobile_v2/test/inventory_view_store_test.dart#L245) · [`test · authorization reset clears all windows and blocks same-scope reuse` · inventory_view_store_test.dart:324](../../../../accord_mobile_v2/test/inventory_view_store_test.dart#L324) · [`test · authorization reset clears visible rows and reports permission` · inventory_live_screen_test.dart:111](../../../../accord_mobile_v2/test/inventory_live_screen_test.dart#L111)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PLACE-001](../operations/14-inventar.md#cr-place-001) | T1 → T1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PLACE-002](../operations/14-inventar.md#cr-place-002) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-003](../operations/14-inventar.md#cr-place-003) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PLACE-004](../operations/14-inventar.md#cr-place-004) | P1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PLACE-005](../operations/14-inventar.md#cr-place-005) | P1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PLACE-006](../operations/14-inventar.md#cr-place-006) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PLACE-007](../operations/14-inventar.md#cr-place-007) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-008](../operations/14-inventar.md#cr-place-008) | P1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-009](../operations/14-inventar.md#cr-place-009) | Q1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-010](../operations/14-inventar.md#cr-place-010) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-011](../operations/14-inventar.md#cr-place-011) | P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-012](../operations/14-inventar.md#cr-place-012) | P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-013](../operations/14-inventar.md#cr-place-013) | Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-014](../operations/14-inventar.md#cr-place-014) | Q1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-015](../operations/14-inventar.md#cr-place-015) | D1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-016](../operations/14-inventar.md#cr-place-016) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-017](../operations/14-inventar.md#cr-place-017) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-018](../operations/14-inventar.md#cr-place-018) | G1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-019](../operations/14-inventar.md#cr-place-019) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-020](../operations/14-inventar.md#cr-place-020) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-021](../operations/14-inventar.md#cr-place-021) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-022](../operations/14-inventar.md#cr-place-022) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-023](../operations/14-inventar.md#cr-place-023) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-024](../operations/14-inventar.md#cr-place-024) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-025](../operations/14-inventar.md#cr-place-025) | Q1 → Q1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-026](../operations/14-inventar.md#cr-place-026) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-027](../operations/14-inventar.md#cr-place-027) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-028](../operations/14-inventar.md#cr-place-028) | A1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-029](../operations/14-inventar.md#cr-place-029) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PLACE-030](../operations/14-inventar.md#cr-place-030) | P1 → Q1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-031](../operations/14-inventar.md#cr-place-031) | Q1 → P1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-032](../operations/14-inventar.md#cr-place-032) | P1 → D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-033](../operations/14-inventar.md#cr-place-033) | D1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-034](../operations/14-inventar.md#cr-place-034) | G1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-035](../operations/14-inventar.md#cr-place-035) | P1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-036](../operations/14-inventar.md#cr-place-036) | Q1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-037](../operations/14-inventar.md#cr-place-037) | A1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-038](../operations/14-inventar.md#cr-place-038) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-039](../operations/14-inventar.md#cr-place-039) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-040](../operations/14-inventar.md#cr-place-040) | Q1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-041](../operations/14-inventar.md#cr-place-041) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-042](../operations/14-inventar.md#cr-place-042) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-043](../operations/14-inventar.md#cr-place-043) | A1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-044](../operations/14-inventar.md#cr-place-044) | T1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-045](../operations/14-inventar.md#cr-place-045) | T1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-046](../operations/14-inventar.md#cr-place-046) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-047](../operations/14-inventar.md#cr-place-047) | T1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PLACE-048](../operations/14-inventar.md#cr-place-048) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PLACE-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. O‘z warehouse, xomashyo.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T uchun relocation POST 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#place).

Aniq dalil — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:80](../../../src/http/admin_route_tests/inventory_movements.rs#L80). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-PLACE-002

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Begona tayyorlov ombori.

**When** tayyorlov_masteri#2 begona ombordagi assets ni so‘raydi.

**Then** T2 ga biriktirilmagan ombor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:77](../../../src/http/admin_route_tests/inventory_movements.rs#L77).

#### CR-PLACE-003

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. State ga chiqdi.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Transferdan avval o‘z omboriga qaytishi shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#place).

Aniq dalil — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-PLACE-004

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Batchdagi bir aktiv band.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Barcha tanlov o‘zgarishsiz qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#place).

Aniq dalil — [`batch_relocation_is_atomic_when_an_asset_is_unavailable` · inventory_movements_inline_tests.rs:279](../../../src/core/inventory_movements_inline_tests.rs#L279). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-PLACE-005

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Relocation bilan ombor egasini o‘zgartirish.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Ikki tomonli transfer tartibi talab qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#place).

Aniq dalil — [`relocation_cannot_change_custody_warehouse` · inventory_movements_inline_tests.rs:487](../../../src/core/inventory_movements_inline_tests.rs#L487). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-PLACE-006

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. State dagi ikki aktiv turli custody omborlarga tegishli.

**When** material_taminotchi#1 batch return qiladi.

**Then** Har bir aktiv asl omboriga. Har biri o‘z warehouse locationiga qaytadi. Miqdor va custody o‘zgarmaydi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#place).

Aniq dalil — [`batch_return_sends_each_state_asset_to_its_custody_warehouse` · inventory_movements_inline_tests.rs:387](../../../src/core/inventory_movements_inline_tests.rs#L387). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-PLACE-007

**material_taminotchi#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-008

**material_taminotchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-009

**qolipchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-010

**qolipchi#1 → qolipchi#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-011

**material_taminotchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-012

**material_taminotchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-013

**qolipchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-014

**qolipchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-015

**admin#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-016

**admin#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-017

**brigader#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-018

**brigader#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-019

**admin#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-020

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-021

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-022

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-023

**brigader#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-024

**brigader#1 → brigader#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** brigader#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-025

**qolipchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-026

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-027

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** aparatchi#2 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-028

**aparatchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-029

**material_taminotchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Asl warehouse boshqaruvi va aktiv statusi qayta tekshiriladi.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Boshqa actor bilan operatsiya uchun ham joriy scope va ruxsatli asset zarur. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116).

#### CR-PLACE-030

**material_taminotchi#1 → qolipchi#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. O‘rtadagi mas’ul state ga qo‘ygan. Oxirgi shaxs qaytarmoqda.

**When** material_taminotchi#1 tanlangan aktivlarni qaytaradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Turli joydan yig‘ishda custody bo‘yicha har bir huquqni qayta tekshirish. Barchasi o‘z omborida yoki tranzaksiya to‘liq bekor. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`batch_return_sends_each_state_asset_to_its_custody_warehouse` · inventory_movements_inline_tests.rs:387](../../../src/core/inventory_movements_inline_tests.rs#L387). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-031

**qolipchi#1 → material_taminotchi#1 → qolipchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. O‘rtadagi mas’ul state ga qo‘ygan. Oxirgi shaxs qaytarmoqda.

**When** qolipchi#1 tanlangan aktivlarni qaytaradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Turli joydan yig‘ishda custody bo‘yicha har bir huquqni qayta tekshirish. Barchasi o‘z omborida yoki tranzaksiya to‘liq bekor. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`batch_return_sends_each_state_asset_to_its_custody_warehouse` · inventory_movements_inline_tests.rs:387](../../../src/core/inventory_movements_inline_tests.rs#L387). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-032

**material_taminotchi#1 → admin#1 → qolipchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. O‘rtadagi mas’ul state ga qo‘ygan. Oxirgi shaxs qaytarmoqda.

**When** qolipchi#1 tanlangan aktivlarni qaytaradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Turli joydan yig‘ishda custody bo‘yicha har bir huquqni qayta tekshirish. Barchasi o‘z omborida yoki tranzaksiya to‘liq bekor. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`batch_return_sends_each_state_asset_to_its_custody_warehouse` · inventory_movements_inline_tests.rs:387](../../../src/core/inventory_movements_inline_tests.rs#L387). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-033

**admin#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-034

**brigader#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-035

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-036

**qolipchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-037

**aparatchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Custody warehouse T ga biriktirilgan bo‘lishi ham mumkin.

**When** tayyorlov_masteri#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** T preparation inventarini ko‘rishi va transfer yuborishi generic relocation huquqi bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-038

**admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-039

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-040

**qolipchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-041

**aparatchi#1 → admin#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-042

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-043

**aparatchi#1 → qolipchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-044

**tayyorlov_masteri#1 → admin#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** admin#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-045

**tayyorlov_masteri#1 → brigader#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** brigader#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-046

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** material_taminotchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-047

**tayyorlov_masteri#1 → qolipchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** qolipchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PLACE-048

**tayyorlov_masteri#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 mas’ul ombordagi ishlab chiqarish uchun kerakli aktivni qayd qilgan. Aktiv xomashyo va bo‘sh. Joriy joy va custody ma’lum.

**When** aparatchi#1 aktivni vaqtincha joyga o‘tkazadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Oldin kim ro‘yxatga olgani yetarli emas. Yangi actor warehouse hamda harakat huquqiga ega bo‘lishi kerak. A da mos daraja shart. custody_warehouse va qty saqlanadi. Faqat fizik joy va harakat tarixi o‘zgaradi. Xomashyo bo‘lsa ishlab chiqarish ko‘rinishi yangilanadi. State dagi aktivni transferdan avval o‘z omboriga qaytarish kerak.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/relocations` · `POST /v1/mobile/admin/inventory/relocations/batch` · `POST /v1/mobile/admin/inventory/returns/batch`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#place).

Yaqin test — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`inventory_list_metadata_denies_other_roles_and_unknown_repository_state` · inventory_list_metadata_tests.rs:4](../../../src/core/inventory_movements_parts/inventory_list_metadata_tests.rs#L4). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## TRANSREQ

### Rulon yoki aktivni boshqa omborga so‘rash

**Flutter va state** · [`_requestTransfer` · inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart:349](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L349) · [`_transferWarehouseRolls` · preparation_warehouse_rolls.dart:165](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_warehouse_rolls.dart#L165) · [`inventoryTransfers` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart:150](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L150) · [`inventoryCreateTransfer` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart:293](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L293)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/inventory/transfers` · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Router** · [`inventory_and_system_routes` · inventory_and_system.rs:28](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L28) · [`inventory_and_system_routes` · inventory_and_system.rs:32](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L32)

**Ruxsat** · inventory.movement.manage bilan D/G, P, Q, mos A yoki W. T uchun preparation.access va faqat raw_material. Amaldagi ombor nomi va admin workspace alohida. A ning warehouse assignmentida worker.level=Brigader talab qilinadi.  Manba va maqsad farqli. Ikkalasi ham aynan bir actor assignmentida bo‘lsagina ichki transfer.

**ERP, domen va saqlash** · [`inventory_actor` · inventory_movements.rs:298](../../../src/http/handlers/admin/system/inventory_movements.rs#L298) · [`require_inventory_access` · inventory_movements.rs:316](../../../src/http/handlers/admin/system/inventory_movements.rs#L316) · [`can_manage_warehouse` · part_01.rs:407](../../../src/core/inventory_movements_parts/part_01.rs#L407) · [`authz_catalog` · authz_catalog.rs:31](../../../src/core/authz_catalog.rs#L31) · [`manages_transfer_internally` · part_01.rs:419](../../../src/core/inventory_movements_parts/part_01.rs#L419) · [`create_transfer` · part_02.rs:175](../../../src/core/inventory_movements_parts/part_02.rs#L175) · [`inventory_transfers` · inventory_movements.rs:235](../../../src/http/handlers/admin/system/inventory_movements.rs#L235) · [`create_transfer` · part_02.rs:153](../../../src/core/inventory_movements_parts/part_02.rs#L153) · [`create_transfer` · part_02.rs:113](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L113) · [`create_transfer_in_scope_tx` · part_02.rs:155](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L155) · [`create_transfer_in_scope_tx` · part_02.rs:221](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L221) · [`ensure_raw_material_destination_scope_tx` · part_02.rs:23](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L23) · [`reserve_asset_tx` · part_02.rs:70](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L70) · [`warehouse_lookup_query` · part_03.rs:14](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L14) · [`transfer_matches_create_request` · part_03.rs:388](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L388) · [`create_transfer_in_scope_tx` · part_02.rs:291](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L291) · [`transfer_action` · part_03.rs:93](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L93) · [`transfer_action` · part_03.rs:116](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L116) · [`transfer_action` · part_03.rs:192](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L192)

**Yaqin testlar** · [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116) · [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:16](../../../src/http/admin_route_tests/inventory_movements.rs#L16) · [`assigned_warehouse_users_complete_bilateral_inventory_transfer` · inventory_movements.rs:100](../../../src/http/admin_route_tests/inventory_movements.rs#L100) · [`test · state-located asset cannot be transferred from a warehouse` · inventory_movements_test.dart:213](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L213) · [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813) · [`test · transfer between assigned warehouses completes immediately` · inventory_movements_test.dart:276](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L276) · [`test · legacy self-transfer completes with one action` · inventory_movements_test.dart:313](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L313)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TRANSREQ-001](../operations/14-inventar.md#cr-transreq-001) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSREQ-002](../operations/14-inventar.md#cr-transreq-002) | P1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TRANSREQ-003](../operations/14-inventar.md#cr-transreq-003) | P1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TRANSREQ-004](../operations/14-inventar.md#cr-transreq-004) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSREQ-005](../operations/14-inventar.md#cr-transreq-005) | T1 → T1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TRANSREQ-006](../operations/14-inventar.md#cr-transreq-006) | Q1 → Q1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-007](../operations/14-inventar.md#cr-transreq-007) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-008](../operations/14-inventar.md#cr-transreq-008) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-009](../operations/14-inventar.md#cr-transreq-009) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-010](../operations/14-inventar.md#cr-transreq-010) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-011](../operations/14-inventar.md#cr-transreq-011) | P1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-012](../operations/14-inventar.md#cr-transreq-012) | Q1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-013](../operations/14-inventar.md#cr-transreq-013) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-014](../operations/14-inventar.md#cr-transreq-014) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-015](../operations/14-inventar.md#cr-transreq-015) | A1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-016](../operations/14-inventar.md#cr-transreq-016) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-017](../operations/14-inventar.md#cr-transreq-017) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-018](../operations/14-inventar.md#cr-transreq-018) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-019](../operations/14-inventar.md#cr-transreq-019) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-020](../operations/14-inventar.md#cr-transreq-020) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-021](../operations/14-inventar.md#cr-transreq-021) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-022](../operations/14-inventar.md#cr-transreq-022) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-023](../operations/14-inventar.md#cr-transreq-023) | P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-024](../operations/14-inventar.md#cr-transreq-024) | P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-025](../operations/14-inventar.md#cr-transreq-025) | Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-026](../operations/14-inventar.md#cr-transreq-026) | Q1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-027](../operations/14-inventar.md#cr-transreq-027) | T1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-028](../operations/14-inventar.md#cr-transreq-028) | T1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-029](../operations/14-inventar.md#cr-transreq-029) | D1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-030](../operations/14-inventar.md#cr-transreq-030) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-031](../operations/14-inventar.md#cr-transreq-031) | D1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-032](../operations/14-inventar.md#cr-transreq-032) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-033](../operations/14-inventar.md#cr-transreq-033) | G1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-034](../operations/14-inventar.md#cr-transreq-034) | G1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSREQ-035](../operations/14-inventar.md#cr-transreq-035) | P1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-036](../operations/14-inventar.md#cr-transreq-036) | T1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-037](../operations/14-inventar.md#cr-transreq-037) | Q1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-038](../operations/14-inventar.md#cr-transreq-038) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-039](../operations/14-inventar.md#cr-transreq-039) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-040](../operations/14-inventar.md#cr-transreq-040) | Q1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-041](../operations/14-inventar.md#cr-transreq-041) | Q1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-042](../operations/14-inventar.md#cr-transreq-042) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-043](../operations/14-inventar.md#cr-transreq-043) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-044](../operations/14-inventar.md#cr-transreq-044) | A1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-045](../operations/14-inventar.md#cr-transreq-045) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-046](../operations/14-inventar.md#cr-transreq-046) | A1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-047](../operations/14-inventar.md#cr-transreq-047) | T1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSREQ-048](../operations/14-inventar.md#cr-transreq-048) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-TRANSREQ-001

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ikki haqiqiy warehouse ham P1 ga tayinlangan.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Ichki transfer oraliq kutishsiz tugaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transreq).

Aniq dalil — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSREQ-002

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ikkala ID bir xil, faqat registr farq qiladi.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Manba va maqsad bitta fizik warehouse. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transreq).

Aniq dalil — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSREQ-003

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Aktiv hali vaqtinchalik state da.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Avval real omborga qaytarish kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transreq).

Aniq dalil — [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSREQ-004

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. T1 o‘z warehouse dan boshqa masterga xomashyo yubormoqda.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Ikkinchi taraf qarori kerak. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transreq).

Aniq dalil — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:86](../../../src/http/admin_route_tests/inventory_movements.rs#L86). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSREQ-005

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Finished goods tanlandi.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** T ruxsati raw_material bilan cheklangan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transreq).

Aniq dalil — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:81](../../../src/http/admin_route_tests/inventory_movements.rs#L81). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSREQ-006

**qolipchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-007

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-008

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** tayyorlov_masteri#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-009

**material_taminotchi#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** material_taminotchi#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-010

**qolipchi#1 → qolipchi#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** qolipchi#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-011

**material_taminotchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-012

**qolipchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-013

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-014

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-015

**aparatchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-016

**material_taminotchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Yangi actor ham manba warehouse ni boshqara oladi, rezerv yo‘q.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — A daraja va assignment, T faqat xomashyo. Qabul joyining material scope si tekshiriladi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSREQ-017

**admin#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-018

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-019

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-020

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-021

**brigader#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-022

**brigader#1 → brigader#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-023

**material_taminotchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-024

**material_taminotchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-025

**qolipchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-026

**qolipchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-027

**tayyorlov_masteri#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-028

**tayyorlov_masteri#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-029

**admin#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-030

**admin#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-031

**admin#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-032

**brigader#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** material_taminotchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-033

**brigader#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-034

**brigader#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Ruxsatli boshqaruvchi yoki manba mas’uli.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Admin istisnosi ikki tomonda explicit assignment bo‘lmasa darhol received huquqini anglatmaydi. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813).

#### CR-TRANSREQ-035

**material_taminotchi#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Standart rol, inventory vakolati yo‘q.

**When** rezka_master#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Warehouse nomi ma’lumligi transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-036

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Standart rol, inventory vakolati yo‘q.

**When** tayyorlov_ishchisi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Warehouse nomi ma’lumligi transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-037

**qolipchi#1 → homashyo_rezkachi#1** · P0 · NOT_COVERED

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Standart rol, inventory vakolati yo‘q.

**When** homashyo_rezkachi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Warehouse nomi ma’lumligi transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-038

**admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-039

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-040

**qolipchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-041

**qolipchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-042

**aparatchi#1 → admin#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** admin#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-043

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** brigader#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-044

**aparatchi#1 → qolipchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-045

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#2 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-046

**aparatchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** tayyorlov_masteri#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-047

**tayyorlov_masteri#1 → qolipchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** qolipchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSREQ-048

**tayyorlov_masteri#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 vaqtincha joyda bo‘lmagan yaroqli rulon yoki boshqa aktivni hisobga olgan. Xomashyo, manba va maqsad ajratilgan, target shu aktivni qabul qila oladi.

**When** aparatchi#1 manba mas’uli bo‘lib transfer yaratadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Transfer so‘rovchisi haqiqiy source boshqaruvini ko‘rsatadi. A uchun brigader darajasi va assignment, T uchun faqat xomashyo. Ikkala tomonga tayinlangan bo‘lsa alohida yakun yo‘li bor. Requested va rezerv. Haqiqiy ikki assignment bir profilda bo‘lsa avtomatik Received. Bir xil idempotency key bilan boshqa mazmun rad. Qabul tomoni approve yoki reject qiladi. Manba tasdiqqacha rezerv bilan yana ishlay olmaydi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transreq).

Yaqin test — [`transfer_rejects_same_warehouse_id_case_insensitively` · inventory_movements_inline_tests.rs:249](../../../src/core/inventory_movements_inline_tests.rs#L249) · [`state_relocation_blocks_transfer_until_asset_returns_to_warehouse` · inventory_movements_inline_tests.rs:116](../../../src/core/inventory_movements_inline_tests.rs#L116). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## TRANSIT

### Ikki tomonlama tasdiq, jo‘natish va qabul

**Flutter va state** · [`_managesTransferInternally` · inventory_movements_screen__InventoryMovementsScreenState_methods_03.dart:451](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_03.dart#L451) · [`_transferAction` · inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart:590](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L590) · [`inventoryTransferAction` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_03.dart:114](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_03.dart#L114) · [`inventoryCreateTransfer` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart:293](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L293) · [`inventoryTransfers` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart:150](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_02.dart#L150)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}` · `POST /v1/mobile/admin/inventory/transfers`

**Router** · [`inventory_and_system_routes` · inventory_and_system.rs:32](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L32) · [`inventory_and_system_routes` · inventory_and_system.rs:28](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L28)

**Ruxsat** · inventory.movement.manage bilan D/G, P, Q, mos A yoki W. T uchun preparation.access va faqat raw_material. Amaldagi ombor nomi va admin workspace alohida. A ning warehouse assignmentida worker.level=Brigader talab qilinadi.  approve va receive maqsadga, dispatch manbaga tegishli. Har qadam actor va mavjud status bilan qayta tekshiriladi.

**ERP, domen va saqlash** · [`inventory_actor` · inventory_movements.rs:298](../../../src/http/handlers/admin/system/inventory_movements.rs#L298) · [`require_inventory_access` · inventory_movements.rs:316](../../../src/http/handlers/admin/system/inventory_movements.rs#L316) · [`can_manage_warehouse` · part_01.rs:407](../../../src/core/inventory_movements_parts/part_01.rs#L407) · [`authz_catalog` · authz_catalog.rs:31](../../../src/core/authz_catalog.rs#L31) · [`transfer_action` · part_03.rs:14](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L14) · [`transfer_action` · part_03.rs:37](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L37) · [`transfer_action` · part_03.rs:73](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L73) · [`inventory_transfer_action` · inventory_movements.rs:270](../../../src/http/handlers/admin/system/inventory_movements.rs#L270) · [`manages_transfer_internally` · part_01.rs:419](../../../src/core/inventory_movements_parts/part_01.rs#L419) · [`transfer_action` · part_03.rs:3](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L3) · [`transfer_action` · part_03.rs:58](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L58) · [`ensure_transfer_assets_tx` · part_02.rs:2](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L2) · [`dispatch_transfer_assets_tx` · part_02.rs:206](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L206) · [`receive_transfer_assets_tx` · part_02.rs:240](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L240) · [`action_already_applied` · part_03.rs:361](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L361) · [`create_transfer_in_scope_tx` · part_02.rs:291](../../../src/db/postgres_inventory_movements_impl_parts/part_02.rs#L291) · [`transfer_action` · part_03.rs:93](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L93) · [`transfer_action` · part_03.rs:116](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L116) · [`transfer_action` · part_03.rs:192](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L192)

**Yaqin testlar** · [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658) · [`assigned_warehouse_users_complete_bilateral_inventory_transfer` · inventory_movements.rs:100](../../../src/http/admin_route_tests/inventory_movements.rs#L100) · [`postgres_inventory_transfer_preserves_six_decimal_quantity_end_to_end` · inventory_movements.rs:360](../../../src/db/tests/inventory_movements.rs#L360) · [`test · bilateral transfer reaches received without changing quantity` · inventory_movements_test.dart:238](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L238) · [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813) · [`test · transfer between assigned warehouses completes immediately` · inventory_movements_test.dart:276](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L276) · [`test · legacy self-transfer completes with one action` · inventory_movements_test.dart:313](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L313)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TRANSIT-001](../operations/14-inventar.md#cr-transit-001) | P1 → Q1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSIT-002](../operations/14-inventar.md#cr-transit-002) | P1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TRANSIT-003](../operations/14-inventar.md#cr-transit-003) | T1 → T2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSIT-004](../operations/14-inventar.md#cr-transit-004) | Q1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSIT-005](../operations/14-inventar.md#cr-transit-005) | W1 → Q1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-TRANSIT-006](../operations/14-inventar.md#cr-transit-006) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-007](../operations/14-inventar.md#cr-transit-007) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-008](../operations/14-inventar.md#cr-transit-008) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-009](../operations/14-inventar.md#cr-transit-009) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-010](../operations/14-inventar.md#cr-transit-010) | T1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-011](../operations/14-inventar.md#cr-transit-011) | Q1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-012](../operations/14-inventar.md#cr-transit-012) | A1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-013](../operations/14-inventar.md#cr-transit-013) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-014](../operations/14-inventar.md#cr-transit-014) | A1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-015](../operations/14-inventar.md#cr-transit-015) | Q1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-016](../operations/14-inventar.md#cr-transit-016) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSIT-017](../operations/14-inventar.md#cr-transit-017) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-018](../operations/14-inventar.md#cr-transit-018) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-019](../operations/14-inventar.md#cr-transit-019) | P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-020](../operations/14-inventar.md#cr-transit-020) | P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-021](../operations/14-inventar.md#cr-transit-021) | Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-022](../operations/14-inventar.md#cr-transit-022) | T1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-023](../operations/14-inventar.md#cr-transit-023) | D1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-024](../operations/14-inventar.md#cr-transit-024) | G1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-025](../operations/14-inventar.md#cr-transit-025) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-026](../operations/14-inventar.md#cr-transit-026) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-027](../operations/14-inventar.md#cr-transit-027) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-028](../operations/14-inventar.md#cr-transit-028) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-029](../operations/14-inventar.md#cr-transit-029) | P1 → Q1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSIT-030](../operations/14-inventar.md#cr-transit-030) | T1 → T2 → T1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSIT-031](../operations/14-inventar.md#cr-transit-031) | Q1 → P1 → Q1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSIT-032](../operations/14-inventar.md#cr-transit-032) | P1 → Q1 → P1 → Q1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSIT-033](../operations/14-inventar.md#cr-transit-033) | T1 → T2 → T1 → T2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSIT-034](../operations/14-inventar.md#cr-transit-034) | P1 → Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-035](../operations/14-inventar.md#cr-transit-035) | T1 → T2 → T3 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-036](../operations/14-inventar.md#cr-transit-036) | P1 → Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-037](../operations/14-inventar.md#cr-transit-037) | T1 → P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-038](../operations/14-inventar.md#cr-transit-038) | Q1 → P1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-039](../operations/14-inventar.md#cr-transit-039) | P1 → Q1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-040](../operations/14-inventar.md#cr-transit-040) | T1 → T2 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-041](../operations/14-inventar.md#cr-transit-041) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-042](../operations/14-inventar.md#cr-transit-042) | Q1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-043](../operations/14-inventar.md#cr-transit-043) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-044](../operations/14-inventar.md#cr-transit-044) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-045](../operations/14-inventar.md#cr-transit-045) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-046](../operations/14-inventar.md#cr-transit-046) | D1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-047](../operations/14-inventar.md#cr-transit-047) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-048](../operations/14-inventar.md#cr-transit-048) | G1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-049](../operations/14-inventar.md#cr-transit-049) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-050](../operations/14-inventar.md#cr-transit-050) | Q1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-051](../operations/14-inventar.md#cr-transit-051) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-052](../operations/14-inventar.md#cr-transit-052) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-053](../operations/14-inventar.md#cr-transit-053) | A1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-054](../operations/14-inventar.md#cr-transit-054) | T1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-055](../operations/14-inventar.md#cr-transit-055) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-056](../operations/14-inventar.md#cr-transit-056) | W1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-057](../operations/14-inventar.md#cr-transit-057) | W1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-058](../operations/14-inventar.md#cr-transit-058) | W1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-059](../operations/14-inventar.md#cr-transit-059) | W1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSIT-060](../operations/14-inventar.md#cr-transit-060) | W1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-TRANSIT-001

**material_taminotchi#1 → qolipchi#1** · P0 · COVERED

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. P manba va Q target. 25 kg rulon.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Manbaning o‘ziga tasdiq yo‘q, Q tasdiqlaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`assigned_warehouse_users_complete_bilateral_inventory_transfer` · inventory_movements.rs:174](../../../src/http/admin_route_tests/inventory_movements.rs#L174). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-002

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Manba P1 da maqsad assignment yo‘q.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** approve 403 va rezerv saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`assigned_warehouse_users_complete_bilateral_inventory_transfer` · inventory_movements.rs:172](../../../src/http/admin_route_tests/inventory_movements.rs#L172). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-003

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · COVERED

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Ikki boshqa master va xomashyo.

**When** tayyorlov_masteri#2 qabul tomonda Requested ni approve qiladi.

**Then** T2 qabul tomonda. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:87](../../../src/http/admin_route_tests/inventory_movements.rs#L87). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-004

**qolipchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Q manbada, P maqsadda.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Ikki tomonli domen o‘tishi va miqdor saqlanishi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-005

**werka#1 → qolipchi#1** · P0 · COVERED

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Oldindan rezervlangan aktiv identifikatori buzildi.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Yaroqsiz satrda approval to‘liq rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-006

**material_taminotchi#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** material_taminotchi#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-007

**qolipchi#1 → qolipchi#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** qolipchi#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-008

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-009

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-010

**tayyorlov_masteri#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-011

**qolipchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-012

**aparatchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-013

**material_taminotchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-014

**aparatchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-015

**qolipchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-016

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tomonida haqiqiy warehouse, T bo‘lsa raw_material.

**When** aparatchi#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Hozirgi actor scope va line identity hal qiladi. Owner nomini bilish yetmaydi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541).

#### CR-TRANSIT-017

**admin#1 → brigader#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-018

**brigader#1 → admin#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-019

**material_taminotchi#1 → admin#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-020

**material_taminotchi#1 → brigader#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-021

**qolipchi#1 → admin#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-022

**tayyorlov_masteri#1 → brigader#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-023

**admin#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-024

**brigader#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-025

**admin#1 → admin#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-026

**admin#1 → admin#2** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** admin#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-027

**brigader#1 → brigader#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-028

**brigader#1 → brigader#2** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Admin workspace ikkala tomonga kira oladi.

**When** brigader#2 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Manba va maqsadning turli ref bo‘lishi alohida shart emas. Ikkita haqiqiy assignmentga bog‘liq ichki transfer bundan alohida. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`transfer_between_warehouses_assigned_to_same_actor_completes_immediately` · inventory_movements_inline_tests.rs:813](../../../src/core/inventory_movements_inline_tests.rs#L813). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-029

**material_taminotchi#1 → qolipchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi maqsad tasdiqlagan.

**When** material_taminotchi#1 tasdiqlangan transferni jo‘natadi.

**Then** Jo‘natuvchi o‘z rezervini bitta marta dispatch qiladi. InTransit. Qabulchining receive qadamigacha erkin foydalanilmaydi. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`assigned_warehouse_users_complete_bilateral_inventory_transfer` · inventory_movements.rs:176](../../../src/http/admin_route_tests/inventory_movements.rs#L176) · [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:87](../../../src/http/admin_route_tests/inventory_movements.rs#L87) · [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-030

**tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi maqsad tasdiqlagan.

**When** tayyorlov_masteri#1 tasdiqlangan transferni jo‘natadi.

**Then** Jo‘natuvchi o‘z rezervini bitta marta dispatch qiladi. InTransit. Qabulchining receive qadamigacha erkin foydalanilmaydi. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`assigned_warehouse_users_complete_bilateral_inventory_transfer` · inventory_movements.rs:176](../../../src/http/admin_route_tests/inventory_movements.rs#L176) · [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:87](../../../src/http/admin_route_tests/inventory_movements.rs#L87) · [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-031

**qolipchi#1 → material_taminotchi#1 → qolipchi#1** · P0 · COVERED

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi maqsad tasdiqlagan.

**When** qolipchi#1 tasdiqlangan transferni jo‘natadi.

**Then** Jo‘natuvchi o‘z rezervini bitta marta dispatch qiladi. InTransit. Qabulchining receive qadamigacha erkin foydalanilmaydi. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`assigned_warehouse_users_complete_bilateral_inventory_transfer` · inventory_movements.rs:176](../../../src/http/admin_route_tests/inventory_movements.rs#L176) · [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:87](../../../src/http/admin_route_tests/inventory_movements.rs#L87) · [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-032

**material_taminotchi#1 → qolipchi#1 → material_taminotchi#1 → qolipchi#1** · P0 · COVERED

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Ikki warehouse. P so‘radi, Q tasdiqladi, P jo‘natdi.

**When** qolipchi#1 qabul qiladi.

**Then** 25 kg, custody Qolip ombor. Received. Targetda 25 kg, eski rezerv qayta ishlatilmaydi. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`assigned_warehouse_users_complete_bilateral_inventory_transfer` · inventory_movements.rs:175](../../../src/http/admin_route_tests/inventory_movements.rs#L175). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-033

**tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · COVERED

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Ikki master. Oldin approve va dispatch o‘tdi.

**When** tayyorlov_masteri#2 qabul qiladi.

**Then** Yakuniy receive ham 200. Yangi warehouse da xomashyo qabul qilinadi. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transit).

Aniq dalil — [`preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials` · inventory_movements.rs:87](../../../src/http/admin_route_tests/inventory_movements.rs#L87). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSIT-034

**material_taminotchi#1 → qolipchi#1 → qolipchi#2** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi profil tasdiqlagan, manba jo‘natgan. Maqsadni boshqa mas’ul ham boshqaradi.

**When** qolipchi#2 InTransit ni qabul qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. Scope, tayinlangan warehouse va status mos bo‘lsa receipt oxirgi actor nomida. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-035

**tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#3** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi profil tasdiqlagan, manba jo‘natgan. Maqsadni boshqa mas’ul ham boshqaradi.

**When** tayyorlov_masteri#3 InTransit ni qabul qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. Scope, tayinlangan warehouse va status mos bo‘lsa receipt oxirgi actor nomida. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T3 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-036

**material_taminotchi#1 → qolipchi#1 → admin#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi profil tasdiqlagan, manba jo‘natgan. Maqsadni boshqa mas’ul ham boshqaradi.

**When** admin#1 InTransit ni qabul qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. Scope, tayinlangan warehouse va status mos bo‘lsa receipt oxirgi actor nomida. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-037

**tayyorlov_masteri#1 → material_taminotchi#1 → brigader#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. O‘rtadagi profil tasdiqlagan, manba jo‘natgan. Maqsadni boshqa mas’ul ham boshqaradi.

**When** brigader#1 InTransit ni qabul qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabulchi avval approve qilgan actor bilan bir xil bo‘lishi shartligi topilmadi. Scope, tayinlangan warehouse va status mos bo‘lsa receipt oxirgi actor nomida. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-038

**qolipchi#1 → material_taminotchi#1 → qolipchi#1** · P0 · NOT_COVERED

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tasdiqlangan. Jo‘natilmasdan oldin manba faqat o‘z huquqi bilan receive qilmoqchi.

**When** qolipchi#1 receive yuboradi.

**Then** Maqsad vakolati va InTransit yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-039

**material_taminotchi#1 → qolipchi#1 → material_taminotchi#1** · P0 · NOT_COVERED

**Given** material_taminotchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tasdiqlangan. Jo‘natilmasdan oldin manba faqat o‘z huquqi bilan receive qilmoqchi.

**When** material_taminotchi#1 receive yuboradi.

**Then** Maqsad vakolati va InTransit yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-040

**tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Qabul tasdiqlangan. Jo‘natilmasdan oldin manba faqat o‘z huquqi bilan receive qilmoqchi.

**When** tayyorlov_masteri#1 receive yuboradi.

**Then** Maqsad vakolati va InTransit yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-041

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Yuboruvchi faqat jo‘natuvchi omborida mas’ul. Ikkinchi assignment yo‘q.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Maqsad tomoni nomidan approve qilolmaydi. Ikkala ombor ham boshqarilsa yaratishning o‘zi boshqa yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-042

**qolipchi#1 → qolipchi#1** · P0 · NOT_COVERED

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Yuboruvchi faqat jo‘natuvchi omborida mas’ul. Ikkinchi assignment yo‘q.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Maqsad tomoni nomidan approve qilolmaydi. Ikkala ombor ham boshqarilsa yaratishning o‘zi boshqa yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-043

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Yuboruvchi faqat jo‘natuvchi omborida mas’ul. Ikkinchi assignment yo‘q.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Maqsad tomoni nomidan approve qilolmaydi. Ikkala ombor ham boshqarilsa yaratishning o‘zi boshqa yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-044

**admin#1 → qolipchi#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-045

**admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-046

**admin#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** admin#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-047

**brigader#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-048

**brigader#1 → qolipchi#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** qolipchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-049

**brigader#1 → aparatchi#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** brigader#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-050

**qolipchi#1 → brigader#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** qolipchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-051

**aparatchi#1 → admin#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-052

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-053

**aparatchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** aparatchi#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-054

**tayyorlov_masteri#1 → admin#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-055

**tayyorlov_masteri#1 → aparatchi#1** · P0 · NOT_COVERED · [Q32](../open-questions/README.md#q32)

**Given** tayyorlov_masteri#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Xomashyo. Transfer Requested, yuboruvchi ikkala omborga bir paytda tayinlanmagan.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q32). Tekshiriladigan kod natijasi — Qabul boshqaruvi va rezerv qayta tekshiriladi. D/G istisnosi bo‘lsa ikki tomonni bir profil boshqarishini tasdiqlash kerak. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q32. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-056

**werka#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** material_taminotchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-057

**werka#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** aparatchi#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-058

**werka#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** tayyorlov_masteri#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-059

**werka#1 → brigader#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** brigader#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSIT-060

**werka#1 → admin#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 order uchun ishlatiladigan aktivni boshqa omborga rezervlagan. Faqat ishlab chiqarish uchun yuborilgan xomashyo. W manba omborida, target boshqa doiraga ega.

**When** admin#1 qabul tomonda Requested ni approve qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Maqsad mas’uliyati, source rezervi va Requested tekshiriladi. Approved. Manba dispatch qilganda InTransit, maqsad receive qilganda Received. Haqiqiy ichki assignment bo‘lsa yo‘l qisqarishi mumkin. Qabuldan so‘ng stock va joy yangi omborda. QR va qty saqlanadi. Har bosqichda actor va action key alohida.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transit).

Yaqin test — [`bilateral_transfer_preserves_total_quantity_and_requires_both_sides` · inventory_movements_inline_tests.rs:541](../../../src/core/inventory_movements_inline_tests.rs#L541) · [`transfer_approval_is_atomic_when_a_reserved_asset_identity_is_lost` · inventory_movements_inline_tests.rs:658](../../../src/core/inventory_movements_inline_tests.rs#L658). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## TRANSVOID

### Transferni rad etish, bekor qilish va takrorlash

**Flutter va state** · [`_transferAction` · inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart:590](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L590) · [`inventoryTransferAction` · mobile_api_inventory_movements_MobileApiInventoryMovements_methods_03.dart:114](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_03.dart#L114)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Router** · [`inventory_and_system_routes` · inventory_and_system.rs:32](../../../src/http/router/mobile/admin_route_parts/inventory_and_system.rs#L32)

**Ruxsat** · inventory.movement.manage bilan D/G, P, Q, mos A yoki W. T uchun preparation.access va faqat raw_material. Amaldagi ombor nomi va admin workspace alohida. A ning warehouse assignmentida worker.level=Brigader talab qilinadi.  Reject faqat Requested da maqsad, Cancel Requested yoki Approved da manba. Retry ham ruxsatdan keyin.

**ERP, domen va saqlash** · [`inventory_actor` · inventory_movements.rs:298](../../../src/http/handlers/admin/system/inventory_movements.rs#L298) · [`require_inventory_access` · inventory_movements.rs:316](../../../src/http/handlers/admin/system/inventory_movements.rs#L316) · [`can_manage_warehouse` · part_01.rs:407](../../../src/core/inventory_movements_parts/part_01.rs#L407) · [`authz_catalog` · authz_catalog.rs:31](../../../src/core/authz_catalog.rs#L31) · [`transfer_action` · part_03.rs:14](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L14) · [`transfer_action` · part_03.rs:37](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L37) · [`transfer_action` · part_03.rs:73](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L73) · [`inventory_transfer_action` · inventory_movements.rs:270](../../../src/http/handlers/admin/system/inventory_movements.rs#L270) · [`transfer_action` · part_03.rs:25](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L25) · [`transfer_action` · part_03.rs:111](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L111) · [`transfer_action` · part_03.rs:131](../../../src/db/postgres_inventory_movements_impl_parts/part_03.rs#L131) · [`release_transfer_assets_tx` · part_02.rs:141](../../../src/db/postgres_inventory_movements_parts/part_02.rs#L141) · [`action_already_applied` · part_03.rs:361](../../../src/db/postgres_inventory_movements_parts/part_03.rs#L361)

**Yaqin testlar** · [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-TRANSVOID-001](../operations/14-inventar.md#cr-transvoid-001) | W1 → Q1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-TRANSVOID-002](../operations/14-inventar.md#cr-transvoid-002) | P1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-003](../operations/14-inventar.md#cr-transvoid-003) | Q1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-004](../operations/14-inventar.md#cr-transvoid-004) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-005](../operations/14-inventar.md#cr-transvoid-005) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-006](../operations/14-inventar.md#cr-transvoid-006) | Q1 → Q2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-007](../operations/14-inventar.md#cr-transvoid-007) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-008](../operations/14-inventar.md#cr-transvoid-008) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-009](../operations/14-inventar.md#cr-transvoid-009) | A1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-010](../operations/14-inventar.md#cr-transvoid-010) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-011](../operations/14-inventar.md#cr-transvoid-011) | P1 → P1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-012](../operations/14-inventar.md#cr-transvoid-012) | Q1 → Q1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-013](../operations/14-inventar.md#cr-transvoid-013) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-014](../operations/14-inventar.md#cr-transvoid-014) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-015](../operations/14-inventar.md#cr-transvoid-015) | P1 → Q1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-016](../operations/14-inventar.md#cr-transvoid-016) | T1 → T2 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-017](../operations/14-inventar.md#cr-transvoid-017) | Q1 → P1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-018](../operations/14-inventar.md#cr-transvoid-018) | P1 → Q1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-019](../operations/14-inventar.md#cr-transvoid-019) | T1 → T2 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-020](../operations/14-inventar.md#cr-transvoid-020) | Q1 → P1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-021](../operations/14-inventar.md#cr-transvoid-021) | P1 → Q1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-022](../operations/14-inventar.md#cr-transvoid-022) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-023](../operations/14-inventar.md#cr-transvoid-023) | P1 → P2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-TRANSVOID-024](../operations/14-inventar.md#cr-transvoid-024) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-025](../operations/14-inventar.md#cr-transvoid-025) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-026](../operations/14-inventar.md#cr-transvoid-026) | D1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-027](../operations/14-inventar.md#cr-transvoid-027) | D1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-028](../operations/14-inventar.md#cr-transvoid-028) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-029](../operations/14-inventar.md#cr-transvoid-029) | D1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-030](../operations/14-inventar.md#cr-transvoid-030) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-031](../operations/14-inventar.md#cr-transvoid-031) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-032](../operations/14-inventar.md#cr-transvoid-032) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-033](../operations/14-inventar.md#cr-transvoid-033) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-034](../operations/14-inventar.md#cr-transvoid-034) | G1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-035](../operations/14-inventar.md#cr-transvoid-035) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-036](../operations/14-inventar.md#cr-transvoid-036) | G1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-037](../operations/14-inventar.md#cr-transvoid-037) | P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-038](../operations/14-inventar.md#cr-transvoid-038) | P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-039](../operations/14-inventar.md#cr-transvoid-039) | Q1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-040](../operations/14-inventar.md#cr-transvoid-040) | Q1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-041](../operations/14-inventar.md#cr-transvoid-041) | Q1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-042](../operations/14-inventar.md#cr-transvoid-042) | Q1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-043](../operations/14-inventar.md#cr-transvoid-043) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-044](../operations/14-inventar.md#cr-transvoid-044) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-045](../operations/14-inventar.md#cr-transvoid-045) | A1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-046](../operations/14-inventar.md#cr-transvoid-046) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-047](../operations/14-inventar.md#cr-transvoid-047) | A1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-048](../operations/14-inventar.md#cr-transvoid-048) | T1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-049](../operations/14-inventar.md#cr-transvoid-049) | T1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-050](../operations/14-inventar.md#cr-transvoid-050) | T1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-051](../operations/14-inventar.md#cr-transvoid-051) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-052](../operations/14-inventar.md#cr-transvoid-052) | W1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-053](../operations/14-inventar.md#cr-transvoid-053) | W1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-054](../operations/14-inventar.md#cr-transvoid-054) | W1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-055](../operations/14-inventar.md#cr-transvoid-055) | W1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-TRANSVOID-056](../operations/14-inventar.md#cr-transvoid-056) | W1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-TRANSVOID-001

**werka#1 → qolipchi#1** · P1 · COVERED

**Given** werka#1 dan rezerv bilan transfer bor. Q qabul tomoni, hali requested.

**When** qolipchi#1 transferni rad qiladi.

**Then** Rejectdan so‘ng asl aktiv available. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#transvoid).

Aniq dalil — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). [Bajarildi · E15](../test-coverage/runs.md).

#### CR-TRANSVOID-002

**material_taminotchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-003

**qolipchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-004

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** tayyorlov_masteri#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-005

**material_taminotchi#1 → material_taminotchi#2** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** material_taminotchi#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-006

**qolipchi#1 → qolipchi#2** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** qolipchi#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-007

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-008

**material_taminotchi#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-009

**aparatchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-010

**material_taminotchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Qabul tomoni vakolatli, holat tekshiriladi.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Approved bo‘lgach ayni reject yangi qaror sifatida qabul qilinmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-011

**material_taminotchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** material_taminotchi#1 manba tomonidan cancel yuboradi.

**Then** Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-012

**qolipchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** qolipchi#1 manba tomonidan cancel yuboradi.

**Then** Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-013

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** tayyorlov_masteri#1 manba tomonidan cancel yuboradi.

**Then** Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-014

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** aparatchi#1 manba tomonidan cancel yuboradi.

**Then** Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-015

**material_taminotchi#1 → qolipchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** material_taminotchi#1 manba tomonidan cancel yuboradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-016

**tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** tayyorlov_masteri#1 manba tomonidan cancel yuboradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-017

**qolipchi#1 → material_taminotchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Approved yoki Requested, jo‘natish yo‘q.

**When** qolipchi#1 manba tomonidan cancel yuboradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Source boshqaruvi va ayni rezerv shart. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-018

**material_taminotchi#1 → qolipchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. InTransit yoki Received.

**When** material_taminotchi#1 cancel yuboradi.

**Then** Oldingi holatga oddiy cancel bilan qaytib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-019

**tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. InTransit yoki Received.

**When** tayyorlov_masteri#1 cancel yuboradi.

**Then** Oldingi holatga oddiy cancel bilan qaytib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-020

**qolipchi#1 → material_taminotchi#1 → qolipchi#1** · P1 · PARTIALLY_COVERED

**Given** qolipchi#1 dan rezerv bilan transfer bor. InTransit yoki Received.

**When** qolipchi#1 cancel yuboradi.

**Then** Oldingi holatga oddiy cancel bilan qaytib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-021

**material_taminotchi#1 → qolipchi#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Avval qo‘llangan idempotency key boshqa transfer yoki boshqa action ga berildi.

**When** admin#1 transferni rad qiladi.

**Then** Ruxsatli actor bo‘lsa ham key conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-022

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 dan rezerv bilan transfer bor. Avval qo‘llangan idempotency key boshqa transfer yoki boshqa action ga berildi.

**When** brigader#1 transferni rad qiladi.

**Then** Ruxsatli actor bo‘lsa ham key conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-023

**material_taminotchi#1 → material_taminotchi#2** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Avval qo‘llangan idempotency key boshqa transfer yoki boshqa action ga berildi.

**When** material_taminotchi#2 transferni rad qiladi.

**Then** Ruxsatli actor bo‘lsa ham key conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900).

#### CR-TRANSVOID-024

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-025

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-026

**admin#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-027

**admin#1 → qolipchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-028

**admin#1 → aparatchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-029

**admin#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-030

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-031

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-032

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-033

**brigader#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-034

**brigader#1 → qolipchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-035

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-036

**brigader#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-037

**material_taminotchi#1 → admin#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-038

**material_taminotchi#1 → brigader#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-039

**qolipchi#1 → admin#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-040

**qolipchi#1 → brigader#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-041

**qolipchi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-042

**qolipchi#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** qolipchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-043

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-044

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-045

**aparatchi#1 → qolipchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-046

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#2 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-047

**aparatchi#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-048

**tayyorlov_masteri#1 → admin#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-049

**tayyorlov_masteri#1 → brigader#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-050

**tayyorlov_masteri#1 → qolipchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** qolipchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-051

**tayyorlov_masteri#1 → aparatchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 dan rezerv bilan transfer bor. Xomashyo rezervda, Requested.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Rad etuvchi target doirasiga ega bo‘lsa reject. Oldin jo‘natilgan aktivni reject qilib bo‘lmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-052

**werka#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** material_taminotchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-053

**werka#1 → aparatchi#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** aparatchi#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-054

**werka#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** tayyorlov_masteri#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-055

**werka#1 → brigader#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** brigader#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** G1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-TRANSVOID-056

**werka#1 → admin#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** werka#1 dan rezerv bilan transfer bor. Ishlab chiqarishga mo‘ljallangan xomashyo, hali jo‘natilmagan.

**When** admin#1 transferni rad qiladi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Qabul qiluvchi o‘z target doirasida rad qilishi mumkin. Kechikkan so‘rovdan yangi kirim chiqmaydi. Rejected yoki Cancelled holati hamda rezerv release birga. Eski ombor va miqdor saqlanadi. Bo‘shagan aktiv yangi transfer yoki iste’mol uchun qayta tekshiriladi.

**Amal ijrochisi** D1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/admin/inventory/transfers/{id}/{action}` · `PUT /v1/mobile/admin/inventory/transfers/{id}/{action}`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#transvoid).

Yaqin test — [`rejected_transfer_releases_asset_and_action_keys_are_operation_scoped` · inventory_movements_inline_tests.rs:900](../../../src/core/inventory_movements_inline_tests.rs#L900). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## STOCK

### Xomashyo qoldig‘i, voqealar va orderga nomzod

**Flutter va state** · [`_loadDetail` · admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart:98](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart#L98) · [`_load` · werka_stock_entry_lookup_screen_models_part_01.dart:109](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_stock_entry_lookup_screen_models_part_01.dart#L109) · [`adminRawMaterialStock` · mobile_api_admin_items_MobileApiAdminItems_methods_02.dart:243](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L243) · [`adminRawMaterialHistory` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:338](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L338) · [`MobileApiAdminRawMaterialsAstPart02` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:156](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L156) · [`adminRawMaterialLookup` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart:204](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart#L204) · [`werkaStockEntryLookup` · mobile_api_werka_MobileApiWerka_methods_01.dart:46](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_MobileApiWerka_methods_01.dart#L46) · [`adminUpdateRawMaterialStock` · mobile_api_admin_items_MobileApiAdminItems_methods_02.dart:331](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L331) · [`MobileApiAdminRawMaterialsAstPart02` · mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart:216](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_02.dart#L216)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history` · `GET /v1/mobile/admin/raw-material-assignments/lookup` · `GET /v1/mobile/admin/raw-material-assignments/candidate-orders` · `GET /v1/mobile/admin/raw-material-assignments/diagnostics` · `GET /v1/mobile/stock-entry/lookup`

**Router** · [`material_routes` · material.rs:56](../../../src/http/router/mobile/admin_route_parts/material.rs#L56) · [`material_routes` · material.rs:68](../../../src/http/router/mobile/admin_route_parts/material.rs#L68) · [`material_routes` · material.rs:24](../../../src/http/router/mobile/admin_route_parts/material.rs#L24) · [`material_routes` · material.rs:36](../../../src/http/router/mobile/admin_route_parts/material.rs#L36) · [`material_routes` · material.rs:40](../../../src/http/router/mobile/admin_route_parts/material.rs#L40) · [`routes` · core.rs:373](../../../src/http/router/mobile/core.rs#L373)

**Ruxsat** · Stock/history uchun admin, catalog.item.read yoki raw.assign, P ombor va tegishli egalar filtri bilan. Assignment lookup uchun queue.manage ham mumkin. stock-entry/lookup alohida bearer bilan.

**ERP, domen va saqlash** · [`raw_material_stock` · raw_material_stock.rs:22](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L22) · [`material_warehouse_scope` · raw_materials_history.rs:146](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L146) · [`warehouse_in_scope` · raw_materials_history.rs:161](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L161) · [`lookup` · stock_entry.rs:21](../../../src/http/handlers/stock_entry.rs#L21) · [`raw_material_stock` · raw_material_stock.rs:1](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L1) · [`raw_material_history` · raw_materials_history.rs:1](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L1) · [`material_scoped_raw_material_stock` · raw_materials_history.rs:66](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L66) · [`raw_material_assignment_lookup` · raw_materials_history.rs:167](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L167) · [`raw_material_assignment_diagnostics` · raw_material_assignment_diagnostics.rs:6](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignment_diagnostics.rs#L6) · [`raw_material_assignment_candidate_orders` · raw_material_assignment_diagnostics.rs:239](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignment_diagnostics.rs#L239) · [`raw_material_assignment_candidate_orders` · raw_material_assignment_diagnostics.rs:317](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignment_diagnostics.rs#L317) · [`lookup` · stock_entry.rs:11](../../../src/http/handlers/stock_entry.rs#L11) · [`allows` · brigader.rs:101](../../../src/http/router/mobile/brigader.rs#L101) · [`raw_material_stock` · postgres_gscale_receipt_store.rs:268](../../../src/db/postgres_gscale_receipt_store.rs#L268) · [`events` · postgres_raw_material_events.rs:81](../../../src/db/postgres_raw_material_events.rs#L81)

**Yaqin testlar** · [`admin_raw_material_stock_lists_new_stock_model` · stock_and_rolls.rs:975](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L975) · [`material_taminotchi_can_list_raw_material_stock_for_assignment` · stock_and_rolls.rs:1000](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1000) · [`raw_material_assignment_candidate_orders_only_return_compatible_orders` · assignment_flow.rs:456](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L456) · [`raw_material_routes_assign_and_require_scan_for_queue_start` · assignment_flow.rs:577](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L577) · [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319) · [`test · warehouse raw material links only to an eligible order` · inventory_movements_test.dart:837](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L837) · [`stock_entry_lookup_rejects_wrong_method_like_go` · stock_entry_route_tests.rs:18](../../../src/http/stock_entry_route_tests.rs#L18) · [`stock_entry_lookup_requires_barcode_like_go` · stock_entry_route_tests.rs:35](../../../src/http/stock_entry_route_tests.rs#L35) · [`stock_entry_lookup_returns_payload_like_go` · stock_entry_route_tests.rs:48](../../../src/http/stock_entry_route_tests.rs#L48) · [`stock_entry_lookup_maps_not_found_and_unavailable_like_go` · stock_entry_route_tests.rs:69](../../../src/http/stock_entry_route_tests.rs#L69)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-STOCK-001](../operations/14-inventar.md#cr-stock-001) | P1 → P1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-002](../operations/14-inventar.md#cr-stock-002) | A1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-003](../operations/14-inventar.md#cr-stock-003) | R1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-004](../operations/14-inventar.md#cr-stock-004) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-005](../operations/14-inventar.md#cr-stock-005) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-006](../operations/14-inventar.md#cr-stock-006) | H1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-007](../operations/14-inventar.md#cr-stock-007) | M1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-008](../operations/14-inventar.md#cr-stock-008) | P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-009](../operations/14-inventar.md#cr-stock-009) | P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-010](../operations/14-inventar.md#cr-stock-010) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-011](../operations/14-inventar.md#cr-stock-011) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-012](../operations/14-inventar.md#cr-stock-012) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCK-013](../operations/14-inventar.md#cr-stock-013) | W1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCK-014](../operations/14-inventar.md#cr-stock-014) | W1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCK-015](../operations/14-inventar.md#cr-stock-015) | W1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCK-016](../operations/14-inventar.md#cr-stock-016) | W1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCK-017](../operations/14-inventar.md#cr-stock-017) | W1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-STOCK-001

**material_taminotchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. O‘z ombori va guruhiga tegishli rulon.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Assignment uchun mavjud stock ko‘rinadi. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`material_taminotchi_can_list_raw_material_stock_for_assignment` · stock_and_rolls.rs:1000](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1000).

#### CR-STOCK-002

**aparatchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** aparatchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-STOCK-003

**rezka_master#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** rezka_master#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-STOCK-004

**material_taminotchi#1 → material_taminotchi#2** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#2 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-STOCK-005

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-STOCK-006

**homashyo_rezkachi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** homashyo_rezkachi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-STOCK-007

**metalayzer#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** metalayzer#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** material_taminotchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-STOCK-008

**material_taminotchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** admin#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-STOCK-009

**material_taminotchi#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** brigader#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-STOCK-010

**material_taminotchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Ishlab chiqarilgan yoki qayta ishlangan material.

**When** aparatchi#1 tegishli ombordagi qoldiq va tarixni qidiradi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Role, warehouse va material group scope. History store sozlanmagan bo‘lsa bo‘sh javob ham mumkin. Scope bo‘yicha ro‘yxat, hodisalar va mos kelishi mumkin bo‘lgan orderlar olinadi. Rulon band qilinmaydi. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-stock` · `GET /v1/mobile/admin/raw-material-history`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_checks_rulon_size_for_pechat_orders` · stock_and_rolls.rs:319](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L319).

#### CR-STOCK-011

**material_taminotchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kirimi yoki ishlatgan barcode tizimda bor. Lookup so‘rovida apparatus va barcode berilgan.

**When** aparatchi#1 assignment lookup so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Nomzod order band qilish yoki ishga tushirish huquqini bermaydi. Mos order va mavjud bog‘lanish o‘qiladi. Yangi reservation yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-assignments/lookup` · `GET /v1/mobile/stock-entry/lookup`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_candidate_orders_only_return_compatible_orders` · assignment_flow.rs:456](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L456).

#### CR-STOCK-012

**tayyorlov_masteri#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 kirimi yoki ishlatgan barcode tizimda bor. Lookup so‘rovida apparatus va barcode berilgan.

**When** aparatchi#1 assignment lookup so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Nomzod order band qilish yoki ishga tushirish huquqini bermaydi. Mos order va mavjud bog‘lanish o‘qiladi. Yangi reservation yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-assignments/lookup` · `GET /v1/mobile/stock-entry/lookup`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`raw_material_assignment_candidate_orders_only_return_compatible_orders` · assignment_flow.rs:456](../../../src/http/admin_route_tests/raw_materials/assignment_flow.rs#L456).

#### CR-STOCK-013

**werka#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** material_taminotchi#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-assignments/lookup` · `GET /v1/mobile/stock-entry/lookup`

**Talab asosi** · Ochiq qaror Q33. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`stock_entry_lookup_returns_payload_like_go` · stock_entry_route_tests.rs:48](../../../src/http/stock_entry_route_tests.rs#L48). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCK-014

**werka#1 → qolipchi#1** · P1 · NOT_COVERED · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** qolipchi#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-assignments/lookup` · `GET /v1/mobile/stock-entry/lookup`

**Talab asosi** · Ochiq qaror Q33. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`stock_entry_lookup_returns_payload_like_go` · stock_entry_route_tests.rs:48](../../../src/http/stock_entry_route_tests.rs#L48). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCK-015

**werka#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** tayyorlov_masteri#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-assignments/lookup` · `GET /v1/mobile/stock-entry/lookup`

**Talab asosi** · Ochiq qaror Q33. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`stock_entry_lookup_returns_payload_like_go` · stock_entry_route_tests.rs:48](../../../src/http/stock_entry_route_tests.rs#L48). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCK-016

**werka#1 → aparatchi#1** · P1 · NOT_COVERED · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** aparatchi#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-assignments/lookup` · `GET /v1/mobile/stock-entry/lookup`

**Talab asosi** · Ochiq qaror Q33. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`stock_entry_lookup_returns_payload_like_go` · stock_entry_route_tests.rs:48](../../../src/http/stock_entry_route_tests.rs#L48). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCK-017

**werka#1 → brigader#1** · P1 · NOT_COVERED · [Q33](../open-questions/README.md#q33)

**Given** werka#1 kirimi yoki ishlatgan barcode tizimda bor. Barcode ma’lum, kirim hujjati topildi.

**When** brigader#1 kirim hujjatini barcode bilan qidiradi.

**Then** Biznes qarori ochiq (Q33). Tekshiriladigan kod natijasi — stock-entry/lookup handlerida principal warehouse filtri topilmadi. Maxsus router va mavjud integratsiya alohida tekshiriladi. Backend topilgan hujjatni qaytarishi mumkin. Stock va ombor harakati yo‘q. P moslikni qayta tekshirib LINK yuboradi. A faqat o‘z ishiga tanlangan kirimdan foydalanadi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/raw-material-assignments/lookup` · `GET /v1/mobile/stock-entry/lookup`

**Talab asosi** · Ochiq qaror Q33. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stock).

Yaqin test — [`stock_entry_lookup_returns_payload_like_go` · stock_entry_route_tests.rs:48](../../../src/http/stock_entry_route_tests.rs#L48). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## STOCKEDIT

### Mavjud xomashyoni tuzatish yoki yashirish

**Flutter va state** · [`_editRawStock` · admin_warehouses_screen__WarehouseDetailsTabState_methods_02.dart:66](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_warehouses_screen__WarehouseDetailsTabState_methods_02.dart#L66) · [`_deleteRawMaterial` · inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart:417](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L417) · [`adminUpdateRawMaterialStock` · mobile_api_admin_items_MobileApiAdminItems_methods_02.dart:331](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L331) · [`adminDeleteRawMaterialStock` · mobile_api_admin_items_MobileApiAdminItems_methods_02.dart:397](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L397) · [`adminRawMaterialStock` · mobile_api_admin_items_MobileApiAdminItems_methods_02.dart:243](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart#L243)

**Amal va bog‘liq API yo‘llari** · `PUT /v1/mobile/admin/raw-material-stock` · `DELETE /v1/mobile/admin/raw-material-stock`

**Router** · [`material_routes` · material.rs:56](../../../src/http/router/mobile/admin_route_parts/material.rs#L56)

**Ruxsat** · PUT va DELETE faqat P va raw.assign. Warehouse va item-group scope, mavjud stock, rezerv va joylashuv tekshiriladi.

**ERP, domen va saqlash** · [`raw_material_stock` · raw_material_stock.rs:22](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L22) · [`material_warehouse_scope` · raw_materials_history.rs:146](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L146) · [`warehouse_in_scope` · raw_materials_history.rs:161](../../../src/http/handlers/admin/production_maps/raw_materials_history.rs#L161) · [`update_stock_entry` · update_stock_entry.rs:49](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L49) · [`soft_delete_stock_entry` · update_stock_entry.rs:205](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L205) · [`update_material_scoped_raw_material_stock` · raw_material_stock.rs:146](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L146) · [`update_raw_material_stock` · stock.rs:92](../../../crates/mini_rs_gscale_domain/src/service/stock.rs#L92) · [`delete_material_scoped_raw_material_stock` · raw_material_stock.rs:58](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs#L58) · [`update_stock_entry` · update_stock_entry.rs:2](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L2) · [`update_stock_entry` · update_stock_entry.rs:91](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L91) · [`soft_delete_stock_entry` · update_stock_entry.rs:131](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L131) · [`soft_delete_stock_entry` · update_stock_entry.rs:168](../../../src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs#L168)

**Yaqin testlar** · [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041) · [`material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope` · stock_and_rolls.rs:1124](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1124) · [`test · available warehouse raw material requires confirmation to delete` · inventory_movements_test.dart:469](../../../../accord_mobile_v2/test/inventory_movements_test.dart#L469) · [`test · fallbacks distinguish a delete from a label reprint` · paddon_and_stock_endpoints_test.dart:71](../../../../accord_mobile_v2/test/paddon_and_stock_endpoints_test.dart#L71)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-STOCKEDIT-001](../operations/14-inventar.md#cr-stockedit-001) | P1 → P1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKEDIT-002](../operations/14-inventar.md#cr-stockedit-002) | P1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKEDIT-003](../operations/14-inventar.md#cr-stockedit-003) | P1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKEDIT-004](../operations/14-inventar.md#cr-stockedit-004) | P1 → P1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKEDIT-005](../operations/14-inventar.md#cr-stockedit-005) | P1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKEDIT-006](../operations/14-inventar.md#cr-stockedit-006) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKEDIT-007](../operations/14-inventar.md#cr-stockedit-007) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKEDIT-008](../operations/14-inventar.md#cr-stockedit-008) | M1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKEDIT-009](../operations/14-inventar.md#cr-stockedit-009) | H1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKEDIT-010](../operations/14-inventar.md#cr-stockedit-010) | P1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKEDIT-011](../operations/14-inventar.md#cr-stockedit-011) | P1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKEDIT-012](../operations/14-inventar.md#cr-stockedit-012) | P1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKEDIT-013](../operations/14-inventar.md#cr-stockedit-013) | P1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKEDIT-014](../operations/14-inventar.md#cr-stockedit-014) | P1 → A1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKEDIT-015](../operations/14-inventar.md#cr-stockedit-015) | P1 → R1 → P2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKEDIT-016](../operations/14-inventar.md#cr-stockedit-016) | T1 → A1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-STOCKEDIT-001

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Available va tegishli scope, quantity=10.5, INK-WHITE.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** 30AA va GSR-30AA saqlangan. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1095](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1095).

#### CR-STOCKEDIT-002

**material_taminotchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. D xuddi shu stockni PUT qiladi.

**When** admin#1 miqdor yoki materialni tuzatadi.

**Then** HTTP 403. P maxsus roli talab qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1080](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1080).

#### CR-STOCKEDIT-003

**material_taminotchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. DELETE, admin profil.

**When** admin#1 yashirishni so‘raydi.

**Then** HTTP 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope` · stock_and_rolls.rs:1165](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1165).

#### CR-STOCKEDIT-004

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. O‘z doirasida available qator.

**When** material_taminotchi#1 DELETE yuboradi.

**Then** Barcode 30AA lookupdan yo‘qoladi. PG da status deleted, oldingi receipt va audit bilan. Qayta ishlatish uchun available emas. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope` · stock_and_rolls.rs:1178](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1178).

#### CR-STOCKEDIT-005

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Boshqa orderga reserved qator.

**When** material_taminotchi#1 PUT yoki DELETE yuboradi.

**Then** PUT va DELETE 409, raw_material_stock_locked. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1114](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1114) · [`material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope` · stock_and_rolls.rs:1201](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1201).

#### CR-STOCKEDIT-006

**material_taminotchi#1 → material_taminotchi#2** · P0 · NOT_COVERED · [Q34](../open-questions/README.md#q34)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Yangi mas’ulning warehouse va group scope si mos. Qator mavjud, available.

**When** material_taminotchi#2 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q34). Tekshiriladigan kod natijasi — Yaratgan ref tengligidan ko‘ra joriy stock, warehouse va item scope tekshiriladi. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Ochiq qaror Q34. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKEDIT-007

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q34](../open-questions/README.md#q34)

**Given** tayyorlov_masteri#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Yangi mas’ulning warehouse va group scope si mos. Qator mavjud, available.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q34). Tekshiriladigan kod natijasi — Yaratgan ref tengligidan ko‘ra joriy stock, warehouse va item scope tekshiriladi. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Ochiq qaror Q34. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKEDIT-008

**metalayzer#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q34](../open-questions/README.md#q34)

**Given** metalayzer#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Yangi mas’ulning warehouse va group scope si mos. Qator mavjud, available.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q34). Tekshiriladigan kod natijasi — Yaratgan ref tengligidan ko‘ra joriy stock, warehouse va item scope tekshiriladi. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Ochiq qaror Q34. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKEDIT-009

**homashyo_rezkachi#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q34](../open-questions/README.md#q34)

**Given** homashyo_rezkachi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Yangi mas’ulning warehouse va group scope si mos. Qator mavjud, available.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q34). Tekshiriladigan kod natijasi — Yaratgan ref tengligidan ko‘ra joriy stock, warehouse va item scope tekshiriladi. Stock va GScale manbasi tuzatiladi. Barcode, document identity, dastlabki kirim aloqasi qoladi. Qayta o‘qilganda joriy qoldiq va material nomi mos. Boshqa order eski ruxsat bilan band qilmasin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Ochiq qaror Q34. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKEDIT-010

**material_taminotchi#1 → brigader#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Bevosita tuzatish.

**When** brigader#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — P roli yoki router yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041) · [`material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope` · stock_and_rolls.rs:1124](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1124). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKEDIT-011

**material_taminotchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Bevosita tuzatish.

**When** aparatchi#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — P roli yoki router yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041) · [`material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope` · stock_and_rolls.rs:1124](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1124). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKEDIT-012

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Bevosita tuzatish.

**When** tayyorlov_masteri#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — P roli yoki router yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041) · [`material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope` · stock_and_rolls.rs:1124](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1124). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKEDIT-013

**material_taminotchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. Bevosita tuzatish.

**When** rezka_master#1 miqdor yoki materialni tuzatadi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — P roli yoki router yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1041](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1041) · [`material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope` · stock_and_rolls.rs:1124](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1124). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKEDIT-014

**material_taminotchi#1 → aparatchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. A/R rulonni band qildi yoki ishlatmoqda.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Oldingi ro‘yxatdagi available yozuvga qaramasdan qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1114](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1114).

#### CR-STOCKEDIT-015

**material_taminotchi#1 → rezka_master#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. A/R rulonni band qildi yoki ishlatmoqda.

**When** material_taminotchi#2 miqdor yoki materialni tuzatadi.

**Then** Oldingi ro‘yxatdagi available yozuvga qaramasdan qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1114](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1114).

#### CR-STOCKEDIT-016

**tayyorlov_masteri#1 → aparatchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 kiritgan xomashyoning barcode va source_receipt_id qiymatlari ma’lum. A/R rulonni band qildi yoki ishlatmoqda.

**When** material_taminotchi#1 miqdor yoki materialni tuzatadi.

**Then** Oldingi ro‘yxatdagi available yozuvga qaramasdan qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/raw-material-stock`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockedit).

Yaqin test — [`material_taminotchi_can_correct_available_raw_material_without_changing_identity` · stock_and_rolls.rs:1114](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1114).


## STOCKPRINT

### Xomashyo yorlig‘ini qayta chiqarish va tasdiq

**Flutter va state** · [`_reprint` · inventory_movements_screen_declarations_part_02.dart:187](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen_declarations_part_02.dart#L187) · [`_reprint` · inventory_movements_screen_declarations_part_02.dart:221](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen_declarations_part_02.dart#L221) · [`MobileApiAdminItemsAstPart03` · mobile_api_admin_items_MobileApiAdminItems_methods_03.dart:61](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L61) · [`adminConfirmRawMaterialStockReprint` · mobile_api_admin_items_MobileApiAdminItems_methods_03.dart:88](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart#L88)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Router** · [`material_routes` · material.rs:60](../../../src/http/router/mobile/admin_route_parts/material.rs#L60) · [`material_routes` · material.rs:64](../../../src/http/router/mobile/admin_route_parts/material.rs#L64)

**Ruxsat** · D/G manager istisnosi. P raw.assign, GScale print va warehouse. T preparation.access, GScale print va o‘zi yuborgan receipt.

**ERP, domen va saqlash** · [`raw_material_stock_reprint_confirm` · raw_material_reprint.rs:94](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L94) · [`record_raw_material_label_reprinted` · raw_material_reprint.rs:187](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L187) · [`new_raw_material_reprint_id` · raw_material_reprint.rs:222](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L222) · [`raw_material_stock` · postgres_gscale_receipt_store.rs:268](../../../src/db/postgres_gscale_receipt_store.rs#L268) · [`raw_material_stock_reprint_prepare` · raw_material_reprint.rs:15](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L15) · [`raw_material_stock_reprint_confirm` · raw_material_reprint.rs:74](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L74) · [`require_material_reprint_capabilities` · raw_material_reprint.rs:104](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L104) · [`reprintable_material_stock` · raw_material_reprint.rs:122](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L122) · [`material_stock_in_scope` · raw_material_reprint.rs:157](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L157) · [`record_raw_material_label_reprinted` · raw_material_reprint.rs:197](../../../src/http/handlers/admin/production_maps/raw_material_reprint.rs#L197)

**Yaqin testlar** · [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269) · [`test · production roll QR reprints the existing label (failure: $printFails)` · preparation_production_journal_test.dart:3396](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3396)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · warehouse, aktiv identifikatori, custody, movement, source/target va rezerv.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-STOCKPRINT-001](../operations/14-inventar.md#cr-stockprint-001) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-STOCKPRINT-002](../operations/14-inventar.md#cr-stockprint-002) | P1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-STOCKPRINT-003](../operations/14-inventar.md#cr-stockprint-003) | P1 → P1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-STOCKPRINT-004](../operations/14-inventar.md#cr-stockprint-004) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-STOCKPRINT-005](../operations/14-inventar.md#cr-stockprint-005) | D1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-006](../operations/14-inventar.md#cr-stockprint-006) | D1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-007](../operations/14-inventar.md#cr-stockprint-007) | D1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-008](../operations/14-inventar.md#cr-stockprint-008) | D1 → Q1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-009](../operations/14-inventar.md#cr-stockprint-009) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-010](../operations/14-inventar.md#cr-stockprint-010) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-011](../operations/14-inventar.md#cr-stockprint-011) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-012](../operations/14-inventar.md#cr-stockprint-012) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-013](../operations/14-inventar.md#cr-stockprint-013) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-014](../operations/14-inventar.md#cr-stockprint-014) | G1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-015](../operations/14-inventar.md#cr-stockprint-015) | P1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-STOCKPRINT-016](../operations/14-inventar.md#cr-stockprint-016) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-017](../operations/14-inventar.md#cr-stockprint-017) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-018](../operations/14-inventar.md#cr-stockprint-018) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-019](../operations/14-inventar.md#cr-stockprint-019) | P1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-020](../operations/14-inventar.md#cr-stockprint-020) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-021](../operations/14-inventar.md#cr-stockprint-021) | T1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-022](../operations/14-inventar.md#cr-stockprint-022) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-023](../operations/14-inventar.md#cr-stockprint-023) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-024](../operations/14-inventar.md#cr-stockprint-024) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-025](../operations/14-inventar.md#cr-stockprint-025) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-026](../operations/14-inventar.md#cr-stockprint-026) | T1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-027](../operations/14-inventar.md#cr-stockprint-027) | G1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-028](../operations/14-inventar.md#cr-stockprint-028) | G1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-029](../operations/14-inventar.md#cr-stockprint-029) | G1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-030](../operations/14-inventar.md#cr-stockprint-030) | P1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-031](../operations/14-inventar.md#cr-stockprint-031) | P1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-032](../operations/14-inventar.md#cr-stockprint-032) | T1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-STOCKPRINT-033](../operations/14-inventar.md#cr-stockprint-033) | T1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-STOCKPRINT-001

**material_taminotchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Aynan shu orderga assignment mos. Reserved, in_use, consumed sinab ko‘rilgan.

**When** material_taminotchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Existing EPC bilan prepare mumkin. Bu edit yoki delete vakolatini bermaydi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#stockprint).

Aniq dalil — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1362](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1362). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-STOCKPRINT-002

**material_taminotchi#1 → admin#1** · P1 · COVERED

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Aynan shu orderga assignment mos. Reserved, in_use, consumed sinab ko‘rilgan.

**When** admin#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Existing EPC bilan prepare mumkin. Bu edit yoki delete vakolatini bermaydi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#stockprint).

Aniq dalil — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1362](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1362). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-STOCKPRINT-003

**material_taminotchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Order ID yo‘q yoki zamonaviy bog‘lanish boshqa.

**When** material_taminotchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Band qatorga mos order zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#stockprint).

Aniq dalil — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1379](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1379). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-STOCKPRINT-004

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Warehouse assignment yo‘q.

**When** admin#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Admin prepare va confirm qilishi mumkin. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#stockprint).

Aniq dalil — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210). [Bajarildi · E06](../test-coverage/runs.md).

#### CR-STOCKPRINT-005

**admin#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Kerakli rol, shaxsiy receipt yoki warehouse berilmagan.

**When** material_taminotchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Ikkala endpoint 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1247](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1247).

#### CR-STOCKPRINT-006

**admin#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Kerakli rol, shaxsiy receipt yoki warehouse berilmagan.

**When** tayyorlov_masteri#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Ikkala endpoint 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1247](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1247).

#### CR-STOCKPRINT-007

**admin#1 → werka#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Kerakli rol, shaxsiy receipt yoki warehouse berilmagan.

**When** werka#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Ikkala endpoint 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1247](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1247).

#### CR-STOCKPRINT-008

**admin#1 → qolipchi#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Kerakli rol, shaxsiy receipt yoki warehouse berilmagan.

**When** qolipchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Ikkala endpoint 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1247](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1247).

#### CR-STOCKPRINT-009

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** tayyorlov_masteri#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269).

#### CR-STOCKPRINT-010

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** tayyorlov_masteri#2 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269).

#### CR-STOCKPRINT-011

**material_taminotchi#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** tayyorlov_masteri#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269).

#### CR-STOCKPRINT-012

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** material_taminotchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269).

#### CR-STOCKPRINT-013

**material_taminotchi#1 → material_taminotchi#2** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** material_taminotchi#2 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269).

#### CR-STOCKPRINT-014

**brigader#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** material_taminotchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269).

#### CR-STOCKPRINT-015

**material_taminotchi#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q51](../open-questions/README.md#q51)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Yangi profilning o‘z scope si qayta tekshiriladi.

**When** brigader#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — T da owns_submitted_production_receipt. P da assigned warehouse zarur. Reprintdan oldin stock qayta o‘qiladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269).

#### CR-STOCKPRINT-016

**material_taminotchi#1 → material_taminotchi#2** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Birinchi shaxs prepare olgan. Ikkinchisida yaroqli id va barcode scope bor.

**When** material_taminotchi#2 avvalgi reprint_id bilan confirm yuboradi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Confirm reprint_id formatini tekshiradi. Prepare aktori bilan bog‘lovchi tekshiruv topilmadi. Hodisa confirm yuborgan actorga yozilishi mumkin. Yangi stock yaratilmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-017

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Birinchi shaxs prepare olgan. Ikkinchisida yaroqli id va barcode scope bor.

**When** material_taminotchi#1 avvalgi reprint_id bilan confirm yuboradi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Confirm reprint_id formatini tekshiradi. Prepare aktori bilan bog‘lovchi tekshiruv topilmadi. Hodisa confirm yuborgan actorga yozilishi mumkin. Yangi stock yaratilmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-018

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Birinchi shaxs prepare olgan. Ikkinchisida yaroqli id va barcode scope bor.

**When** brigader#1 avvalgi reprint_id bilan confirm yuboradi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Confirm reprint_id formatini tekshiradi. Prepare aktori bilan bog‘lovchi tekshiruv topilmadi. Hodisa confirm yuborgan actorga yozilishi mumkin. Yangi stock yaratilmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-019

**material_taminotchi#1 → admin#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Birinchi shaxs prepare olgan. Ikkinchisida yaroqli id va barcode scope bor.

**When** admin#1 avvalgi reprint_id bilan confirm yuboradi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Confirm reprint_id formatini tekshiradi. Prepare aktori bilan bog‘lovchi tekshiruv topilmadi. Hodisa confirm yuborgan actorga yozilishi mumkin. Yangi stock yaratilmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-020

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Xomashyo birinchi actor bilan bog‘langan. Yangi so‘rovchi manager.

**When** admin#2 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Mavjud EPC qayta ishlatiladi. Avvalgi prepare tokenini boshqa shaxs sifatida yuborish alohida savol. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-021

**tayyorlov_masteri#1 → admin#1** · P1 · NOT_COVERED · [Q51](../open-questions/README.md#q51)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Xomashyo birinchi actor bilan bog‘langan. Yangi so‘rovchi manager.

**When** admin#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q51). Tekshiriladigan kod natijasi — Mavjud EPC qayta ishlatiladi. Avvalgi prepare tokenini boshqa shaxs sifatida yuborish alohida savol. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q51. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-022

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** brigader#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-023

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** brigader#2 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-024

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** admin#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** brigader#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-025

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** admin#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-026

**tayyorlov_masteri#1 → brigader#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** brigader#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-027

**brigader#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** tayyorlov_masteri#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-028

**brigader#1 → qolipchi#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** qolipchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-029

**brigader#1 → werka#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** brigader#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** werka#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-030

**material_taminotchi#1 → qolipchi#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** qolipchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-031

**material_taminotchi#1 → werka#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** material_taminotchi#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** werka#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-032

**tayyorlov_masteri#1 → werka#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** werka#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-STOCKPRINT-033

**tayyorlov_masteri#1 → qolipchi#1** · P1 · NOT_COVERED · [Q35](../open-questions/README.md#q35)

**Given** tayyorlov_masteri#1 tizimga kiritgan yoki bog‘lagan stock bor. Dastlabki orderga bog‘liq stock uchun boshqa profil qayta chop yoki tasdiqni tanlaydi.

**When** qolipchi#1 prepare orqali joriy identifikator uchun yorliq so‘raydi.

**Then** Biznes qarori ochiq (Q35). Tekshiriladigan kod natijasi — Manager istisnosi, P ning assignmenti va T ning o‘z receipt sharti bilan solishtiriladi. O‘sha EPC va reprint_id. Prepare fizik chop emas. Confirm joriy scope bilan label_reprinted hodisasini yozishga urinadi. Stock o‘zgarmaydi. Rulonni yangi kirim sifatida yaratmasdan ayni QR bilan ishlash. Audit xatosi bo‘lsa handler muvaffaqiyat bilan qaytishi mumkin.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/raw-material-stock/reprint/prepare` · `POST /v1/mobile/admin/raw-material-stock/reprint/confirm`

**Talab asosi** · Ochiq qaror Q35. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#stockprint).

Yaqin test — [`admin_reprints_raw_material_without_warehouse_assignment` · stock_and_rolls.rs:1210](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1210) · [`material_taminotchi_reprints_existing_assigned_raw_material_identity` · stock_and_rolls.rs:1269](../../../src/http/admin_route_tests/raw_materials/stock_and_rolls.rs#L1269). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.
