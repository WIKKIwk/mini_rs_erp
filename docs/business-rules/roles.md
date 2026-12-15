# Rollar va vakolatlar

[Indeks](INDEX.md) · [V2 navigatsiyasi](navigation.md) · [HTTP](HTTP.md) · [Rollararo qarorlar](cross-role.md) · [Ruxsat kartalari](rules/access.md)

ERP va V2 da 16 ta rol topildi. 12 tasi ishlab chiqarish va boshqaruv doirasida tahlil qilindi. Savdo va ombor faqat ishlab chiqarish bilan tutashgan joylarida, qolgan ikki rol identifikatsiya va umumiy ruxsat chegaralarida tekshirildi. `omborchi` → `werka` taxallusi, [`PrincipalRole`:9](../../src/core/auth/models.rs#L9) va [`userRoleFromJson`:35](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L35). Har rol nomi alohida amallar ro‘yxatini ochadi.

| Rol | ERP | V2 | Doira | Karta | Default grant |
|---|---|---|---|---|---|
| [`aparatchi`](roles/aparatchi.md) | [`Aparatchi`:110](../../src/core/authz/normalize.rs#L110) | [`aparatchi`:8](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L8) | Asosiy | 125 | 2 |
| [`rezka_master`](roles/rezka_master.md) | [`RezkaMaster`:118](../../src/core/authz/normalize.rs#L118) | [`rezkaMaster`:18](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L18) | Asosiy | 87 | 3 |
| [`brigader`](roles/brigader.md) | [`Brigader`:117](../../src/core/authz/normalize.rs#L117) | [`brigader`:17](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L17) | Asosiy | 169 | 31 |
| [`admin`](roles/admin.md) | [`Admin`:122](../../src/core/authz/normalize.rs#L122) | [`admin`:14](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L14) | Asosiy | 175 | 34 |
| [`tayyorlov_masteri`](roles/tayyorlov_masteri.md) | [`TayyorlovMasteri`:113](../../src/core/authz/normalize.rs#L113) | [`tayyorlovMasteri`:11](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L11) | Asosiy | 79 | 5 |
| [`tayyorlov_ishchisi`](roles/tayyorlov_ishchisi.md) | [`TayyorlovIshchisi`:114](../../src/core/authz/normalize.rs#L114) | [`tayyorlovIshchisi`:12](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L12) | Asosiy | 19 | 0 |
| [`homashyo_rezkachi`](roles/homashyo_rezkachi.md) | [`HomashyoRezkachi`:115](../../src/core/authz/normalize.rs#L115) | [`homashyoRezkachi`:15](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L15) | Asosiy | 17 | 1 |
| [`qolipchi`](roles/qolipchi.md) | [`Qolipchi`:111](../../src/core/authz/normalize.rs#L111) | [`qolipchi`:9](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L9) | Asosiy | 36 | 2 |
| [`boyoqchi`](roles/boyoqchi.md) | [`Boyoqchi`:112](../../src/core/authz/normalize.rs#L112) | [`boyoqchi`:10](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L10) | Asosiy | 10 | 2 |
| [`material_taminotchi`](roles/material_taminotchi.md) | [`MaterialTaminotchi`:121](../../src/core/authz/normalize.rs#L121) | [`materialTaminotchi`:13](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L13) | Asosiy | 57 | 7 |
| [`metalayzer`](roles/metalayzer.md) | [`Metalayzer`:119](../../src/core/authz/normalize.rs#L119) | [`metalayzer`:19](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L19) | Asosiy | 14 | 1 |
| [`chiqindi_qabulchi`](roles/chiqindi_qabulchi.md) | [`ChiqindiQabulchi`:120](../../src/core/authz/normalize.rs#L120) | [`chiqindiQabulchi`:20](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L20) | Asosiy | 10 | 1 |
| [`werka`](roles/werka.md) | [`Werka`:108](../../src/core/authz/normalize.rs#L108) | [`werka`:6](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L6) | MES bilan tutashuv | 26 | 7 |
| [`sales_manager`](roles/sales_manager.md) | [`SalesManager`:116](../../src/core/authz/normalize.rs#L116) | [`salesManager`:16](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L16) | MES bilan tutashuv | 26 | 11 |
| [`customer`](roles/customer.md) | [`Customer`:109](../../src/core/authz/normalize.rs#L109) | [`customer`:7](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L7) | Inventar | 3 | 1 |
| [`supplier`](roles/supplier.md) | [`Supplier`:107](../../src/core/authz/normalize.rs#L107) | [`supplier`:5](../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L5) | Inventar | 1 | 3 |

## Huquqni tekshirish tartibi

1. [BR-ACCESS-013](rules/access.md#br-access-013) · [BR-ACCESS-014](rules/access.md#br-access-014) · [BR-ACCESS-015](rules/access.md#br-access-015) bilan principal, faol hisob, token va profilni tekshiring. [`is_apparatus_operator`:28](../../src/core/auth/models.rs#L28) operatorni ikki rolga, [`is_admin_workspace_manager`:32](../../src/core/auth/models.rs#L32) boshqaruvchini admin va brigaderga ajratadi.
2. [BR-ACCESS-001](rules/access.md#br-access-001) · [BR-ACCESS-007](rules/access.md#br-access-007) · [BR-ACCESS-008](rules/access.md#br-access-008) uchun tayinlov kaliti rol va ref. [`principal_assignment`:262](../../src/core/admin/service/roles.rs#L262) aparatchida kerak bo‘lsa customer kalitini izlaydi. Tayinlov bo‘lib, rol topilmasa [`principal_assigned_role`:247](../../src/core/admin/service/roles.rs#L247) xato beradi. Ruxsat tekshiruvi yopiladi. Tayinlov topilmasa [`has_capability`:105](../../src/core/authz/queries.rs#L105) dagi default ishlaydi.
3. [`principal_has_capability`:113](../../src/core/admin/service/roles.rs#L113) da rezka_master, brigader, sales_manager, metalayzer va chiqindi_qabulchi uchun berilgan grant native ro‘yxatda ham bo‘lishi shart. [`principal_capability_codes`:155](../../src/core/admin/service/roles.rs#L155) profilga shu kesishmani beradi. Tayyorlov ishchisida umumiy tekshiruv false, maxsus rol, jamoa va worker tekshiruvlari bor.
4. [`authorize_any_capability`:13](../../src/http/handlers/admin/system/auth.rs#L13) va [`principal_has_admin_workspace_access`:92](../../src/core/admin/service/roles.rs#L92) dagi admin ish maydoni yordamchisi AdminAccess yoki brigader va BrigaderAccess ni ko‘radi. Bu boshqa handlerdagi aniq role checkni almashtirmaydi. [BR-ACCESS-003](rules/access.md#br-access-003) · [BR-ACCESS-004](rules/access.md#br-access-004) · [BR-ACCESS-005](rules/access.md#br-access-005) · [BR-ACCESS-006](rules/access.md#br-access-006) da avval yopiq yo‘llarni chiqarib tashlang.
5. [BR-MACHINE-001](rules/machine.md#br-machine-001) · [BR-MACHINE-002](rules/machine.md#br-machine-002) · [BR-ACCESS-012](rules/access.md#br-access-012) · [BR-STOCK-011](rules/stock.md#br-stock-011) bo‘yicha uskuna, guruh va omborni ajrating. Keyin tarix, scope, revision, batch, stage, actor va biznes holatini ko‘ring. Ochiq sahifa o‘zgartirish uchun alohida dalil bermaydi.

## Uch xil ro‘yxat

PrincipalRole va UserRole 16 tadan. [`system_role_definitions`:28](../../src/core/authz/queries.rs#L28) dagi tizim paketlari 15 ta. Tayyorlov ishchisi unga kirmaydi. [`system_role_ids`:126](../../src/core/authz/normalize.rs#L126) custom nomi uchun 14 ta rezerv ID beradi. tayyorlov_masteri farqi [C-11](inconsistencies.md#c-11) da.

**Aparatchi** uchun [`Capability::ApparatusQueueRead`:310](../../src/core/authz_catalog.rs#L310) dagi queue huquqlari default holatda faqat Rezka masterida. [`system_role_definitions`:70](../../src/core/authz/queries.rs#L70) dagi aparatchi tizim paketi alohida, base_role yo‘q. Shu sabab rol kodi, tayinlangan paket va haqiqiy profilni uch bosqichda tekshirish kerak.

## Default capability katalogi

52 ta kod. Belgilar Rust enum qiymatiga bog‘langan. Haqiqiy so‘rovda yuqoridagi cheklovlar kuchda.

| Kod | Rust | Default rollar |
|---|---|---|
| `waste.receive` | [`WasteReceive`:42](../../src/core/authz_catalog.rs#L42) | [chiqindi_qabulchi](roles/chiqindi_qabulchi.md) |
| `metalayzer.access` | [`MetalayzerAccess`:48](../../src/core/authz_catalog.rs#L48) | [metalayzer](roles/metalayzer.md) |
| `rezka.master.access` | [`RezkaMasterAccess`:54](../../src/core/authz_catalog.rs#L54) | [rezka_master](roles/rezka_master.md) |
| `brigader.access` | [`BrigaderAccess`:60](../../src/core/authz_catalog.rs#L60) | [brigader](roles/brigader.md) |
| `sales.access` | [`SalesAccess`:66](../../src/core/authz_catalog.rs#L66) | [sales_manager](roles/sales_manager.md) |
| `production.map.read` | [`ProductionMapRead`:72](../../src/core/authz_catalog.rs#L72) | [admin](roles/admin.md), [sales_manager](roles/sales_manager.md), [brigader](roles/brigader.md) |
| `production.order.create` | [`ProductionOrderCreate`:78](../../src/core/authz_catalog.rs#L78) | [admin](roles/admin.md), [sales_manager](roles/sales_manager.md), [brigader](roles/brigader.md) |
| `production.order.edit` | [`ProductionOrderEdit`:84](../../src/core/authz_catalog.rs#L84) | [admin](roles/admin.md), [sales_manager](roles/sales_manager.md), [brigader](roles/brigader.md) |
| `production.map.edit` | [`ProductionMapEdit`:90](../../src/core/authz_catalog.rs#L90) | [admin](roles/admin.md), [sales_manager](roles/sales_manager.md), [brigader](roles/brigader.md) |
| `raw_material.split` | [`RawMaterialSplitAccess`:96](../../src/core/authz_catalog.rs#L96) | [homashyo_rezkachi](roles/homashyo_rezkachi.md) |
| `preparation.access` | [`PreparationAccess`:102](../../src/core/authz_catalog.rs#L102) | [tayyorlov_masteri](roles/tayyorlov_masteri.md) |
| `admin.access` | [`AdminAccess`:108](../../src/core/authz_catalog.rs#L108) | [admin](roles/admin.md) |
| `role.capability.read` | [`RoleCapabilityRead`:114](../../src/core/authz_catalog.rs#L114) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `role.capability.manage` | [`RoleCapabilityManage`:120](../../src/core/authz_catalog.rs#L120) | [admin](roles/admin.md) |
| `admin.settings.read` | [`AdminSettingsRead`:126](../../src/core/authz_catalog.rs#L126) | [admin](roles/admin.md) |
| `admin.settings.manage` | [`AdminSettingsManage`:132](../../src/core/authz_catalog.rs#L132) | [admin](roles/admin.md) |
| `werka.access` | [`WerkaAccess`:138](../../src/core/authz_catalog.rs#L138) | [werka](roles/werka.md) |
| `supplier.access` | [`SupplierAccess`:144](../../src/core/authz_catalog.rs#L144) | [supplier](roles/supplier.md) |
| `customer.access` | [`CustomerAccess`:150](../../src/core/authz_catalog.rs#L150) | [customer](roles/customer.md) |
| `boyoqchi.access` | [`BoyoqchiAccess`:156](../../src/core/authz_catalog.rs#L156) | [boyoqchi](roles/boyoqchi.md) |
| `returned_paint.request.create` | [`ReturnedPaintRequestCreate`:162](../../src/core/authz_catalog.rs#L162) | [admin](roles/admin.md), [aparatchi](roles/aparatchi.md), [brigader](roles/brigader.md) |
| `returned_paint.request.read` | [`ReturnedPaintRequestRead`:168](../../src/core/authz_catalog.rs#L168) | [boyoqchi](roles/boyoqchi.md) |
| `push.token.manage` | [`PushTokenManage`:174](../../src/core/authz_catalog.rs#L174) | [brigader](roles/brigader.md), [supplier](roles/supplier.md), [werka](roles/werka.md), [sales_manager](roles/sales_manager.md) |
| `supplier.avatar.manage` | [`SupplierAvatarManage`:185](../../src/core/authz_catalog.rs#L185) | [supplier](roles/supplier.md) |
| `catalog.item.read` | [`CatalogItemRead`:191](../../src/core/authz_catalog.rs#L191) | [admin](roles/admin.md), [sales_manager](roles/sales_manager.md), [brigader](roles/brigader.md) |
| `catalog.item.create` | [`CatalogItemCreate`:197](../../src/core/authz_catalog.rs#L197) | [brigader](roles/brigader.md), [admin](roles/admin.md), [material_taminotchi](roles/material_taminotchi.md), [sales_manager](roles/sales_manager.md) |
| `catalog.item_group.read` | [`CatalogItemGroupRead`:208](../../src/core/authz_catalog.rs#L208) | [admin](roles/admin.md), [sales_manager](roles/sales_manager.md), [brigader](roles/brigader.md) |
| `catalog.item_group.manage` | [`CatalogItemGroupManage`:214](../../src/core/authz_catalog.rs#L214) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `catalog.item.bulk_move` | [`CatalogItemBulkMove`:220](../../src/core/authz_catalog.rs#L220) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `party.supplier.read` | [`SupplierDirectoryRead`:226](../../src/core/authz_catalog.rs#L226) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `party.supplier.manage` | [`SupplierDirectoryManage`:232](../../src/core/authz_catalog.rs#L232) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `party.supplier.item.assign` | [`SupplierItemAssign`:238](../../src/core/authz_catalog.rs#L238) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `party.supplier.code.manage` | [`SupplierCodeManage`:244](../../src/core/authz_catalog.rs#L244) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `party.customer.read` | [`CustomerDirectoryRead`:250](../../src/core/authz_catalog.rs#L250) | [admin](roles/admin.md), [sales_manager](roles/sales_manager.md), [brigader](roles/brigader.md) |
| `party.customer.manage` | [`CustomerDirectoryManage`:256](../../src/core/authz_catalog.rs#L256) | [admin](roles/admin.md), [sales_manager](roles/sales_manager.md), [brigader](roles/brigader.md) |
| `party.customer.item.assign` | [`CustomerItemAssign`:262](../../src/core/authz_catalog.rs#L262) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `party.customer.code.manage` | [`CustomerCodeManage`:268](../../src/core/authz_catalog.rs#L268) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `admin.activity.read` | [`AdminActivityRead`:274](../../src/core/authz_catalog.rs#L274) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `werka.code.manage` | [`WerkaCodeManage`:280](../../src/core/authz_catalog.rs#L280) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `production.map.manage` | [`ProductionMapManage`:286](../../src/core/authz_catalog.rs#L286) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `factory.location.manage` | [`FactoryLocationManage`:292](../../src/core/authz_catalog.rs#L292) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `inventory.movement.manage` | [`InventoryMovementManage`:298](../../src/core/authz_catalog.rs#L298) | [brigader](roles/brigader.md), [admin](roles/admin.md), [werka](roles/werka.md), [material_taminotchi](roles/material_taminotchi.md), [qolipchi](roles/qolipchi.md), [aparatchi](roles/aparatchi.md) |
| `material.paddon.pack` | [`MaterialPaddonPack`:304](../../src/core/authz_catalog.rs#L304) | [material_taminotchi](roles/material_taminotchi.md) |
| `apparatus.queue.read` | [`ApparatusQueueRead`:310](../../src/core/authz_catalog.rs#L310) | [rezka_master](roles/rezka_master.md) |
| `apparatus.queue.manage` | [`ApparatusQueueManage`:316](../../src/core/authz_catalog.rs#L316) | [rezka_master](roles/rezka_master.md) |
| `gscale.catalog.read` | [`GscaleCatalogRead`:322](../../src/core/authz_catalog.rs#L322) | [admin](roles/admin.md), [werka](roles/werka.md), [material_taminotchi](roles/material_taminotchi.md), [tayyorlov_masteri](roles/tayyorlov_masteri.md), [brigader](roles/brigader.md) |
| `gscale.print` | [`GscalePrint`:328](../../src/core/authz_catalog.rs#L328) | [admin](roles/admin.md), [werka](roles/werka.md), [material_taminotchi](roles/material_taminotchi.md), [tayyorlov_masteri](roles/tayyorlov_masteri.md), [brigader](roles/brigader.md) |
| `rps.batch.manage` | [`RpsBatchManage`:334](../../src/core/authz_catalog.rs#L334) | [admin](roles/admin.md), [werka](roles/werka.md), [material_taminotchi](roles/material_taminotchi.md), [tayyorlov_masteri](roles/tayyorlov_masteri.md), [brigader](roles/brigader.md) |
| `rezka.split.manage` | [`RezkaSplitManage`:340](../../src/core/authz_catalog.rs#L340) | [admin](roles/admin.md) |
| `qolip.manage` | [`QolipManage`:346](../../src/core/authz_catalog.rs#L346) | [qolipchi](roles/qolipchi.md) |
| `raw_material.rule.manage` | [`RawMaterialRuleManage`:352](../../src/core/authz_catalog.rs#L352) | [admin](roles/admin.md), [brigader](roles/brigader.md) |
| `raw_material.assign` | [`RawMaterialAssign`:358](../../src/core/authz_catalog.rs#L358) | [admin](roles/admin.md), [werka](roles/werka.md), [material_taminotchi](roles/material_taminotchi.md), [tayyorlov_masteri](roles/tayyorlov_masteri.md), [brigader](roles/brigader.md) |
