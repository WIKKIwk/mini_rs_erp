# Paddon, ombor va split

[Izoh va batafsil ketma-ketlik](README.md) · [SQL](../operations/operation-sql.csv) · [Bosqichlar](../failure-matrix.csv)

## PALLET-ACTIVE

**Faol Rezka paddonini tanlash** · `OP-PALLET-ACTIVE-001` · `TX-PALLET-ACTIVE-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/paddons/active → production_map_active_paddon
  ↓ Ko‘rinadigan paddon va apparat
  ↓ Faol scope, paddon holati. Successorda yangi paddon, oldingi aloqa va faol tanlov
  ↓ 1
  1 [UNIT-514C8F3E4] BEGIN → save → COMMIT | Err → rollback
  ↓ Natija va joriy paddonni so‘rash. Successor summary commitdan keyin
  ↳ Active apparat, actor va managementni o‘qi
```

`E:src/db/postgres_production_map/paddon/active.rs:61-105`

## PALLET-PRINT

**Yorliqni tasdiqlash va tarkibni qulflash** · `OP-PALLET-PRINT-001` · `TX-PALLET-PRINT-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/qr/confirm → production_map_paddon_print_confirm
  ↓ Chop identifikatori yoki ochish vakolati
  ↓ Paddon qulfi va tasdiq yoki ochishga tegishli shartlar
  ↓ 1
  1 [UNIT-AD422C25E] BEGIN → confirm → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Chop fizik holati DBdan alohida. Paddon qayta o‘qiladi
  ↳ Lock, yorliq va aktiv tanlovni tekshir
```

`E:src/db/postgres_production_map/paddon/print_lock.rs:77-118`

`FAULT-PALLET-LOCK-001`

## PALLET-NEXT

**Keyingi faol paddon yaratish** · `OP-PALLET-NEXT-001` · `TX-PALLET-NEXT-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/active/next → production_map_paddon_next
  ↓ Ko‘rinadigan paddon va apparat
  ↓ Faol scope, paddon holati. Successorda yangi paddon, oldingi aloqa va faol tanlov
  ↓ 1
  1 [UNIT-AA37F33C2] BEGIN → successor → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Natija va joriy paddonni so‘rash. Successor summary commitdan keyin
  ↳ Oldingi kod, successor va joriy tanlovni ko‘r
```

`E:src/db/postgres_production_map/paddon/print_lock.rs:120-180`

## PALLET-RULE

**Paddon harakat qoidasini sozlash** · `OP-PALLET-RULE-001` · `TX-PALLET-RULE-001` · STMT

```text
PUT /v1/mobile/admin/production-maps/paddons/management-settings → production_map_paddon_management_settings
  ↓ Kiritilgan sozlama va vakolat
  ↓ Qolipda siyosat va engine hodisasi birga. Yorliq va paddon maydonlari COALESCE bilan bitta UPDATE
  ↓ 1
  1 [UNIT-2970B373D] update → bitta SQL [implicit commit | abort]
  ↓ Oldingi amallar yangi siyosatni qaytadan ko‘rmasligi mumkin
  ↳ Active apparat, actor va managementni o‘qi
```

`E:src/db/postgres_production_map/paddon/management.rs:26-39`

## PALLET-UNLOCK

**Paddonni ochish** · `OP-PALLET-UNLOCK-001` · `TX-PALLET-UNLOCK-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/unlock → production_map_paddon_unlock
  ↓ Chop identifikatori yoki ochish vakolati
  ↓ Paddon qulfi va tasdiq yoki ochishga tegishli shartlar
  ↓ 1
  1 [UNIT-ACD8A1136] BEGIN → unlock → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Chop fizik holati DBdan alohida. Paddon qayta o‘qiladi
  ↳ Lock, receipt va successorni qayta o‘qi
```

`E:src/db/postgres_production_map/paddon/print_lock.rs:37-75`

## PALLET-MOVE

**WIPni paddonlar orasida o‘tkazish** · `OP-PALLET-MOVE-001` · `TX-PALLET-MOVE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/items/transfer → production_map_paddon_items_transfer
  ↓ Ko‘rinish, QR yoki partiyalar ro‘yxati
  ↓ Paddon va WIP satrlari. Ko‘chirishda ikkala tomon, batchda barcha elementlar bir TX
  ↓ 1
  1 [UNIT-8ADAABA9E] BEGIN → transfer → COMMIT | Err → rollback
  ↓ Add va remove da snapshot commitdan keyin. Qayta so‘rash
  ↳ Ikkala tarkibni qayta ol
```

`E:src/db/postgres_production_map/paddon/transfer.rs:15-123`

## PALLET

**Paddon yaratish** · `OP-PALLET-001` · `TX-PALLET-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/create → production_map_paddon_create
  ↓ Apparat va paddon vakolati
  ↓ Yaratishda kod ajratish. Delete da paddon va tarkib tekshiruvlari
  ↓ 1
  1 [UNIT-29374BA84] BEGIN → create_paddon → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Yaratishda commitdan keyin summary yuklanadi
  ↳ Apparat, actor va yaqinda yaratilgan bo‘sh paddonlarni tekshir
```

`E:src/db/postgres_production_map/paddon/helpers.rs:237-245`

`FAULT-PALLET-ACK-001`

## PALLET-DELETE

**Paddonni o‘chirish** · `OP-PALLET-DELETE-001` · `TX-PALLET-DELETE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/delete → production_map_paddon_delete
  ↓ Apparat va paddon vakolati
  ↓ Yaratishda kod ajratish. Delete da paddon va tarkib tekshiruvlari
  ↓ 1
  1 [UNIT-051B1C284] BEGIN → delete_paddon → COMMIT | Err → rollback
  ↓ Yaratishda commitdan keyin summary yuklanadi
  ↳ Tarkib va paddon mavjudligini o‘qi
```

`E:src/db/postgres_production_map/paddon/delete.rs:5-54`

## PALLET-ADD

**Paddonga QR bilan WIP qo‘shish** · `OP-PALLET-ADD-001` · `TX-PALLET-ADD-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/items/add → production_map_paddon_item_add
  ↓ Ko‘rinish, QR yoki partiyalar ro‘yxati
  ↓ Paddon va WIP satrlari. Ko‘chirishda ikkala tomon, batchda barcha elementlar bir TX
  ↓ 1
  1 [UNIT-D5359020C] BEGIN → add_paddon_items_with_scope → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Add va remove da snapshot commitdan keyin. Qayta so‘rash
  ↳ Joriy active membershipni barcha IDlar uchun solishtir
```

`E:src/db/postgres_production_map/paddon/helpers.rs:350-447`

## PALLET-ADD-BATCH

**Paddonga guruhlab qo‘shish** · `OP-PALLET-ADD-BATCH-001` · `TX-PALLET-ADD-BATCH-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/items/add-batch → production_map_paddon_items_add
  ↓ Ko‘rinish, QR yoki partiyalar ro‘yxati
  ↓ Paddon va WIP satrlari. Ko‘chirishda ikkala tomon, batchda barcha elementlar bir TX
  ↓ 1
  1 [UNIT-D5359020C] BEGIN → add_paddon_items_with_scope → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Add va remove da snapshot commitdan keyin. Qayta so‘rash
  ↳ Joriy active membershipni barcha IDlar uchun solishtir
```

`E:src/db/postgres_production_map/paddon/helpers.rs:350-447`

## PALLET-REMOVE

**Paddondan WIP olish** · `OP-PALLET-REMOVE-001` · `TX-PALLET-REMOVE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/items/remove → production_map_paddon_item_remove
  ↓ Ko‘rinish, QR yoki partiyalar ro‘yxati
  ↓ Paddon va WIP satrlari. Ko‘chirishda ikkala tomon, batchda barcha elementlar bir TX
  ↓ 1
  1 [UNIT-3DEF52E63] BEGIN → remove_paddon_items → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Add va remove da snapshot commitdan keyin. Qayta so‘rash
  ↳ Membership ID va removed_atni tekshir
```

`E:src/db/postgres_production_map/paddon/helpers_parts/remove_paddon_items.rs:1-58`

## PALLET-REMOVE-BATCH

**Paddondan guruhlab olish** · `OP-PALLET-REMOVE-BATCH-001` · `TX-PALLET-REMOVE-BATCH-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/paddons/items/remove-batch → production_map_paddon_items_remove
  ↓ Ko‘rinish, QR yoki partiyalar ro‘yxati
  ↓ Paddon va WIP satrlari. Ko‘chirishda ikkala tomon, batchda barcha elementlar bir TX
  ↓ 1
  1 [UNIT-3DEF52E63] BEGIN → remove_paddon_items → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Add va remove da snapshot commitdan keyin. Qayta so‘rash
  ↳ Membership ID va removed_atni tekshir
```

`E:src/db/postgres_production_map/paddon/helpers_parts/remove_paddon_items.rs:1-58`

## GOODS

**Tayyor mahsulotni QR orqali qabul qilish** · `OP-GOODS-001` · `TX-GOODS-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/finished-goods/receive → production_map_finished_goods_receive
  ↓ QR, apparat, ruxsatli manzil va preview
  ↓ Partiya yoki paddon, kirim holati, tayyor mahsulot, harakat va tegishli satrlar
  ↓ 1
  1 [UNIT-7FAB88725] BEGIN → receive_finished_goods_batch → COMMIT | Err → rollback
  ↓ Ombor xabari. QR, paddon va qoldiqdan qayta o‘qish
  ↳ Stock va QR egasi, warehouse va lifecycle ni qayta ol
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:120-134`

## METAL

**Metallash jarayonini yakunlash** · `OP-METAL-001` · `TX-METAL-001` · ONE_TX

```text
POST /v1/mobile/metalayzer/complete → complete
  ↓ Barcode va ombor vakolati
  ↓ Qoldiqni qulflab metallash belgisini o‘zgartirish
  ↓ 1
  1 [UNIT-AEC4A465C] BEGIN → mark_raw_material_metalayzer → COMMIT | Err → rollback
  ↓ Shtrixni qayta o‘qish
  ↳ Flag va warehouse ni tekshir
```

`E:src/db/postgres_gscale_receipt_store.rs:232-266`

## SPLIT

**Xomashyo rulonini bo‘lish** · `OP-SPLIT-001` · `TX-SPLIT-001` · ONE_TX

```text
POST /v1/mobile/raw-material-split/split → split
  ↓ Skan, vazifa, eski source tasviri va request_id
  ↓ Asl rulon, revision, rol va yo‘l. Split chiqimlari hamda harakat yoki muammoni qayd qilish
  ↓ 1
  1 [UNIT-5725ED93A] BEGIN → split → COMMIT | Err → rollback
  ↓ Jurnal yangilanishi, chop R233 orqali alohida. Saqlangan split natijasini izlash
  ↳ Bir xil ID bilan natijani ol, parent va barcha child/waste ni solishtir
```

`E:src/db/postgres_raw_material_split.rs:278-599`

`FAULT-SPLIT-END-001`

## SPLIT-ISSUE

**Bo‘lishdagi muammoni yozish** · `OP-SPLIT-ISSUE-001` · `TX-SPLIT-ISSUE-001` · ONE_TX

```text
POST /v1/mobile/raw-material-split/issues → report_issue
  ↓ Skan, vazifa, eski source tasviri va request_id
  ↓ Asl rulon, revision, rol va yo‘l. Split chiqimlari hamda harakat yoki muammoni qayd qilish
  ↓ 1
  1 [UNIT-27EF0020E] BEGIN → report_issue → COMMIT | Err → rollback
  ↓ Jurnal yangilanishi, chop R233 orqali alohida. Saqlangan split natijasini izlash
  ↳ Issue ID va source statusni ko‘r
```

`E:src/db/postgres_raw_material_split.rs:601-679`

## RAW-PALLET

**Xomashyo paddonini qabul qilish** · `OP-RAW-PALLET-001` · `TX-RAW-PALLET-001` · ONE_TX

```text
POST /v1/mobile/raw-material-paddons → receive_raw_material_paddon
  ↓ Rulon, material, ombor va paddon tanlovi
  ↓ So‘rov va tarkib. Biriktirishda paddon, jismoniy joy, qoldiq va zarur harakatlar
  ↓ 1
  1 [UNIT-9B471300A] BEGIN → receive_raw_material_paddon → COMMIT | Err → rollback
  ↓ Paddon, yorliq va omborni qayta o‘qish
  ↳ Owner, paddon_code va warehouse ni tekshir
```

`E:src/db/postgres_preparation/paddons.rs:214-346`

## RAW-ATTACH

**Inventar rulonlarini paddonga bog‘lash** · `OP-RAW-ATTACH-001` · `TX-RAW-ATTACH-001` · ONE_TX

```text
POST /v1/mobile/raw-material-paddons/roll-attach → attach_inventory_rolls
  ↓ Rulon, material, ombor va paddon tanlovi
  ↓ So‘rov va tarkib. Biriktirishda paddon, jismoniy joy, qoldiq va zarur harakatlar
  ↓ 1
  1 [UNIT-704379C94] BEGIN → attach_inventory_rolls → COMMIT | Err → rollback
  ↓ Paddon, yorliq va omborni qayta o‘qish
  ↳ Paddon, barcode va receipt_name ni solishtir
```

`E:src/db/postgres_preparation/paddons/inventory_attachments.rs:88-151`

## STOCK-NOTES

**Inventar ruloni izohini yozish** · `OP-STOCK-NOTES-001` · `TX-STOCK-NOTES-001` · ONE_TX

```text
PATCH /v1/mobile/raw-material-paddons/roll-notes → save_inventory_roll_notes
  ↓ Buyurtma, partiya yoki rulon, actor va izoh
  ↓ Izoh egasi va maqsadiga qarab yozuv. Output va inventory umumiy notes store ishlatadi
  ↓ 1
  1 [UNIT-F1AD847CB] BEGIN → update_inventory_roll_notes → COMMIT | Err → rollback
  ↓ Inventory invalidation. Jurnal nusxasini yangilash
  ↳ Har target bo‘yicha revision, matn va auditoriyani o‘qi
```

`E:src/db/postgres_preparation/output_notes.rs:119-222`

## RAW-ISSUE

**Xomashyo paddonini chiqarish va kerak bo‘lsa ko‘chirish** · `OP-RAW-ISSUE-001` · `TX-RAW-ISSUE-001` · ONE_TX

```text
POST /v1/mobile/raw-material-paddons/issues → issue_raw_material_paddon
  ↓ Chiqim turi yoki avvalgi chop holati
  ↓ R241 da paddon va stock, kerakli transfer yoki joy. R242 yorliq qaydi mustaqil
  ↓ 1
  1 [UNIT-97E1B4D6C] BEGIN → issue_raw_material_paddon → COMMIT | Err → rollback
  ↓ Qurilma holati DBdan mustaqil. Chiqim va chop jurnalini solishtirish
  ↳ Issue, qoldiq va QRni solishtir
```

`E:src/db/postgres_preparation/paddons/issues.rs:109-352`

## RAW-PRINT

**Paddon yorlig‘i holatini qayd qilish** · `OP-RAW-PRINT-001` · `TX-RAW-PRINT-001` · ONE_TX

```text
POST /v1/mobile/raw-material-paddons/issues/print → track_paddon_print
  ↓ Chiqim turi yoki avvalgi chop holati
  ↓ R241 da paddon va stock, kerakli transfer yoki joy. R242 yorliq qaydi mustaqil
  ↓ 1
  1 [UNIT-46BB146E5] BEGIN → track_paddon_print → COMMIT | Err → rollback
  ↓ Qurilma holati DBdan mustaqil. Chiqim va chop jurnalini solishtirish
  ↳ Printed va oxirgi attemptni tekshir, qog‘ozni alohida tasdiqla
```

`E:src/db/postgres_preparation/paddons/printing.rs:22-83`

## WIP-RECEIVE

**Ombordagi WIP kirimini tasdiqlash** · `OP-WIP-RECEIVE-001` · `TX-WIP-RECEIVE-001` · ONE_TX

```text
POST /v1/mobile/werka/wip/receive → werka_wip_receive
  ↓ QR, apparat, ruxsatli manzil va preview
  ↓ Partiya yoki paddon, kirim holati, tayyor mahsulot, harakat va tegishli satrlar
  ↓ 1
  1 [UNIT-FD97E14D3] BEGIN → commit → COMMIT | Err → rollback
  ↓ Ombor xabari. QR, paddon va qoldiqdan qayta o‘qish
  ↳ Stock va QR egasi, warehouse va lifecycle ni qayta ol
```

`E:src/db/postgres_production_map/warehouse_wip.rs:87-131`

## PALLET-RECEIVE

**Tayyor paddonni omborga olish** · `OP-PALLET-RECEIVE-001` · `TX-PALLET-RECEIVE-001` · ONE_TX

```text
POST /v1/mobile/werka/paddons/receive → werka_paddon_receive
  ↓ QR, apparat, ruxsatli manzil va preview
  ↓ Partiya yoki paddon, kirim holati, tayyor mahsulot, harakat va tegishli satrlar
  ↓ 1
  1 [UNIT-E1D30C3E0] BEGIN → commit → COMMIT | Err → rollback
  ↓ Ombor xabari. QR, paddon va qoldiqdan qayta o‘qish
  ↳ Receipt itemlar va warehouse stockni qayta yukla
```

`E:src/db/postgres_production_map/paddon/receipts.rs:49-131`
