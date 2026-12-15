# Formulalar va identifikatorlar

Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.

[To‘liq katalog](README.md) · [Ruxsatdan amalga](by-action.csv) · [Endpointdan amalga](../backend/endpoints.csv) · [Standart paketlar](../roles/README.md)

## Rollar

| Belgi | Principal | Matritsadagi qator | Doira |
| --- | --- | --- | --- |
| A | aparatchi | 619 | ishlab chiqarish |
| R | rezka_master | 619 | ishlab chiqarish |
| T | tayyorlov_masteri | 619 | ishlab chiqarish |
| I | tayyorlov_ishchisi | 619 | ishlab chiqarish |
| B | brigader | 619 | ishlab chiqarish |
| D | admin | 619 | ishlab chiqarish |
| M | material_taminotchi | 619 | ishlab chiqarish |
| H | homashyo_rezkachi | 619 | ishlab chiqarish |
| Z | metalayzer | 619 | ishlab chiqarish |
| W | chiqindi_qabulchi | 619 | ishlab chiqarish |
| Q | qolipchi | 619 | ishlab chiqarish |
| Y | boyoqchi | 619 | ishlab chiqarish |
| S | sales_manager | 116 | umumiy amallar |
| L | werka | 107 | umumiy amallar |
| C | customer | 0 | faqat parser va profil nazorati |
| K | supplier | 0 | faqat parser va profil nazorati |

`AR` — A yoki R. Formulada `@AR` aynan shu ikki asl roldan birini bildiradi. `@D` haqiqiy adminni, `adm` esa admin.access kodini tekshiradi. Faqat ruxsatlar almashsa ham principal roli o‘zgarmaydi. Natija jadvalidagi `I` harfi *ataylab cheklov*, rol ustunidagi `I` esa *tayyorlov ishchisi*.

## Ifodalar

- `&` barcha shartlar, `|` kamida bittasi, `!` inkor. Avval qavs, so‘ng inkor, AND, OR. `1` shu qatlamda ortiqcha kod sharti yo‘q. `0` yopiq. `?` mobil yo‘l aniq emas. `—` qo‘llanmaydi yoki ro‘yxat bo‘sh. `∅` kodlar to‘plami bo‘sh.
- `work` bitta yozish filtri. `qr` bilan `qm` mustaqil. `aw` faqat admin komponentini qayta ishlatadigan helper joyida kengayadi. `aw` formulasi `adm` bilan tekshiradigan boshqa handlerga ko‘chmaydi.
- `rolesload` va `appload` bir necha so‘rovning umumiy sharti. Katalogda bunday alohida permissionlar yo‘q. Mavjud paketda kod borligi, endpointni o‘qish va sahifadagi amaldan foydalanish turlicha qarorlar.
- `by-action.csv` koddan ta’sirlanishi mumkin bo‘lgan X yo‘llarini ko‘rsatadi. Rol filtri yoxud OR tarmog‘i kod talabini bekor qilishi mumkin. `Roles in local set` ruxsat olgan rollar ro‘yxatini bermaydi.

| Qisqartma | Formula |
| --- | --- |
| `aw` | `(adm\|(@B&br))` |
| `maps` | `(aw\|pm\|read)` |
| `work` | `(aw\|pm\|qm)` |
| `mapr` | `(aw\|pm\|read\|qr)` |
| `broad` | `(aw\|pm\|read\|qr\|raw\|mold\|prep)` |
| `machine` | `(aw\|pm\|cat\|qr\|raw\|mold\|prep)` |
| `ops` | `@AR` |
| `boss` | `@DB` |
| `master` | `(@T&prep)` |
| `operator` | `(@AR&qm)` |
| `reader` | `(@AR&qr)` |
| `rcut` | `(@R&rez)` |
| `recv` | `(@W&waste)` |
| `metalwork` | `(@Z&metal)` |
| `cutworker` | `(@I\|(@H&split))` |
| `qwrite` | `(aw\|pm)` |
| `rolesload` | `(rr&sr&pr&cr&machine)` |
| `appload` | `((aw\|pm\|cat\|qr\|raw\|mold)&(read\|pm))` |

## Katalog bilan moslash

`src/core/authz_catalog.rs:40–363` bo‘yicha satr raqami va mahalliy to‘plamlarga kirish soni. Ushbu identifikatorlar API ga o‘zining to‘liq satri bilan chiqadi.

| ID | Belgi | ERP kodi | Amal | Endpoint | Satr |
| --- | --- | --- | --- | --- | --- |
| CAP-01 | waste | `waste.receive` | 619 | 429 | 42 |
| CAP-02 | metal | `metalayzer.access` | 619 | 429 | 48 |
| CAP-03 | rez | `rezka.master.access` | 619 | 429 | 54 |
| CAP-04 | br | `brigader.access` | 619 | 429 | 60 |
| CAP-05 | sales | `sales.access` | 116 | 84 | 66 |
| CAP-06 | read | `production.map.read` | 151 | 96 | 72 |
| CAP-07 | new | `production.order.create` | 19 | 18 | 78 |
| CAP-08 | edit | `production.order.edit` | 23 | 22 | 84 |
| CAP-09 | mapedit | `production.map.edit` | 6 | 5 | 90 |
| CAP-10 | split | `raw_material.split` | 619 | 429 | 96 |
| CAP-11 | prep | `preparation.access` | 619 | 429 | 102 |
| CAP-12 | adm | `admin.access` | 367 | 245 | 108 |
| CAP-13 | rr | `role.capability.read` | 21 | 11 | 114 |
| CAP-14 | rw | `role.capability.manage` | 8 | 3 | 120 |
| CAP-15 | sr | `admin.settings.read` | 6 | 4 | 126 |
| CAP-16 | sw | `admin.settings.manage` | 1 | 1 | 132 |
| CAP-17 | wh | `werka.access` | 11 | 8 | 138 |
| CAP-18 | sup | `supplier.access` | 0 | 0 | 144 |
| CAP-19 | cust | `customer.access` | 0 | 0 | 150 |
| CAP-20 | paint | `boyoqchi.access` | 619 | 429 | 156 |
| CAP-21 | sendpaint | `returned_paint.request.create` | 3 | 3 | 162 |
| CAP-22 | getpaint | `returned_paint.request.read` | 3 | 3 | 168 |
| CAP-23 | push | `push.token.manage` | 0 | 0 | 174 |
| CAP-24 | avatar | `supplier.avatar.manage` | 0 | 0 | 185 |
| CAP-25 | cat | `catalog.item.read` | 81 | 47 | 191 |
| CAP-26 | create | `catalog.item.create` | 12 | 9 | 197 |
| CAP-27 | cg | `catalog.item_group.read` | 30 | 25 | 208 |
| CAP-28 | cgw | `catalog.item_group.manage` | 4 | 4 | 214 |
| CAP-29 | bulk | `catalog.item.bulk_move` | 7 | 7 | 220 |
| CAP-30 | pr | `party.supplier.read` | 9 | 6 | 226 |
| CAP-31 | pw | `party.supplier.manage` | 7 | 7 | 232 |
| CAP-32 | pi | `party.supplier.item.assign` | 0 | 0 | 238 |
| CAP-33 | pc | `party.supplier.code.manage` | 0 | 0 | 244 |
| CAP-34 | cr | `party.customer.read` | 24 | 17 | 250 |
| CAP-35 | cw | `party.customer.manage` | 8 | 8 | 256 |
| CAP-36 | ci | `party.customer.item.assign` | 0 | 0 | 262 |
| CAP-37 | cc | `party.customer.code.manage` | 2 | 2 | 268 |
| CAP-38 | act | `admin.activity.read` | 0 | 0 | 274 |
| CAP-39 | wc | `werka.code.manage` | 7 | 7 | 280 |
| CAP-40 | pm | `production.map.manage` | 242 | 149 | 286 |
| CAP-41 | fl | `factory.location.manage` | 5 | 5 | 292 |
| CAP-42 | inv | `inventory.movement.manage` | 44 | 32 | 298 |
| CAP-43 | pack | `material.paddon.pack` | 2 | 2 | 304 |
| CAP-44 | qr | `apparatus.queue.read` | 190 | 111 | 310 |
| CAP-45 | qm | `apparatus.queue.manage` | 134 | 84 | 316 |
| CAP-46 | scale | `gscale.catalog.read` | 55 | 44 | 322 |
| CAP-47 | print | `gscale.print` | 20 | 19 | 328 |
| CAP-48 | rps | `rps.batch.manage` | 15 | 15 | 334 |
| CAP-49 | rs | `rezka.split.manage` | 7 | 6 | 340 |
| CAP-50 | mold | `qolip.manage` | 619 | 429 | 346 |
| CAP-51 | rule | `raw_material.rule.manage` | 6 | 6 | 352 |
| CAP-52 | raw | `raw_material.assign` | 164 | 91 | 358 |

44 ta kod kamida bitta lokal formulaga kiradi. Qolgan 8 tasi `supplier.access`, `customer.access`, `push.token.manage`, `supplier.avatar.manage`, `party.supplier.item.assign`, `party.supplier.code.manage`, `party.customer.item.assign`, `admin.activity.read`. Bular katalog, home, parser va yakka kodli [nazorat](../decision-tables/global-controls.csv) uchun saqlandi. Home tanlovi nomlangan route filtriga qo‘shilmadi.

## Nom va mantiq farqi

- `src/core/authz/queries.rs:21–26,90–111` va `src/core/authz/normalize.rs:12–53` yozishda satrni trim qiladi, noma’lum kod va bo‘sh paketni qaytaradi. `lib/src/features/shared/models/app_models_declarations_part_06.dart:80–91` satrni aynan izlaydi.
- ERP katalogidagi 52 koddan 51 tasi V2 `lib/src` ichida literal sifatida uchradi. `returned_paint.request.create` uchun aniq literal topilmadi. Bu qatorga qarab yolg‘iz o‘zi nomuvofiqlik qo‘yilmadi. Route ro‘yxatidagi kodlarning barchasi ERP katalogida. `admin.raw_material.assign` kabi tarjima kalitlari (`lib/src/core/localization/admin_localization_adminTranslations_resplit_collection_05.dart:173`) grant sifatida sanalmadi.
- `lib/src/core/api/preparation/mobile_api_material_paddons.dart:10` va `lib/src/features/preparation/presentation/preparation_production_screen.dart:650–670` amal va rejimga qarab alohida kod tanlaydi. Nomlar katalogdagi kodlarga mos bo‘lsa ham o‘qish va yozish bir xil natijaga olib kelmasligi mumkin. [PM-019](../inconsistencies/README.md#pm-019), [PM-028](../inconsistencies/README.md#pm-028) va [PM-052](../inconsistencies/README.md#pm-052) turli identifikator bilan tekshiriladigan yo‘llarni ko‘rsatadi. Dinamik har bir satr qiymati bo‘yicha umumiy kafolat berilmaydi.
