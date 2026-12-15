# Rol, paket va boshlang‘ich sahifa

ERP `src/core/auth/models.rs:7–35` va V2 `lib/src/features/shared/models/app_models_declarations_part_01.dart:4–42` bo‘yicha 16 ta principal bir xil. `omborchi` → `werka` alias. `is_apparatus_operator` faqat aparatchi va rezka master, `is_admin_workspace_manager` faqat admin va brigader. `system_role_definitions` 15 ta paket qaytaradi. Umumiy ishlab chiqarish doirasi 12 ta to‘g‘ridan-to‘g‘ri rol va 2 ta chegaradosh rol. Oxirgi ikki qator nazorat profillari. Faollik manbasi ishlaydigan kod yo‘li, real xodimlar soni o‘lchanmadi.

| API role | Vazifa | Default | Paket | Login uchun zarur kod¹ | Custom | Paket bilan home |
| --- | --- | --- | --- | --- | --- | --- |
| aparatchi | Mashina bo‘yicha ijro, WIP, sarf | 2 | 3 | — | almashtirish | /apparatus-queue |
| rezka_master | Faol Cut uskunalari va rezka ishchilari | 3 | 3 | rezka.master.access | kesishma | /apparatus-queue |
| tayyorlov_masteri | Jurnal, material, formula, tayyorlov guruhi | 5 | 5 | preparation.access | almashtirish | /preparation |
| tayyorlov_ishchisi | Masterga bog‘langan ishchi, kesish navbati | 0 | — | — | ∅ | /preparation-worker-queue |
| brigader | Chegaralangan umumiy boshqaruv | 31 | 31 | brigader.access | kesishma | /brigader-home |
| admin | Reja, boshqaruv, sozlash | 34 | 34 | — | almashtirish | /admin-home |
| material_taminotchi | Material vazifalari, kirim, ulash | 7 | 7 | — | almashtirish | /material-home |
| homashyo_rezkachi | Homashyo rulonini bo‘lish | 1 | 1 | raw_material.split | almashtirish | /raw-material-split |
| metalayzer | Metalayzerga berilgan material va natija | 1 | 1 | metalayzer.access | kesishma | /metalayzer |
| chiqindi_qabulchi | Chiqindi idishlari va qabul | 1 | 1 | waste.receive | kesishma | /waste-receiving |
| qolipchi | Qolip vazifalari, to‘plamlar, qaytarish | 2 | 2 | qolip.manage | almashtirish | /qolip |
| boyoqchi | Qaytgan bo‘yoq | 2 | 2 | boyoqchi.access | almashtirish | /boyoqchi-home |
| sales_manager | Faqat umumiy rejalash va order | 11 | 11 | sales.access | kesishma | /sales-home |
| werka | Faqat ishlab chiqarish ombori bilan tutashuv | 7 | 7 | — | almashtirish | /werka-home |
| customer | Standart ish joyi tashqarida, legacy assignment nazorati | 1 | 1 | — | almashtirish | /customer-home |
| supplier | Standart ish joyi tashqarida, custom nazorati | 3 | 3 | — | almashtirish | /supplier-home |

¹ `src/http/handlers/auth.rs:26–145`. «—» bu yerda qo‘shimcha capability sharti topilmaganini bildiradi. Loginning boshqa credential, bloklanish va akkaunt shartlari saqlanadi. `src/core/auth/service/login.rs:43–99` va `src/core/auth/service/worker_login.rs:8–56` asl principalni tanlaydi. Tayyorlov ishchisi uchun login qayta tasdiqlanadi (`src/http/handlers/auth.rs:129–136`).

## Paketlarga ajratish

| Rol | Assignment bo‘lmaganda | System assignment |
| --- | --- | --- |
| aparatchi | returned_paint.request.create, inventory.movement.manage | returned_paint.request.create, apparatus.queue.read, apparatus.queue.manage |
| rezka_master | rezka.master.access, apparatus.queue.read, apparatus.queue.manage | default bilan teng |
| tayyorlov_masteri | preparation.access, gscale.catalog.read, gscale.print, rps.batch.manage, raw_material.assign | default bilan teng |
| tayyorlov_ishchisi | ∅ | paket yo‘q |
| brigader | brigader.access, production.map.read, production.order.create, production.order.edit, production.map.edit, role.capability.read, returned_paint.request.create, push.token.manage, catalog.item.read, catalog.item.create, catalog.item_group.read, catalog.item_group.manage, catalog.item.bulk_move, party.supplier.read, party.supplier.manage, party.supplier.item.assign, party.supplier.code.manage, party.customer.read, party.customer.manage, party.customer.item.assign, party.customer.code.manage, admin.activity.read, werka.code.manage, production.map.manage, factory.location.manage, inventory.movement.manage, gscale.catalog.read, gscale.print, rps.batch.manage, raw_material.rule.manage, raw_material.assign | default bilan teng |
| admin | production.map.read, production.order.create, production.order.edit, production.map.edit, admin.access, role.capability.read, role.capability.manage, admin.settings.read, admin.settings.manage, returned_paint.request.create, catalog.item.read, catalog.item.create, catalog.item_group.read, catalog.item_group.manage, catalog.item.bulk_move, party.supplier.read, party.supplier.manage, party.supplier.item.assign, party.supplier.code.manage, party.customer.read, party.customer.manage, party.customer.item.assign, party.customer.code.manage, admin.activity.read, werka.code.manage, production.map.manage, factory.location.manage, inventory.movement.manage, gscale.catalog.read, gscale.print, rps.batch.manage, rezka.split.manage, raw_material.rule.manage, raw_material.assign | default bilan teng |
| material_taminotchi | catalog.item.create, inventory.movement.manage, material.paddon.pack, gscale.catalog.read, gscale.print, rps.batch.manage, raw_material.assign | default bilan teng |
| homashyo_rezkachi | raw_material.split | default bilan teng |
| metalayzer | metalayzer.access | default bilan teng |
| chiqindi_qabulchi | waste.receive | default bilan teng |
| qolipchi | inventory.movement.manage, qolip.manage | default bilan teng |
| boyoqchi | boyoqchi.access, returned_paint.request.read | default bilan teng |
| sales_manager | sales.access, production.map.read, production.order.create, production.order.edit, production.map.edit, push.token.manage, catalog.item.read, catalog.item.create, catalog.item_group.read, party.customer.read, party.customer.manage | default bilan teng |
| werka | werka.access, push.token.manage, inventory.movement.manage, gscale.catalog.read, gscale.print, rps.batch.manage, raw_material.assign | default bilan teng |
| customer | customer.access | default bilan teng |
| supplier | supplier.access, push.token.manage, supplier.avatar.manage | default bilan teng |

- `src/core/authz/queries.rs:28–88` aparatchi paketiga `base_role=None` bilan ikki navbat kodi va bo‘yoq yuborishni yozadi. Assignment bo‘lmagan aparatchi uchun `inventory.movement.manage` va `returned_paint.request.create` keladi. Boshlang‘ich manzil `/admin-home`. Matritsa ishchi qatorlarida aniq `aparatchi` paketi va mos uskuna, qo‘shimcha jadvalda paketsiz holat berilgan.
- `src/core/admin/service/roles.rs:247–280` avval `principal_role:trim(ref)`, faqat aparatchi topilmasa `customer` kalitini tekshiradi. Bitta assignment mavjud. Custom paket defaultni almashtiradi. Beshta yopiq rolda paket default bilan kesishadi. Tayyorlov ishchisida har doim bo‘sh. Admin ham universal istisno olmaydi.
- `src/core/admin/service/roles.rs:89–111` dagi umumiy admin komponentlarida `admin.access OR (brigader AND brigader.access)`. Oddiy `principal_has_capability` buni qo‘shmaydi. `src/app.rs:135–177` rezka masterga faol Cut ro‘yxatini tuzadi. Boshqalarda assignment. `show_all_worker_apparatus` ko‘rish doirasini o‘zgartirishi mumkin.
- Mijoz asosli eski aparatchi topshirig‘i `src/core/authz_tests.rs:32,67,86` bilan qoplangan. `src/http/admin_route_tests/auth_roles.rs:382,465` custom grant va login, `src/http/admin_route_tests/brigader_permissions.rs:147` va `src/core/admin/service/session_security_tests.rs:225` yopiq rol chegarasini tekshiradi. V2 `test/role_serialization_test.dart:5,40` va `test/app_session_capability_test.dart:19,58,268` profilni tekshiradi.

## Qarorlar manzili

[Rol belgisi va qamrovi](../permissions/aliases.md) · [Standart](../decision-tables/standard.csv) · [Aparatchi paketli va paketsiz](../decision-tables/aparatchi.csv) · [Custom](../decision-tables/counts.csv). Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.
