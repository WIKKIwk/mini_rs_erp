# Ruxsatlar katalogi

`src/core/authz/models.rs:7–60` dagi 52 ta `Capability` uchun `src/core/authz_catalog.rs:40–363` dan kod va default ro‘yxat olindi. `src/core/authz/queries.rs:21–26,90–111` kodni izlashda chetlarini tozalaydi va aniq tenglikka tayanadi. `*.manage` o‘z-o‘zidan `*.read` bermaydi. Oxirgi ustun `routeCapabilities` ichidagi murojaatlar soni, maxsus rol yo‘llari alohida. `∅` literal yo‘qligini anglatadi. [CSV](../permission-inventory.csv) ichida qo‘shimcha ravishda handler va Dart fayl:satr ro‘yxatlari bor. Mashina jarayon profili ham «capabilities» deb ataladi, ammo bu akkaunt ruxsati emas.

| ID | Kod | Rust | Katalog satri | Default principal | V2 statik yo‘l soni |
| --- | --- | --- | --- | --- | --- |
| CAP-01 | `waste.receive` | WasteReceive | 42 | chiqindi_qabulchi | 2 |
| CAP-02 | `metalayzer.access` | MetalayzerAccess | 48 | metalayzer | 2 |
| CAP-03 | `rezka.master.access` | RezkaMasterAccess | 54 | rezka_master | 0 |
| CAP-04 | `brigader.access` | BrigaderAccess | 60 | brigader | 1 |
| CAP-05 | `sales.access` | SalesAccess | 66 | sales_manager | 1 |
| CAP-06 | `production.map.read` | ProductionMapRead | 72 | admin, sales_manager, brigader | 1 |
| CAP-07 | `production.order.create` | ProductionOrderCreate | 78 | admin, sales_manager, brigader | 2 |
| CAP-08 | `production.order.edit` | ProductionOrderEdit | 84 | admin, sales_manager, brigader | 1 |
| CAP-09 | `production.map.edit` | ProductionMapEdit | 90 | admin, sales_manager, brigader | 1 |
| CAP-10 | `raw_material.split` | RawMaterialSplitAccess | 96 | homashyo_rezkachi | 2 |
| CAP-11 | `preparation.access` | PreparationAccess | 102 | tayyorlov_masteri | 10 |
| CAP-12 | `admin.access` | AdminAccess | 108 | admin | 24 |
| CAP-13 | `role.capability.read` | RoleCapabilityRead | 114 | admin, brigader | 2 |
| CAP-14 | `role.capability.manage` | RoleCapabilityManage | 120 | admin | 2 |
| CAP-15 | `admin.settings.read` | AdminSettingsRead | 126 | admin | 4 |
| CAP-16 | `admin.settings.manage` | AdminSettingsManage | 132 | admin | 1 |
| CAP-17 | `werka.access` | WerkaAccess | 138 | werka | 24 |
| CAP-18 | `supplier.access` | SupplierAccess | 144 | supplier | 11 |
| CAP-19 | `customer.access` | CustomerAccess | 150 | customer | 5 |
| CAP-20 | `boyoqchi.access` | BoyoqchiAccess | 156 | boyoqchi | 2 |
| CAP-21 | `returned_paint.request.create` | ReturnedPaintRequestCreate | 162 | admin, aparatchi, brigader | 0 |
| CAP-22 | `returned_paint.request.read` | ReturnedPaintRequestRead | 168 | boyoqchi | 0 |
| CAP-23 | `push.token.manage` | PushTokenManage | 174 | brigader, supplier, werka, sales_manager | 0 |
| CAP-24 | `supplier.avatar.manage` | SupplierAvatarManage | 185 | supplier | 0 |
| CAP-25 | `catalog.item.read` | CatalogItemRead | 191 | admin, sales_manager, brigader | 3 |
| CAP-26 | `catalog.item.create` | CatalogItemCreate | 197 | brigader, admin, material_taminotchi, sales_manager | 5 |
| CAP-27 | `catalog.item_group.read` | CatalogItemGroupRead | 208 | admin, sales_manager, brigader | 2 |
| CAP-28 | `catalog.item_group.manage` | CatalogItemGroupManage | 214 | admin, brigader | 3 |
| CAP-29 | `catalog.item.bulk_move` | CatalogItemBulkMove | 220 | admin, brigader | 3 |
| CAP-30 | `party.supplier.read` | SupplierDirectoryRead | 226 | admin, brigader | 4 |
| CAP-31 | `party.supplier.manage` | SupplierDirectoryManage | 232 | admin, brigader | 4 |
| CAP-32 | `party.supplier.item.assign` | SupplierItemAssign | 238 | admin, brigader | 3 |
| CAP-33 | `party.supplier.code.manage` | SupplierCodeManage | 244 | admin, brigader | 1 |
| CAP-34 | `party.customer.read` | CustomerDirectoryRead | 250 | admin, sales_manager, brigader | 3 |
| CAP-35 | `party.customer.manage` | CustomerDirectoryManage | 256 | admin, sales_manager, brigader | 4 |
| CAP-36 | `party.customer.item.assign` | CustomerItemAssign | 262 | admin, brigader | 1 |
| CAP-37 | `party.customer.code.manage` | CustomerCodeManage | 268 | admin, brigader | 1 |
| CAP-38 | `admin.activity.read` | AdminActivityRead | 274 | admin, brigader | 2 |
| CAP-39 | `werka.code.manage` | WerkaCodeManage | 280 | admin, brigader | 4 |
| CAP-40 | `production.map.manage` | ProductionMapManage | 286 | admin, brigader | 15 |
| CAP-41 | `factory.location.manage` | FactoryLocationManage | 292 | admin, brigader | 2 |
| CAP-42 | `inventory.movement.manage` | InventoryMovementManage | 298 | brigader, admin, werka, material_taminotchi, qolipchi, aparatchi | 2 |
| CAP-43 | `material.paddon.pack` | MaterialPaddonPack | 304 | material_taminotchi | 0 |
| CAP-44 | `apparatus.queue.read` | ApparatusQueueRead | 310 | rezka_master | 6 |
| CAP-45 | `apparatus.queue.manage` | ApparatusQueueManage | 316 | rezka_master | 6 |
| CAP-46 | `gscale.catalog.read` | GscaleCatalogRead | 322 | admin, werka, material_taminotchi, tayyorlov_masteri, brigader | 3 |
| CAP-47 | `gscale.print` | GscalePrint | 328 | admin, werka, material_taminotchi, tayyorlov_masteri, brigader | 3 |
| CAP-48 | `rps.batch.manage` | RpsBatchManage | 334 | admin, werka, material_taminotchi, tayyorlov_masteri, brigader | 3 |
| CAP-49 | `rezka.split.manage` | RezkaSplitManage | 340 | admin | 2 |
| CAP-50 | `qolip.manage` | QolipManage | 346 | qolipchi | 12 |
| CAP-51 | `raw_material.rule.manage` | RawMaterialRuleManage | 352 | admin, brigader | 3 |
| CAP-52 | `raw_material.assign` | RawMaterialAssign | 358 | admin, werka, material_taminotchi, tayyorlov_masteri, brigader | 8 |

`default_roles` guruhlari (`src/core/authz_catalog.rs:4–38`) qayta ishlatiladigan massivlar. `ADMIN_ONLY`, `ADMIN_BRIGADER`, `ADMIN_SALES_BRIGADER`, `ADMIN_APARATCHI_BRIGADER`, `ADMIN_WERKA_MATERIAL_TAYYORLOV_BRIGADER_SCOPE` va `INVENTORY_MOVEMENT_ROLES` kabi nomlar rol merosini yaratmaydi. Panel katalogi, rol paketi va real profil o‘rtasidagi farq [rollarda](../roles/README.md) ko‘rsatilgan.

Ruxsat inventariga barcha kodlar kirdi. Alohida savdo, yetkazib beruvchi, mijoz, push va avatar jarayonlari bo‘yicha biznes qarorlari ishlab chiqarish matritsasiga qo‘shilmagan. `returned_paint.request.create` uchun V2 kodida aniq string topilmadi. Bu holatning o‘zi xato dalili bo‘la olmaydi.

## Koddan amalga o‘tish

[Formulalar](aliases.md) va [CAP → X indeksi](by-action.csv) har bir mahalliy shartni [HTTP reyestri](../backend/endpoints.csv) bilan bog‘laydi. Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.
