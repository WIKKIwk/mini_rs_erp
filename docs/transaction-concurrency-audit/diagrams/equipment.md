# Qolip, joy va katalog

[Izoh va batafsil ketma-ketlik](README.md) · [SQL](../operations/operation-sql.csv) · [Bosqichlar](../failure-matrix.csv)

## COMBO

**Birgalikdagi mahsulot kartasi uchun kombinatsiya** · `OP-COMBO-001` · `TX-COMBO-001` · ONE_TX

```text
POST /v1/mobile/admin/combos → combos
  ↓ Mahsulotlar va mijoz muvofiqligi
  ↓ Katalog siyosati qulfi, kombinatsiya, tarkib va revision birga
  ↓ 1
  1 [UNIT-DB9F0EB74] BEGIN → save → COMMIT | Err → rollback
  ↓ Kombinatsiya va karta mosligini qayta olish
  ↳ Combo ID, revision va SKUni o‘qi
```

`E:src/db/postgres_combo.rs:26-134`

## MOLD-BLOCK

**Qolip bloki yaratish** · `OP-MOLD-BLOCK-001` · `TX-MOLD-BLOCK-001` · STMT

```text
POST /v1/mobile/qolip/blocks → blocks
  ↓ Ombor, ish joyi va vakolat
  ↓ Bitta ombor yoki assignment yozuvi. Rename va delete da bog‘liq tarkib ham shu TXda
  ↓ 1
  1 [UNIT-508C9DDF1] put_warehouse → bitta SQL [implicit commit | abort]
  ↓ Ombor va vakolatni qayta o‘qish
  ↳ Nom, guruh, waste turi va parentni qayta ol
```

`E:src/db/postgres_warehouse_impl_parts/part_01.rs:62-109`

## MOLD-RENAME

**Qolip blokini qayta nomlash** · `OP-MOLD-RENAME-001` · `TX-MOLD-RENAME-001` · ONE_TX

```text
PUT /v1/mobile/qolip/blocks → blocks
  ↓ Ombor, ish joyi va vakolat
  ↓ Bitta ombor yoki assignment yozuvi. Rename va delete da bog‘liq tarkib ham shu TXda
  ↓ 1
  1 [UNIT-4EE14F7FB] BEGIN → rename_block → COMMIT | Err → rollback
  ↓ Ombor va vakolatni qayta o‘qish
  ↳ Ombor, QR va locationni yangi nom bilan tekshir
```

`E:src/db/postgres_qolip/catalog_parts/part_01.rs:88-231`

## MOLD-BLOCK-DROP

**Bo‘sh qolip blokini olib tashlash** · `OP-MOLD-BLOCK-DROP-001` · `TX-MOLD-BLOCK-DROP-001` · ONE_TX

```text
DELETE /v1/mobile/qolip/blocks → blocks
  ↓ Ombor, ish joyi va vakolat
  ↓ Bitta ombor yoki assignment yozuvi. Rename va delete da bog‘liq tarkib ham shu TXda
  ↓ 1
  1 [UNIT-BD8BE2497] BEGIN → delete_warehouse → COMMIT | Err → rollback
  ↓ Ombor va vakolatni qayta o‘qish
  ↳ Nomdan tashqari IDni, stock va assignmentni solishtir
```

`E:src/db/postgres_warehouse_impl_parts/part_02.rs:111-217`

## MOLD-INFO

**Qolip mahsuloti ma’lumoti** · `OP-MOLD-INFO-001` · `TX-MOLD-INFO-001` · STMT

```text
PUT /v1/mobile/qolip/products/information → save_product_information
  ↓ Mahsulot yoki paddon va revision
  ↓ Ilova va matn bir DML, yangi yozuvda DO NOTHING, tahrirda revision CAS
  ↓ 1
  1 [UNIT-64EADA3B0] save → bitta SQL [implicit commit | abort]
  ↓ Joriy ma’lumotni qayta o‘qish
  ↳ Tegishli kartochka, revision va attachmentni qayta ol
```

`E:src/db/postgres_qolip/product_information.rs:99-155`

## MOLD-SPEC

**Qolip va mahsulot aloqasini saqlash** · `OP-MOLD-SPEC-001` · `TX-MOLD-SPEC-001` · ONE_TX

```text
POST /v1/mobile/qolip/product-specs → product_specs
  ↓ Mulk, mahsulot, qolip kodlari va tanlov
  ↓ Composition lock, zarur qolip satrlari, bog‘lamlar va tegishli audit bir TXda
  ↓ 1
  1 [UNIT-1FE44E589] BEGIN → save_product_spec → COMMIT | Err → rollback
  ↓ Katalog va foydalanish imkoniyatini qayta olish
  ↳ Kodi bo‘yicha barcha a’zolar va first_codeni tekshir
```

`E:src/db/postgres_qolip/catalog_parts/load_product_spec_by_qolip_code_inner.rs:115-124`

## MOLD-DELETE

**Mahsulot qoliplarini olib tashlash** · `OP-MOLD-DELETE-001` · `TX-MOLD-DELETE-001` · ONE_TX

```text
DELETE /v1/mobile/qolip/product-specs → product_specs
  ↓ Mulk, mahsulot, qolip kodlari va tanlov
  ↓ Composition lock, zarur qolip satrlari, bog‘lamlar va tegishli audit bir TXda
  ↓ 1
  1 [UNIT-A5FF175E9] BEGIN → delete_product_specs → COMMIT | Err → rollback
  ↓ Katalog va foydalanish imkoniyatini qayta olish
  ↳ deleted_count va kodlar bo‘yicha catalog deltani tekshir
```

`E:src/db/postgres_qolip/catalog_parts/part_03.rs:223-229`

## MOLD-SHARE

**Umumiy qolip to‘plamini qayta ishlatish** · `OP-MOLD-SHARE-001` · `TX-MOLD-SHARE-001` · ONE_TX

```text
POST /v1/mobile/qolip/shared-sets → shared_sets
  ↓ Mulk, mahsulot, qolip kodlari va tanlov
  ↓ Composition lock, zarur qolip satrlari, bog‘lamlar va tegishli audit bir TXda
  ↓ 1
  1 [UNIT-87B384435] BEGIN → reuse → COMMIT | Err → rollback
  ↓ Katalog va foydalanish imkoniyatini qayta olish
  ↳ Fingerprint va override ro‘yxatini o‘qi
```

`E:src/db/postgres_qolip/shared_sets.rs:97-165`

## MOLD-PALLET-INFO

**Qolip paddoni ma’lumoti** · `OP-MOLD-PALLET-INFO-001` · `TX-MOLD-PALLET-INFO-001` · STMT

```text
PUT /v1/mobile/qolip/paddons/information → save_paddon_information
  ↓ Mahsulot yoki paddon va revision
  ↓ Ilova va matn bir DML, yangi yozuvda DO NOTHING, tahrirda revision CAS
  ↓ 1
  1 [UNIT-64EADA3B0] save → bitta SQL [implicit commit | abort]
  ↓ Joriy ma’lumotni qayta o‘qish
  ↳ Tegishli kartochka, revision va attachmentni qayta ol
```

`E:src/db/postgres_qolip/product_information.rs:99-155`

## MOLD-ARCHIVE-INFO

**Arxiv paddoni ma’lumoti** · `OP-MOLD-ARCHIVE-INFO-001` · `TX-MOLD-ARCHIVE-INFO-001` · STMT

```text
PUT /v1/mobile/qolip/archive/paddons/information → save_archive_paddon_information
  ↓ Mahsulot yoki paddon va revision
  ↓ Ilova va matn bir DML, yangi yozuvda DO NOTHING, tahrirda revision CAS
  ↓ 1
  1 [UNIT-64EADA3B0] save → bitta SQL [implicit commit | abort]
  ↓ Joriy ma’lumotni qayta o‘qish
  ↳ Tegishli kartochka, revision va attachmentni qayta ol
```

`E:src/db/postgres_qolip/product_information.rs:99-155`

## MOLD-PALLET

**Qolip paddoni holati yoki tarkibini o‘zgartirish** · `OP-MOLD-PALLET-001` · `TX-MOLD-PALLET-001` · ONE_TX

```text
POST /v1/mobile/qolip/paddons/action → paddon_action
  ↓ Qolip, paddon yoki qayta ishlash buyrug‘i
  ↓ Replay, tarkib va jismoniy holat tekshirilib, harakat va so‘rov qaydi saqlanadi
  ↓ 1
  1 [UNIT-30FB84731] BEGIN → action → COMMIT | Err → rollback
  ↓ Katalog va foydalanish cheklovlarini qayta so‘rash
  ↳ Saqlash receipt va joriy joy holatini solishtir
```

`E:src/db/postgres_qolip/paddons/actions.rs:42-74`

## MOLD-ARCHIVE

**Qolip arxivi amali** · `OP-MOLD-ARCHIVE-001` · `TX-MOLD-ARCHIVE-001` · ONE_TX

```text
POST /v1/mobile/qolip/archive/action → archive_action
  ↓ Qolip, paddon yoki qayta ishlash buyrug‘i
  ↓ Replay, tarkib va jismoniy holat tekshirilib, harakat va so‘rov qaydi saqlanadi
  ↓ 1
  1 [UNIT-30FB84731] BEGIN → action → COMMIT | Err → rollback
  ↓ Katalog va foydalanish cheklovlarini qayta so‘rash
  ↳ Saqlash receipt va joriy joy holatini solishtir
```

`E:src/db/postgres_qolip/paddons/actions.rs:42-74`

## MOLD-REWORK

**Qolipni qayta ishlashga yuborish** · `OP-MOLD-REWORK-001` · `TX-MOLD-REWORK-001` · ONE_TX

```text
POST /v1/mobile/qolip/reworks/send → send_reworks
  ↓ Qolip, paddon yoki qayta ishlash buyrug‘i
  ↓ Replay, tarkib va jismoniy holat tekshirilib, harakat va so‘rov qaydi saqlanadi
  ↓ 1
  1 [UNIT-D81AE59E5] BEGIN → send → COMMIT | Err → rollback
  ↓ Katalog va foydalanish cheklovlarini qayta so‘rash
  ↳ Rework ID, kod, status va asl receiptni o‘qi
```

`E:src/db/postgres_qolip/reworks.rs:172-242`

## MOLD-RESTORE

**Qayta ishlashdan qabul qilish** · `OP-MOLD-RESTORE-001` · `TX-MOLD-RESTORE-001` · ONE_TX

```text
POST /v1/mobile/qolip/reworks/return → return_reworks
  ↓ Qolip, paddon yoki qayta ishlash buyrug‘i
  ↓ Replay, tarkib va jismoniy holat tekshirilib, harakat va so‘rov qaydi saqlanadi
  ↓ 1
  1 [UNIT-B7FC10DF5] BEGIN → receive → COMMIT | Err → rollback
  ↓ Katalog va foydalanish cheklovlarini qayta so‘rash
  ↳ Rework ID, kod, status va asl receiptni o‘qi
```

`E:src/db/postgres_qolip/reworks.rs:244-314`

## MOLD-SET

**Qoliplar to‘plamini o‘zgartirish** · `OP-MOLD-SET-001` · `TX-MOLD-SET-001` · ONE_TX

```text
POST /v1/mobile/qolip/sets → sets
  ↓ Mulk, mahsulot, qolip kodlari va tanlov
  ↓ Composition lock, zarur qolip satrlari, bog‘lamlar va tegishli audit bir TXda
  ↓ 1
  1 [UNIT-03B618AC5] BEGIN → edit_set → COMMIT | Err → rollback
  ↓ Katalog va foydalanish imkoniyatini qayta olish
  ↳ Set tarkibi va mahsulotlarni yana o‘qi
```

`E:src/db/postgres_qolip/management.rs:261-331`

## MOLD-CREATE

**Qolip to‘plami yaratish** · `OP-MOLD-CREATE-001` · `TX-MOLD-CREATE-001` · ONE_TX

```text
POST /v1/mobile/qolip/sets/create → create_set
  ↓ Mulk, mahsulot, qolip kodlari va tanlov
  ↓ Composition lock, zarur qolip satrlari, bog‘lamlar va tegishli audit bir TXda
  ↓ 1
  1 [UNIT-83ABF1EEA] BEGIN → create_set → COMMIT | Err → rollback
  ↓ Katalog va foydalanish imkoniyatini qayta olish
  ↳ Set va barcha kodlar bo‘yicha qidir
```

`E:src/db/postgres_qolip/management.rs:223-259`

## MOLD-SET-NAME

**To‘plam nomini yangilash** · `OP-MOLD-SET-NAME-001` · `TX-MOLD-SET-NAME-001` · ONE_TX

```text
POST /v1/mobile/qolip/sets/rename → rename_set
  ↓ To‘plam va nom
  ↓ Nomlash uchun advisory qulf, saqlash va audit
  ↓ 1
  1 [UNIT-D8EABFECD] BEGIN → rename_set → COMMIT | Err → rollback
  ↓ Yangi nomni katalogdan olish
  ↳ Nom va rename eventni birga o‘qi
```

`E:src/db/postgres_qolip/management.rs:113-151`

## MOLD-PRODUCT

**Mahsulot qoliplarini tahrirlash** · `OP-MOLD-PRODUCT-001` · `TX-MOLD-PRODUCT-001` · ONE_TX

```text
POST /v1/mobile/qolip/product-molds → product_molds
  ↓ Mulk, mahsulot, qolip kodlari va tanlov
  ↓ Composition lock, zarur qolip satrlari, bog‘lamlar va tegishli audit bir TXda
  ↓ 1
  1 [UNIT-51EFA8B53] BEGIN → edit_products → COMMIT | Err → rollback
  ↓ Katalog va foydalanish imkoniyatini qayta olish
  ↳ Mahsulotdagi faol a’zolar, istisno va tarixni ko‘r
```

`E:src/db/postgres_qolip/management.rs:333-422`

## MOLD-TRANSFER

**Mahsulot qoliplarini o‘tkazish** · `OP-MOLD-TRANSFER-001` · `TX-MOLD-TRANSFER-001` · ONE_TX

```text
POST /v1/mobile/qolip/product-transfer → product_transfer
  ↓ Mulk, mahsulot, qolip kodlari va tanlov
  ↓ Composition lock, zarur qolip satrlari, bog‘lamlar va tegishli audit bir TXda
  ↓ 1
  1 [UNIT-09CEAA17C] BEGIN → transfer → COMMIT | Err → rollback
  ↓ Katalog va foydalanish imkoniyatini qayta olish
  ↳ Asl event va ikkala mahsulot tarkibini ko‘r
```

`E:src/db/postgres_qolip/product_transfer.rs:7-143`

## MOLD-BATCH

**Qolip xususiyatlarini guruhlab saqlash** · `OP-MOLD-BATCH-001` · `TX-MOLD-BATCH-001` · ONE_TX

```text
POST /v1/mobile/qolip/product-specs/batch → product_specs_batch
  ↓ Mulk, mahsulot, qolip kodlari va tanlov
  ↓ Composition lock, zarur qolip satrlari, bog‘lamlar va tegishli audit bir TXda
  ↓ 1
  1 [UNIT-745C245C1] BEGIN → save_product_specs → COMMIT | Err → rollback
  ↓ Katalog va foydalanish imkoniyatini qayta olish
  ↳ Kodi bo‘yicha barcha a’zolar va first_codeni tekshir
```

`E:src/db/postgres_qolip/catalog_parts/load_product_spec_by_qolip_code_inner.rs:126-141`

## MOLD-LOCATION

**Qolip joyini yozish** · `OP-MOLD-LOCATION-001` · `TX-MOLD-LOCATION-001` · ONE_TX

```text
POST /v1/mobile/qolip/locations → locations
  ↓ Katak, blok va qolip doirasi
  ↓ Joylashtirish yoki ko‘chirishda location. QR da get-or-create
  ↓ 1
  1 [UNIT-7D711F988] BEGIN → save_location → COMMIT | Err → rollback
  ↓ Joriy manzil. R421 da QR yozilgach chop baribir uzilishi mumkin
  ↳ Kod bo‘yicha barcha joylar va ochiq checkoutni sanab solishtir
```

`E:src/db/postgres_qolip/locations.rs:33-121`

## MOLD-MOVE

**Qolipni joyidan ko‘chirish** · `OP-MOLD-MOVE-001` · `TX-MOLD-MOVE-001` · ONE_TX

```text
POST /v1/mobile/qolip/locations/move → location_move
  ↓ Katak, blok va qolip doirasi
  ↓ Joylashtirish yoki ko‘chirishda location. QR da get-or-create
  ↓ 1
  1 [UNIT-300DFF202] BEGIN → move_locations_to_cells → COMMIT | Err → rollback
  ↓ Joriy manzil. R421 da QR yozilgach chop baribir uzilishi mumkin
  ↳ Ikkala katakni sanab solishtir, batchning hamma qatorini yangila
```

`E:src/db/postgres_qolip/locations.rs:194-207`

## MOLD-MOVE-BATCH

**Qoliplarni guruhlab ko‘chirish** · `OP-MOLD-MOVE-BATCH-001` · `TX-MOLD-MOVE-BATCH-001` · ONE_TX

```text
POST /v1/mobile/qolip/locations/move-batch → location_move_batch
  ↓ Katak, blok va qolip doirasi
  ↓ Joylashtirish yoki ko‘chirishda location. QR da get-or-create
  ↓ 1
  1 [UNIT-300DFF202] BEGIN → move_locations_to_cells → COMMIT | Err → rollback
  ↓ Joriy manzil. R421 da QR yozilgach chop baribir uzilishi mumkin
  ↳ Ikkala katakni sanab solishtir, batchning hamma qatorini yangila
```

`E:src/db/postgres_qolip/locations.rs:194-207`

## MOLD-OUT

**Qolipni ishlab chiqarishga berish** · `OP-MOLD-OUT-001` · `TX-MOLD-OUT-001` · ONE_TX

```text
POST /v1/mobile/qolip/checkouts → checkouts
  ↓ Apparat yoki ustaxona, qolip va egasi
  ↓ Checkout yozuvi yoki qaytarishda joriy foydalanish, joy tiklash va hold bo‘shatish
  ↓ 1
  1 [UNIT-502A84AD0] BEGIN → save_checkout → COMMIT | Err → rollback
  ↓ Holatni checkout va sessiyadan qayta olish
  ↳ Worker, ochiq checkout va qolgan stockni o‘qi
```

`E:src/db/postgres_qolip/checkouts.rs:13-21`

## MOLD-IN

**Foydalanilgan qolipni qaytarish** · `OP-MOLD-IN-001` · `TX-MOLD-IN-001` · ONE_TX

```text
POST /v1/mobile/qolip/checkouts/return → checkout_return
  ↓ Apparat yoki ustaxona, qolip va egasi
  ↓ Checkout yozuvi yoki qaytarishda joriy foydalanish, joy tiklash va hold bo‘shatish
  ↓ 1
  1 [UNIT-D9C8612BE] BEGIN → return_checkout_once → COMMIT | Err → rollback
  ↓ Holatni checkout va sessiyadan qayta olish
  ↳ Checkout, session release va qaytgan katakni tekshir
```

`E:src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs:80-150`

## WAREHOUSE

**Ishlab chiqarishga umumiy omborni saqlash** · `OP-WAREHOUSE-001` · `TX-WAREHOUSE-001` · STMT

```text
POST /v1/mobile/admin/warehouses → warehouses
  ↓ Ombor, ish joyi va vakolat
  ↓ Bitta ombor yoki assignment yozuvi. Rename va delete da bog‘liq tarkib ham shu TXda
  ↓ 1
  1 [UNIT-508C9DDF1] put_warehouse → bitta SQL [implicit commit | abort]
  ↓ Ombor va vakolatni qayta o‘qish
  ↳ Nom, guruh, waste turi va parentni qayta ol
```

`E:src/db/postgres_warehouse_impl_parts/part_01.rs:62-109`

## WAREHOUSE-DROP

**Ishlab chiqarishga umumiy omborni o‘chirish** · `OP-WAREHOUSE-DROP-001` · `TX-WAREHOUSE-DROP-001` · ONE_TX

```text
DELETE /v1/mobile/admin/warehouses → warehouses
  ↓ Ombor, ish joyi va vakolat
  ↓ Bitta ombor yoki assignment yozuvi. Rename va delete da bog‘liq tarkib ham shu TXda
  ↓ 1
  1 [UNIT-BD8BE2497] BEGIN → delete_warehouse → COMMIT | Err → rollback
  ↓ Ombor va vakolatni qayta o‘qish
  ↳ Nomdan tashqari IDni, stock va assignmentni solishtir
```

`E:src/db/postgres_warehouse_impl_parts/part_02.rs:111-217`

## WAREHOUSE-ASSIGN

**Ishlab chiqarish ombori vakolatini berish** · `OP-WAREHOUSE-ASSIGN-001` · `TX-WAREHOUSE-ASSIGN-001` · STMT

```text
POST /v1/mobile/admin/warehouses/assignments → warehouse_assignments
  ↓ Ombor, ish joyi va vakolat
  ↓ Bitta ombor yoki assignment yozuvi. Rename va delete da bog‘liq tarkib ham shu TXda
  ↓ 1
  1 [UNIT-59070C7B1] put_warehouse_assignment → bitta SQL [implicit commit | abort]
  ↓ Ombor va vakolatni qayta o‘qish
  ↳ Aynan shu kind va principal bo‘yicha qayta o‘qi
```

`E:src/db/postgres_warehouse_impl_parts/part_02.rs:3-70`

## WAREHOUSE-REVOKE

**Ishlab chiqarish ombori vakolatini olish** · `OP-WAREHOUSE-REVOKE-001` · `TX-WAREHOUSE-REVOKE-001` · STMT

```text
DELETE /v1/mobile/admin/warehouses/assignments → warehouse_assignments
  ↓ Ombor, ish joyi va vakolat
  ↓ Bitta ombor yoki assignment yozuvi. Rename va delete da bog‘liq tarkib ham shu TXda
  ↓ 1
  1 [UNIT-C5F38B93C] delete_warehouse_assignment → bitta SQL [implicit commit | abort]
  ↓ Ombor va vakolatni qayta o‘qish
  ↳ Principal va tur bo‘yicha ro‘yxatni tekshir
```

`E:src/db/postgres_warehouse_impl_parts/part_02.rs:72-109`

## CALC-MATERIAL

**Hisob-kitob materiali va tovar mosligini yozish** · `OP-CALC-MATERIAL-001` · `TX-CALC-MATERIAL-001` · SPLIT_POSSIBLE

```text
PUT /v1/mobile/admin/calculate-materials → calculate_materials
  ↓ Material va nomlar, ketma-ketlik
  ↓ R120 avval tovar va guruhlarni moslaydi, keyin materialni saqlaydi. R121 o‘z TXida tartiblaydi
  ↓ [1..5 orasidan tegishli sync chaqiruvlari] → 6
  1 [UNIT-6F229968B] BEGIN → upsert_item_group → COMMIT | Err → rollback
  2 [UNIT-15914C250] BEGIN → insert_item_with_customer → COMMIT | Err → rollback
  3 [UNIT-542111883] BEGIN → update_item_identity → COMMIT | Err → rollback
  4 [UNIT-A90405CC0] BEGIN → update_item_groups_bulk_atomic → COMMIT | Err → rollback
  5 [UNIT-4F89B83D7] BEGIN → move_item_group_parent → COMMIT | Err → rollback
  6 [UNIT-46217B2AD] BEGIN → upsert → COMMIT | Err → rollback
  ↓ Tovar, guruh va hisob katalogini alohida tekshirish
  ↳ Group, item va calculation materialni uchalasi bo‘yicha tekshir
```

`E:src/db/postgres_admin_catalog/item_customer_writes.rs:204-265` · `E:src/db/postgres_admin_catalog/item_customer_writes.rs:25-136` · `E:src/db/postgres_admin_catalog/helpers.rs:121-178` · `E:src/db/postgres_admin_catalog/item_customer_writes.rs:138-202` · `E:src/db/postgres_admin_catalog_parts/part_02.rs:125-166` · `E:src/db/postgres_calculate_material.rs:81-109`

`FAULT-CATALOG-STEP-001`

## CALC-SEQUENCE

**Hisob-kitob materiallarini tartiblash** · `OP-CALC-SEQUENCE-001` · `TX-CALC-SEQUENCE-001` · ONE_TX

```text
PUT /v1/mobile/admin/calculate-materials/sequence → calculate_material_sequence
  ↓ Material va nomlar, ketma-ketlik
  ↓ R120 avval tovar va guruhlarni moslaydi, keyin materialni saqlaydi. R121 o‘z TXida tartiblaydi
  ↓ 1
  1 [UNIT-ECF29036D] BEGIN → reorder → COMMIT | Err → rollback
  ↓ Tovar, guruh va hisob katalogini alohida tekshirish
  ↳ Barcha ID va tartibni yangila
```

`E:src/db/postgres_calculate_material.rs:111-132`

## CALC-TEMPLATE

**Buyurtma ochishga xizmat qiluvchi hisob shabloni** · `OP-CALC-TEMPLATE-001` · `TX-CALC-TEMPLATE-001` · ONE_TX

```text
POST /v1/mobile/calculate/orders → calculate_orders_route
  ↓ Owner va shablon yoki rasm
  ↓ Shablon saqlash, o‘chirish va rasm uch mustaqil so‘rov
  ↓ 1
  1 [UNIT-2F7A8C6FE] BEGIN → upsert → COMMIT | Err → rollback
  ↓ Manba shablon va biriktirilgan rasmni qayta tekshirish
  ↳ Variant, item, map va template key bo‘yicha tekshir
```

`E:src/db/postgres_calculate_order.rs:176-191`

## CALC-DROP

**Buyurtma shablonini olib tashlash** · `OP-CALC-DROP-001` · `TX-CALC-DROP-001` · STMT

```text
POST /v1/mobile/calculate/orders/delete → calculate_order_delete_route
  ↓ Owner va shablon yoki rasm
  ↓ Shablon saqlash, o‘chirish va rasm uch mustaqil so‘rov
  ↓ 1
  1 [UNIT-F05928D8F] delete → bitta SQL [implicit commit | abort]
  ↓ Manba shablon va biriktirilgan rasmni qayta tekshirish
  ↳ Tegishli owner ro‘yxatida IDni tekshir
```

`E:src/db/postgres_calculate_order.rs:193-209`

## CALC-IMAGE

**Buyurtma shabloni rasmini yozish** · `OP-CALC-IMAGE-001` · `TX-CALC-IMAGE-001` · STMT

```text
POST /v1/mobile/calculate/orders/image → calculate_order_image_upload_route
  ↓ Owner va shablon yoki rasm
  ↓ Shablon saqlash, o‘chirish va rasm uch mustaqil so‘rov
  ↓ 1
  1 [UNIT-E5F2C0298] save_image → bitta SQL [implicit commit | abort]
  ↓ Manba shablon va biriktirilgan rasmni qayta tekshirish
  ↳ Template havolasi va oxirgi image IDni tekshir
```

`E:src/db/postgres_calculate_order.rs:211-238`

## MOLD-CELL

**Qolip katagi QRini olish yoki yaratib chop qilish** · `OP-MOLD-CELL-001` · `TX-MOLD-CELL-001` · STMT

```text
POST /v1/mobile/qolip/cell-qr/print → cell_qr_print
  ↓ Katak, blok va qolip doirasi
  ↓ Joylashtirish yoki ko‘chirishda location. QR da get-or-create
  ↓ 1
  1 [UNIT-4A3274154] save_cell_qr → bitta SQL [implicit commit | abort]
  ↓ Joriy manzil. R421 da QR yozilgach chop baribir uzilishi mumkin
  ↳ QR va katakni moslab, jismoniy printni alohida tekshir
```

`E:src/db/postgres_qolip/cell_qr.rs:7-43`

## LINK-CHECK

**Arizani o‘qishda holatini saqlab yarashtirish** · `OP-LINK-CHECK-001` · `TX-LINK-CHECK-001` · SPLIT_POSSIBLE

```text
GET /v1/mobile/material-link-requests → material_link_requests
  ↓ Buyurtma, joy, so‘rov va nomzodlar. Qarordan oldingi get ham holat saqlashi mumkin
  ↓ Ariza satri qulfi. Yarashtirish, tanlov va tasdiqda bog‘lash. GET ro‘yxatida ID bo‘yicha mustaqil commit
  ↓ ID bo‘yicha 1 × N, oldingi commit saqlanadi
  1 [UNIT-F71E39B4C] BEGIN → get → COMMIT | Err → rollback
  ↓ pg_notify commitga bog‘liq. Chatga yetkazish va keyingi qayta tekshiruv mustaqil
  ↳ Karta revision, status va assignmentni tekshir
```

`E:src/db/postgres_production_map/material_link_requests.rs:142-148`

`FAULT-RECONCILE-LIST-001`
