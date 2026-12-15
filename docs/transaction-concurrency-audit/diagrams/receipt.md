# Retsept, kirim, bo‘yoq va tarozi

[Izoh va batafsil ketma-ketlik](README.md) · [SQL](../operations/operation-sql.csv) · [Bosqichlar](../failure-matrix.csv)

## FORMULA-SET

**Retsept to‘plami nomini yangilash** · `OP-FORMULA-SET-001` · `TX-FORMULA-SET-001` · STMT

```text
PATCH /v1/mobile/preparation/formula-sets → rename_formula_set
  ↓ Retsept to‘plami egasi
  ↓ Nomga bir SQL yozuvi
  ↓ 1
  1 [UNIT-894C4D615] rename_formula_set → bitta SQL [implicit commit | abort]
  ↓ Katalogni qayta yuklash
  ↳ Set nomini va egasini o‘qi
```

`E:src/db/postgres_preparation/formula_sets.rs:90-109`

## VARIANT

**Retsept variantini yaratish** · `OP-VARIANT-001` · `TX-VARIANT-001` · ONE_TX

```text
POST /v1/mobile/preparation/formula-variants → formula_variant_create
  ↓ Mahsulot, shnek, variant, order va owner
  ↓ Formula yozuvchi TX, variant doirasi, tanlov va shartli revision
  ↓ 1
  1 [UNIT-FC39AE8BD] BEGIN → create_formula_variant → COMMIT | Err → rollback
  ↓ Order tanlovi va saqlangan variantni alohida tekshirish
  ↳ Variant ID va request_name ni solishtir
```

`E:src/db/postgres_preparation/formula_variants.rs:70-110`

## VARIANT-NAME

**Variantni qayta nomlash** · `OP-VARIANT-NAME-001` · `TX-VARIANT-NAME-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/formula-variants → formula_variant_rename
  ↓ Mahsulot, shnek, variant, order va owner
  ↓ Formula yozuvchi TX, variant doirasi, tanlov va shartli revision
  ↓ 1
  1 [UNIT-A578A1600] BEGIN → rename_formula_variant → COMMIT | Err → rollback
  ↓ Order tanlovi va saqlangan variantni alohida tekshirish
  ↳ Order va katalogdagi variantni alohida o‘qi
```

`E:src/db/postgres_preparation/formula_variant_orders.rs:161-253`

## ADDITIVE

**Qo‘shimchalarni almashtirish** · `OP-ADDITIVE-001` · `TX-ADDITIVE-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/formula-variants/additives → formula_variant_additives_update
  ↓ Mahsulot, shnek, variant, order va owner
  ↓ Formula yozuvchi TX, variant doirasi, tanlov va shartli revision
  ↓ 1
  1 [UNIT-B5C32140A] BEGIN → update_recipe_additives → COMMIT | Err → rollback
  ↓ Order tanlovi va saqlangan variantni alohida tekshirish
  ↳ Tegishli scope, satrlar, ulushlar, additives va revisionni qayta ol
```

`E:src/db/postgres_preparation/order_formula_contents.rs:63-94`

## VARIANT-REUSE

**Variantni buyurtmada qayta ishlatish** · `OP-VARIANT-REUSE-001` · `TX-VARIANT-REUSE-001` · ONE_TX

```text
POST /v1/mobile/preparation/formula-variants/reuse → formula_variant_reuse
  ↓ Mahsulot, shnek, variant, order va owner
  ↓ Formula yozuvchi TX, variant doirasi, tanlov va shartli revision
  ↓ 1
  1 [UNIT-3902EE0EB] BEGIN → reuse_formula_variant_in_order → COMMIT | Err → rollback
  ↓ Order tanlovi va saqlangan variantni alohida tekshirish
  ↳ Order scope, catalog_source_id va tanlangan nusxani ko‘r
```

`E:src/db/postgres_preparation/formula_variant_reuse.rs:54-230`

## VARIANT-DROP

**Variantni buyurtmadan chiqarish** · `OP-VARIANT-DROP-001` · `TX-VARIANT-DROP-001` · ONE_TX

```text
DELETE /v1/mobile/preparation/formula-variants/order → formula_variant_remove_from_order
  ↓ Mahsulot, shnek, variant, order va owner
  ↓ Formula yozuvchi TX, variant doirasi, tanlov va shartli revision
  ↓ 1
  1 [UNIT-E066AC59B] BEGIN → remove_formula_variant_from_order → COMMIT | Err → rollback
  ↓ Order tanlovi va saqlangan variantni alohida tekshirish
  ↳ Order istisnolari va tanlovini o‘qi
```

`E:src/db/postgres_preparation/formula_variant_orders.rs:255-289`

## VARIANT-SELECT

**Buyurtmada retsept tanlash** · `OP-VARIANT-SELECT-001` · `TX-VARIANT-SELECT-001` · ONE_TX

```text
POST /v1/mobile/preparation/formula-variants/order → formula_variant_select
  ↓ Mahsulot, shnek, variant, order va owner
  ↓ Formula yozuvchi TX, variant doirasi, tanlov va shartli revision
  ↓ 1
  1 [UNIT-46256BF47] BEGIN → select_formula_variant → COMMIT | Err → rollback
  ↓ Order tanlovi va saqlangan variantni alohida tekshirish
  ↳ Tanlov va pin qilingan revisionni solishtir
```

`E:src/db/postgres_preparation/formula_variant_orders.rs:128-159`

## RECIPE

**Kutubxona retseptini saqlash** · `OP-RECIPE-001` · `TX-RECIPE-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/formulas/saved → saved_formula_update
  ↓ Saqlangan yoki buyurtmadagi formula va ulushlar
  ↓ Owner bo‘yicha TX. Pinned tanlov yoki joriy katalog tarkibi, revision va foizlar
  ↓ 1
  1 [UNIT-2B1086087] BEGIN → update_saved_formula_variant → COMMIT | Err → rollback
  ↓ Formulani order va kutubxonadan yangidan olish
  ↳ Tegishli scope, satrlar, ulushlar, additives va revisionni qayta ol
```

`E:src/db/postgres_preparation/saved_formulas.rs:48-104`

## RECIPE-DROP

**Kutubxonadan retsept chiqarish** · `OP-RECIPE-DROP-001` · `TX-RECIPE-DROP-001` · ONE_TX

```text
DELETE /v1/mobile/preparation/formulas/saved → saved_formula_delete
  ↓ Saqlangan yoki buyurtmadagi formula va ulushlar
  ↓ Owner bo‘yicha TX. Pinned tanlov yoki joriy katalog tarkibi, revision va foizlar
  ↓ 1
  1 [UNIT-CC1E7127C] BEGIN → delete_saved_formula_variant → COMMIT | Err → rollback
  ↓ Formulani order va kutubxonadan yangidan olish
  ↳ Order yoki kutubxonada nom va revisionni tekshir
```

`E:src/db/postgres_preparation/saved_formulas.rs:116-146`

## FORMULA-SHARE

**Buyurtmadagi retsept ulushlarini o‘zgartirish** · `OP-FORMULA-SHARE-001` · `TX-FORMULA-SHARE-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/formulas/shares → formula_shares_update
  ↓ Saqlangan yoki buyurtmadagi formula va ulushlar
  ↓ Owner bo‘yicha TX. Pinned tanlov yoki joriy katalog tarkibi, revision va foizlar
  ↓ 1
  1 [UNIT-AB271EB5D] BEGIN → update_formula_shares_in_order → COMMIT | Err → rollback
  ↓ Formulani order va kutubxonadan yangidan olish
  ↳ Tegishli scope, satrlar, ulushlar, additives va revisionni qayta ol
```

`E:src/db/postgres_preparation/formula_shares.rs:33-101`

## RECIPE-SHARE

**Saqlangan retsept ulushlarini o‘zgartirish** · `OP-RECIPE-SHARE-001` · `TX-RECIPE-SHARE-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/formulas/saved/shares → saved_formula_shares_update
  ↓ Saqlangan yoki buyurtmadagi formula va ulushlar
  ↓ Owner bo‘yicha TX. Pinned tanlov yoki joriy katalog tarkibi, revision va foizlar
  ↓ 1
  1 [UNIT-AB271EB5D] BEGIN → update_formula_shares_in_order → COMMIT | Err → rollback
  ↓ Formulani order va kutubxonadan yangidan olish
  ↳ Tegishli scope, satrlar, ulushlar, additives va revisionni qayta ol
```

`E:src/db/postgres_preparation/formula_shares.rs:33-101`

## PREP-MATERIAL

**Tayyorlov materiali yaratish** · `OP-PREP-MATERIAL-001` · `TX-PREP-MATERIAL-001` · ONE_TX

```text
POST /v1/mobile/preparation/materials → material
  ↓ Egalik, nom, katalog va ombor
  ↓ Tegishli qoldiq, material, nomenklatura va bog‘lamlarni yaratish yoki tahrirlash
  ↓ 1
  1 [UNIT-3B784238C] BEGIN → create_material → COMMIT | Err → rollback
  ↓ Tegishli lot, ombor va nomlarni solishtirish
  ↳ Egasi, kod va omborni avvalgi receipt bilan solishtir
```

`E:src/db/postgres_preparation_parts/create_material.rs:2-82`

## PREP-RENAME

**Materialni qayta nomlash** · `OP-PREP-RENAME-001` · `TX-PREP-RENAME-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/materials → rename_material
  ↓ Egalik, nom, katalog va ombor
  ↓ Tegishli qoldiq, material, nomenklatura va bog‘lamlarni yaratish yoki tahrirlash
  ↓ 1
  1 [UNIT-6620F3603] BEGIN → rename_owned_material → COMMIT | Err → rollback
  ↓ Tegishli lot, ombor va nomlarni solishtirish
  ↳ Kod bo‘yicha joriy nomni o‘qi
```

`E:src/db/postgres_preparation/materials.rs:74-124`

## PREP-DELETE

**Materialni o‘chirish** · `OP-PREP-DELETE-001` · `TX-PREP-DELETE-001` · ONE_TX

```text
DELETE /v1/mobile/preparation/materials → delete_material
  ↓ Egalik, nom, katalog va ombor
  ↓ Tegishli qoldiq, material, nomenklatura va bog‘lamlarni yaratish yoki tahrirlash
  ↓ 1
  1 [UNIT-25CA9D11E] BEGIN → delete_owned_material → COMMIT | Err → rollback
  ↓ Tegishli lot, ombor va nomlarni solishtirish
  ↳ Material, lotlar va aloqalarni tekshir
```

`E:src/db/postgres_preparation/materials.rs:309-385`

## PREP-LINK

**Material omborlarini almashtirish** · `OP-PREP-LINK-001` · `TX-PREP-LINK-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/materials/warehouses → update_material_warehouses
  ↓ Egalik, nom, katalog va ombor
  ↓ Tegishli qoldiq, material, nomenklatura va bog‘lamlarni yaratish yoki tahrirlash
  ↓ 1
  1 [UNIT-70D2F0E97] BEGIN → update_owned_material_warehouses → COMMIT | Err → rollback
  ↓ Tegishli lot, ombor va nomlarni solishtirish
  ↳ Omborlar to‘plami va versiyasini qayta o‘qi
```

`E:src/db/postgres_preparation/materials.rs:126-307`

## PREP-WH

**Tayyorlov ichki omborini yaratish** · `OP-PREP-WH-001` · `TX-PREP-WH-001` · ONE_TX

```text
POST /v1/mobile/preparation/warehouses → create_warehouse
  ↓ Ombor doirasi, avvalgi nom va egasi
  ↓ Ombor, tarkib va bog‘liq ko‘rinishlar. Nom o‘zgarsa ombor belgilarini birga yangilash
  ↓ 1
  1 [UNIT-3FCCBBD2C] BEGIN → create_child_warehouse → COMMIT | Err → rollback
  ↓ Joriy ombor va tarozi partiyasi, qoldiq manzillarini solishtirish
  ↳ Parent, nom va ID bo‘yicha top
```

`E:src/db/postgres_preparation/warehouses.rs:4-34`

## PREP-WH-EDIT

**Ichki omborni qayta nomlash** · `OP-PREP-WH-EDIT-001` · `TX-PREP-WH-EDIT-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/warehouses → rename_warehouse
  ↓ Ombor doirasi, avvalgi nom va egasi
  ↓ Ombor, tarkib va bog‘liq ko‘rinishlar. Nom o‘zgarsa ombor belgilarini birga yangilash
  ↓ 1
  1 [UNIT-63D332DE6] BEGIN → rename_child_warehouse → COMMIT | Err → rollback
  ↓ Joriy ombor va tarozi partiyasi, qoldiq manzillarini solishtirish
  ↳ Ombor va unga bog‘liq nomlarni o‘qi
```

`E:src/db/postgres_preparation/warehouses.rs:36-127`

## PREP-WH-DROP

**Ichki omborni olib tashlash** · `OP-PREP-WH-DROP-001` · `TX-PREP-WH-DROP-001` · ONE_TX

```text
DELETE /v1/mobile/preparation/warehouses → delete_warehouse
  ↓ Ombor doirasi, avvalgi nom va egasi
  ↓ Ombor, tarkib va bog‘liq ko‘rinishlar. Nom o‘zgarsa ombor belgilarini birga yangilash
  ↓ 1
  1 [UNIT-3F16CEEF4] BEGIN → delete_child_warehouse → COMMIT | Err → rollback
  ↓ Joriy ombor va tarozi partiyasi, qoldiq manzillarini solishtirish
  ↳ ID bo‘yicha ro‘yxat va foydalanishni tekshir
```

`E:src/db/postgres_preparation/warehouses.rs:129-188`

## RECEIPT

**Tayyorlov materialini kirim qilish** · `OP-RECEIPT-001` · `TX-RECEIPT-001` · ONE_TX

```text
POST /v1/mobile/preparation/receipts → receipt
  ↓ Actor, request_id va payload
  ↓ Owner serialization, replay tekshiruvi, lot, mas’uliyat, qoldiq va operations qaydi. Sarfda allocation, reversalda teskari yozuv
  ↓ 1
  1 [UNIT-D6D951994] BEGIN → receive → COMMIT | Err → rollback
  ↓ Ombor va jurnalni tekshirish. Eski request_id saqlansin
  ↳ Requestni ayni kalitda solishtir, lot, kirim tarixi va stockni yangila
```

`E:src/db/postgres_preparation_parts/create_material.rs:84-154`

## ACCEPT

**Transfer materialini tayyorlovga olish** · `OP-ACCEPT-001` · `TX-ACCEPT-001` · ONE_TX

```text
POST /v1/mobile/preparation/transfers/{transfer_id}/accept → accept_received_transfer
  ↓ Qabul qilinayotgan transfer va actor
  ↓ Transfer va satrlar bo‘yicha qabul hamda tayyorlov loti
  ↓ 1
  1 [UNIT-B01B97C79] BEGIN → accept_received_transfer → COMMIT | Err → rollback
  ↓ Ombor invalidation va transferni qayta o‘qish
  ↳ Transfer, receipt, owner va qolgan lotlarni o‘qi
```

`E:src/db/postgres_preparation/transfer_receipts.rs:26-102`

## REVERSE

**Kirimni teskari yozuv bilan qaytarish** · `OP-REVERSE-001` · `TX-REVERSE-001` · ONE_TX

```text
POST /v1/mobile/preparation/receipt-reversals → receipt_reversal
  ↓ Actor, request_id va payload
  ↓ Owner serialization, replay tekshiruvi, lot, mas’uliyat, qoldiq va operations qaydi. Sarfda allocation, reversalda teskari yozuv
  ↓ 1
  1 [UNIT-257255517] BEGIN → reverse_receipt → COMMIT | Err → rollback
  ↓ Ombor va jurnalni tekshirish. Eski request_id saqlansin
  ↳ Reversal va lot qoldig‘ini birgalikda o‘qi
```

`E:src/db/postgres_preparation_parts/create_material.rs:252-461`

## CONSUME

**Tayyorlov materialini sarflash** · `OP-CONSUME-001` · `TX-CONSUME-001` · ONE_TX

```text
POST /v1/mobile/preparation/consumptions → consumption
  ↓ Actor, request_id va payload
  ↓ Owner serialization, replay tekshiruvi, lot, mas’uliyat, qoldiq va operations qaydi. Sarfda allocation, reversalda teskari yozuv
  ↓ 1
  1 [UNIT-08191F436] BEGIN → consume → COMMIT | Err → rollback
  ↓ Ombor va jurnalni tekshirish. Eski request_id saqlansin
  ↳ Order, owner, request, sarf lotlari va joriy stockni tekshir
```

`E:src/db/postgres_preparation_parts/consume.rs:2-148`

`FAULT-CONSUME-END-001`

## FORMULA

**Buyurtma retseptini yozish** · `OP-FORMULA-001` · `TX-FORMULA-001` · ONE_TX

```text
POST /v1/mobile/preparation/formulas → formula_upsert
  ↓ Saqlangan yoki buyurtmadagi formula va ulushlar
  ↓ Owner bo‘yicha TX. Pinned tanlov yoki joriy katalog tarkibi, revision va foizlar
  ↓ 1
  1 [UNIT-DE6A77D55] BEGIN → upsert_formula_in_order → COMMIT | Err → rollback
  ↓ Formulani order va kutubxonadan yangidan olish
  ↳ Tegishli scope, satrlar, ulushlar, additives va revisionni qayta ol
```

`E:src/db/postgres_preparation_parts/consume.rs:163-214`

## FORMULA-DROP

**Buyurtma retseptini olib tashlash** · `OP-FORMULA-DROP-001` · `TX-FORMULA-DROP-001` · ONE_TX

```text
DELETE /v1/mobile/preparation/formulas → formula_delete
  ↓ Saqlangan yoki buyurtmadagi formula va ulushlar
  ↓ Owner bo‘yicha TX. Pinned tanlov yoki joriy katalog tarkibi, revision va foizlar
  ↓ 1
  1 [UNIT-127370527] BEGIN → delete_formula_in_order → COMMIT | Err → rollback
  ↓ Formulani order va kutubxonadan yangidan olish
  ↳ Order yoki kutubxonada nom va revisionni tekshir
```

`E:src/db/postgres_preparation_parts/consume.rs:271-331`

## RESPONSIBLE

**Material uchun mas’ulni biriktirish** · `OP-RESPONSIBLE-001` · `TX-RESPONSIBLE-001` · STMT

```text
POST /v1/mobile/admin/preparation/responsibilities → responsibilities_assign
  ↓ Master yoki material tanlovi
  ↓ Biriktirishda master va katalog oldin o‘qiladi. Bitta UPSERT yoki DELETE
  ↓ 1
  1 [UNIT-5EA85237C] assign_responsibility → bitta SQL [implicit commit | abort]
  ↓ Mas’uliyat ro‘yxatini qayta so‘rash
  ↳ Joriy vakil va material bog‘lanishini o‘qi
```

`E:src/db/postgres_preparation_parts/list_responsibilities.rs:15-51`

## UNASSIGN

**Mas’ulni materialdan olish** · `OP-UNASSIGN-001` · `TX-UNASSIGN-001` · STMT

```text
DELETE /v1/mobile/admin/preparation/responsibilities → responsibilities_unassign
  ↓ Master yoki material tanlovi
  ↓ Biriktirishda master va katalog oldin o‘qiladi. Bitta UPSERT yoki DELETE
  ↓ 1
  1 [UNIT-D71E09B5C] unassign_responsibility → bitta SQL [implicit commit | abort]
  ↓ Mas’uliyat ro‘yxatini qayta so‘rash
  ↳ Joriy vakil va material bog‘lanishini o‘qi
```

`E:src/db/postgres_preparation_parts/list_responsibilities.rs:53-72`

## PAINT

**Bo‘yoq qaytarishga alohida talab** · `OP-PAINT-001` · `TX-PAINT-001` · ONE_TX

```text
POST /v1/mobile/returned-paint/requests → requests
  ↓ Qaytarish nishoni, actor yoki rasm
  ↓ Rasm mustaqil. Talab, bog‘langan dalil yoki yakun holati o‘z chegarasida
  ↓ 1
  1 [UNIT-0FC67849D] BEGIN → create → COMMIT | Err → rollback
  ↓ Yetim rasm yoki yakunlanmagan talabni solishtirish
  ↳ Order, apparat, rasm va talabni tekshir
```

`E:src/db/postgres_returned_paint.rs:24-38`

## PAINT-CLOSE

**Qaytarilgan bo‘yoqni yakunlash** · `OP-PAINT-CLOSE-001` · `TX-PAINT-CLOSE-001` · ONE_TX

```text
POST /v1/mobile/returned-paint/requests/complete → complete_request
  ↓ Qaytarish nishoni, actor yoki rasm
  ↓ Rasm mustaqil. Talab, bog‘langan dalil yoki yakun holati o‘z chegarasida
  ↓ 1
  1 [UNIT-5734EF7EF] BEGIN → complete → COMMIT | Err → rollback
  ↓ Yetim rasm yoki yakunlanmagan talabni solishtirish
  ↳ Response items, miqdor va IDni draft bilan tekshir
```

`E:src/db/postgres_returned_paint.rs:76-123`

## PAINT-IMAGE

**Bo‘yoq dalil rasmini qo‘shish** · `OP-PAINT-IMAGE-001` · `TX-PAINT-IMAGE-001` · STMT

```text
POST /v1/mobile/returned-paint/images → images
  ↓ Qaytarish nishoni, actor yoki rasm
  ↓ Rasm mustaqil. Talab, bog‘langan dalil yoki yakun holati o‘z chegarasida
  ↓ 1
  1 [UNIT-971549DD0] save_image → bitta SQL [implicit commit | abort]
  ↓ Yetim rasm yoki yakunlanmagan talabni solishtirish
  ↳ Oldingi image ID va havolani top, qayta yuklashdan avval mosligini ko‘r
```

`E:src/db/postgres_returned_paint.rs:125-147`

## PAINT-DROP

**Bo‘yoq rasmini olib tashlash** · `OP-PAINT-DROP-001` · `TX-PAINT-DROP-001` · STMT

```text
DELETE /v1/mobile/returned-paint/images → images
  ↓ Qaytarish nishoni, actor yoki rasm
  ↓ Rasm mustaqil. Talab, bog‘langan dalil yoki yakun holati o‘z chegarasida
  ↓ 1
  1 [UNIT-701D7A3A9] delete_image → bitta SQL [implicit commit | abort]
  ↓ Yetim rasm yoki yakunlanmagan talabni solishtirish
  ↳ Image va talab havolasini o‘qi
```

`E:src/db/postgres_returned_paint.rs:166-187`

## SCALE-PRINT

**Drayver bilan yorliq va material kirimi** · `OP-SCALE-PRINT-001` · `TX-SCALE-PRINT-001` · SPLIT_POSSIBLE

```text
POST /v1/mobile/gscale/material-receipt/print → material_receipt_print
  ↓ Vazn, tara, ombor, apparat va EPC. R380 da mijoz chopni bajargan bo‘lishi mumkin
  ↓ Draft va submit alohida. RPS partiya hisobi yana alohida. Drayver bilan bog‘liq kompensatsiya shartli
  ↓ drayver || 1 → [OK bo‘lsa 2, chop bo‘lmasa 3]
  1 [UNIT-A36683A9F] create_material_receipt_draft → bitta SQL [implicit commit | abort]
  2 [UNIT-280B5D3CB] BEGIN → submit_stock_entry_draft → COMMIT | Err → rollback
  3 [UNIT-6AC04B6DA] delete_stock_entry_draft → bitta SQL [implicit commit | abort]
  ↓ Qurilma, kirim, qoldiq va joriy yoki tarixiy partiyani mustaqil tekshirish
  ↳ Yorliq EPCsi, kirim statusi, stock va eventni tekshir, qayta printni ajrat
```

`E:src/db/postgres_gscale_receipt_store.rs:3-102` · `E:src/db/postgres_gscale_receipt_store.rs:104-149` · `E:src/db/postgres_gscale_receipt_store.rs:474-481`

`FAULT-SCALE-LATE-001`

## SCALE

**Oddiy tarozi kirimi** · `OP-SCALE-001` · `TX-SCALE-001` · ONE_TX

```text
POST /v1/mobile/gscale/material-receipt/simple → gscale_simple_receipt
  ↓ Actor, request_id va payload
  ↓ Owner serialization, replay tekshiruvi, lot, mas’uliyat, qoldiq va operations qaydi. Sarfda allocation, reversalda teskari yozuv
  ↓ 1
  1 [UNIT-5D760B30C] BEGIN → receive_gscale_simple → COMMIT | Err → rollback
  ↓ Ombor va jurnalni tekshirish. Eski request_id saqlansin
  ↳ Requestni ayni kalitda solishtir, lot, kirim tarixi va stockni yangila
```

`E:src/db/postgres_preparation_parts/create_material.rs:159-250`

## BATCH

**RPS o‘lchash partiyasini boshlash** · `OP-BATCH-001` · `TX-BATCH-001` · ONE_TX

```text
POST /v1/mobile/rps/batch/start → start
  ↓ Jarayon locki, owner va joriy batchni alohida o‘qish
  ↓ Identifikator band qilinadi va joriy batch yoziladi. Stop tarixni ham yozadi
  ↓ 1
  1 [UNIT-691400479] BEGIN → put → COMMIT | Err → rollback
  ↓ Jurnal yangilanishi. Tarozi holati va batch_code ni so‘rash
  ↳ Batch, revision va aktivligini qayta ol
```

`E:src/db/postgres_rps_batch.rs:33-47`

## TARE

**RPS partiyasi parametrlari va tarasini o‘zgartirish** · `OP-TARE-001` · `TX-TARE-001` · ONE_TX

```text
POST /v1/mobile/rps/batch/update → update
  ↓ Jarayon locki, owner va joriy batchni alohida o‘qish
  ↓ Identifikator band qilinadi va joriy batch yoziladi. Stop tarixni ham yozadi
  ↓ 1
  1 [UNIT-691400479] BEGIN → put → COMMIT | Err → rollback
  ↓ Jurnal yangilanishi. Tarozi holati va batch_code ni so‘rash
  ↳ ID, tara va revisionni ol, eski hisobni bosma
```

`E:src/db/postgres_rps_batch.rs:33-47`

## BATCH-STOP

**O‘lchash partiyasini to‘xtatish** · `OP-BATCH-STOP-001` · `TX-BATCH-STOP-001` · ONE_TX

```text
POST /v1/mobile/rps/batch/stop → stop
  ↓ Jarayon locki, owner va joriy batchni alohida o‘qish
  ↓ Identifikator band qilinadi va joriy batch yoziladi. Stop tarixni ham yozadi
  ↓ 1
  1 [UNIT-85740002B] BEGIN → complete → COMMIT | Err → rollback
  ↓ Jurnal yangilanishi. Tarozi holati va batch_code ni so‘rash
  ↳ Aynan shu ID inactive ekanini tekshir
```

`E:src/db/postgres_rps_batch.rs:49-91`

## BATCH-PRINT

**Drayver orqali chop, kirim va partiya hisobi** · `OP-BATCH-PRINT-001` · `TX-BATCH-PRINT-001` · SPLIT_POSSIBLE

```text
POST /v1/mobile/rps/batch/print → print
  ↓ Vazn, tara, ombor, apparat va EPC. R380 da mijoz chopni bajargan bo‘lishi mumkin
  ↓ Draft va submit alohida. RPS partiya hisobi yana alohida. Drayver bilan bog‘liq kompensatsiya shartli
  ↓ nusxa bo‘yicha [drayver → (1?) → 2? → 3 yoki 4] × N
  1 [UNIT-A36683A9F] create_material_receipt_draft → bitta SQL [implicit commit | abort]
  2 [UNIT-280B5D3CB] BEGIN → submit_stock_entry_draft → COMMIT | Err → rollback
  3 [UNIT-691400479] BEGIN → put → COMMIT | Err → rollback
  4 [UNIT-85740002B] BEGIN → complete → COMMIT | Err → rollback
  ↓ Qurilma, kirim, qoldiq va joriy yoki tarixiy partiyani mustaqil tekshirish
  ↳ Har EPCni stock va partiya bilan sanab, faqat yetishmayotganini aniqlash
```

`E:src/db/postgres_gscale_receipt_store.rs:3-102` · `E:src/db/postgres_gscale_receipt_store.rs:104-149` · `E:src/db/postgres_rps_batch.rs:33-47` · `E:src/db/postgres_rps_batch.rs:49-91`

`FAULT-RPS-BOOK-001`, `FAULT-RPS-PHYSICAL-001`

## BATCH-CONFIRM

**Mobil chopdan keyin kirim va partiya hisobi** · `OP-BATCH-CONFIRM-001` · `TX-BATCH-CONFIRM-001` · SPLIT_POSSIBLE

```text
POST /v1/mobile/rps/batch/client-print/confirm → client_print_confirm
  ↓ Vazn, tara, ombor, apparat va EPC. R380 da mijoz chopni bajargan bo‘lishi mumkin
  ↓ Draft va submit alohida. RPS partiya hisobi yana alohida. Drayver bilan bog‘liq kompensatsiya shartli
  ↓ client chop → [yangi EPC uchun 1 → 2 yoki reuse] → 3 yoki 4
  1 [UNIT-A36683A9F] create_material_receipt_draft → bitta SQL [implicit commit | abort]
  2 [UNIT-280B5D3CB] BEGIN → submit_stock_entry_draft → COMMIT | Err → rollback
  3 [UNIT-691400479] BEGIN → put → COMMIT | Err → rollback
  4 [UNIT-85740002B] BEGIN → complete → COMMIT | Err → rollback
  ↓ Qurilma, kirim, qoldiq va joriy yoki tarixiy partiyani mustaqil tekshirish
  ↳ Asl EPC, net, receipt, event va batchni solishtir. Qayta yorliq emas, mos confirmationni ajrat
```

`E:src/db/postgres_gscale_receipt_store.rs:3-102` · `E:src/db/postgres_gscale_receipt_store.rs:104-149` · `E:src/db/postgres_rps_batch.rs:33-47` · `E:src/db/postgres_rps_batch.rs:49-91`

`FAULT-RPS-BOOK-001`, `FAULT-RPS-PHYSICAL-001`
