# Material harakati va bog‘lanishlar

[Izoh va batafsil ketma-ketlik](README.md) · [SQL](../operations/operation-sql.csv) · [Bosqichlar](../failure-matrix.csv)

## RELOCATE

**Ishlab chiqarish zaxirasini ko‘chirish** · `OP-RELOCATE-001` · `TX-RELOCATE-001` · ONE_TX

```text
POST /v1/mobile/admin/inventory/relocations → inventory_relocations
  ↓ Ko‘chirish doirasi, maqsad va shtrix
  ↓ Amal kaliti va joriy joy, versiya, ko‘chirish va voqea. Batch bitta TX
  ↓ 1
  1 [UNIT-20BE383FA] BEGIN → relocate → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Commitdan so‘ng assetlarni pool orqali o‘qish ham xato berishi mumkin
  ↳ Movement key va hozirgi fizik joyni solishtir
```

`E:src/db/postgres_inventory_movements_impl_parts/part_01.rs:184-305`

## RELOCATE-BATCH

**Zaxirani guruhlab ko‘chirish** · `OP-RELOCATE-BATCH-001` · `TX-RELOCATE-BATCH-001` · ONE_TX

```text
POST /v1/mobile/admin/inventory/relocations/batch → inventory_relocations_batch
  ↓ Ko‘chirish doirasi, maqsad va shtrix
  ↓ Amal kaliti va joriy joy, versiya, ko‘chirish va voqea. Batch bitta TX
  ↓ 1
  1 [UNIT-8D73413F9] BEGIN → relocate_batch → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Commitdan so‘ng assetlarni pool orqali o‘qish ham xato berishi mumkin
  ↳ Tartib, son, key va barcha joylarni saqla
```

`E:src/db/postgres_inventory_movements_impl_parts/part_01.rs:307-340`

## RETURN-BATCH

**Ish joyidan omborga guruhlab qaytarish** · `OP-RETURN-BATCH-001` · `TX-RETURN-BATCH-001` · ONE_TX

```text
POST /v1/mobile/admin/inventory/returns/batch → inventory_returns_batch
  ↓ Ko‘chirish doirasi, maqsad va shtrix
  ↓ Amal kaliti va joriy joy, versiya, ko‘chirish va voqea. Batch bitta TX
  ↓ 1
  1 [UNIT-E84FCD083] BEGIN → return_to_warehouses_batch → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Commitdan so‘ng assetlarni pool orqali o‘qish ham xato berishi mumkin
  ↳ Tartib, son, key va barcha joylarni saqla
```

`E:src/db/postgres_inventory_movements_impl_parts/part_02.rs:3-111`

## TRANSFER

**Material transferiga so‘rov yaratish** · `OP-TRANSFER-001` · `TX-TRANSFER-001` · ONE_TX

```text
POST /v1/mobile/admin/inventory/transfers → inventory_transfers
  ↓ Manba, qabul joyi va actor
  ↓ Kalit va transfer holati, satrlar va harakat tarixi. Avtomatik ichki qabul shartli
  ↓ 1
  1 [UNIT-A31A26A5E] BEGIN → create_transfer → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Pooldan qayta yuklanadi. Ombor xabari va chat yetkazish keyin
  ↳ Transfer ID, ikkala ombor va line statusini qayta ol
```

`E:src/db/postgres_inventory_movements_impl_parts/part_02.rs:113-135`

## TRANSFER-APPROVE

**Transferni tasdiqlash** · `OP-TRANSFER-APPROVE-001` · `TX-TRANSFER-APPROVE-001` · ONE_TX

```text
POST/PUT /v1/mobile/admin/inventory/transfers/{id}/{action} → inventory_transfer_action
  ↓ Manba, qabul joyi va actor
  ↓ Kalit va transfer holati, satrlar va harakat tarixi. Avtomatik ichki qabul shartli
  ↓ 1
  1 [UNIT-C11349A00] BEGIN → transfer_action → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Pooldan qayta yuklanadi. Ombor xabari va chat yetkazish keyin
  ↳ Ayni keyni saqla, status va satrlarni solishtir
```

`E:src/db/postgres_inventory_movements_impl_parts/part_03.rs:3-203`

## TRANSFER-REJECT

**Transferni rad etish** · `OP-TRANSFER-REJECT-001` · `TX-TRANSFER-REJECT-001` · ONE_TX

```text
POST/PUT /v1/mobile/admin/inventory/transfers/{id}/{action} → inventory_transfer_action
  ↓ Manba, qabul joyi va actor
  ↓ Kalit va transfer holati, satrlar va harakat tarixi. Avtomatik ichki qabul shartli
  ↓ 1
  1 [UNIT-C11349A00] BEGIN → transfer_action → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Pooldan qayta yuklanadi. Ombor xabari va chat yetkazish keyin
  ↳ Ayni keyni saqla, status va satrlarni solishtir
```

`E:src/db/postgres_inventory_movements_impl_parts/part_03.rs:3-203`

## TRANSFER-DISPATCH

**Transferni jo‘natish** · `OP-TRANSFER-DISPATCH-001` · `TX-TRANSFER-DISPATCH-001` · ONE_TX

```text
POST/PUT /v1/mobile/admin/inventory/transfers/{id}/{action} → inventory_transfer_action
  ↓ Manba, qabul joyi va actor
  ↓ Kalit va transfer holati, satrlar va harakat tarixi. Avtomatik ichki qabul shartli
  ↓ 1
  1 [UNIT-C11349A00] BEGIN → transfer_action → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Pooldan qayta yuklanadi. Ombor xabari va chat yetkazish keyin
  ↳ Ayni keyni saqla, status va satrlarni solishtir
```

`E:src/db/postgres_inventory_movements_impl_parts/part_03.rs:3-203`

## TRANSFER-RECEIVE

**Transferni qabul qilish** · `OP-TRANSFER-RECEIVE-001` · `TX-TRANSFER-RECEIVE-001` · ONE_TX

```text
POST/PUT /v1/mobile/admin/inventory/transfers/{id}/{action} → inventory_transfer_action
  ↓ Manba, qabul joyi va actor
  ↓ Kalit va transfer holati, satrlar va harakat tarixi. Avtomatik ichki qabul shartli
  ↓ 1
  1 [UNIT-C11349A00] BEGIN → transfer_action → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Pooldan qayta yuklanadi. Ombor xabari va chat yetkazish keyin
  ↳ Ayni keyni saqla, status va satrlarni solishtir
```

`E:src/db/postgres_inventory_movements_impl_parts/part_03.rs:3-203`

## TRANSFER-CANCEL

**Transferni bekor qilish** · `OP-TRANSFER-CANCEL-001` · `TX-TRANSFER-CANCEL-001` · ONE_TX

```text
POST/PUT /v1/mobile/admin/inventory/transfers/{id}/{action} → inventory_transfer_action
  ↓ Manba, qabul joyi va actor
  ↓ Kalit va transfer holati, satrlar va harakat tarixi. Avtomatik ichki qabul shartli
  ↓ 1
  1 [UNIT-C11349A00] BEGIN → transfer_action → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Pooldan qayta yuklanadi. Ombor xabari va chat yetkazish keyin
  ↳ Ayni keyni saqla, status va satrlarni solishtir
```

`E:src/db/postgres_inventory_movements_impl_parts/part_03.rs:3-203`

## RESET

**Favqulodda buyurtmalarni tozalash** · `OP-RESET-001` · `TX-RESET-001` · ONE_TX

```text
POST /v1/mobile/admin/emergency-reset/orders → reset_orders
  ↓ Zaxira nusxasi yaratish va hisobotni kutish
  ↓ Maxsus advisory lock, nishonlar, buyurtma, bog‘liq tarix va zaxiralar
  ↓ 1
  1 [UNIT-59DCEF369] BEGIN → reset_all_orders → COMMIT | Err → rollback
  ↓ Backup tashqi. Sequence holatini alohida tekshirish
  ↳ Avtomatik takrorlama, ma’mur nazorati va backup dalili
```

`E:src/db/postgres_order_reset_parts/part_01.rs:52-412`

## LAYER-JOURNAL

**Qatlam rulonining o‘lchovini jurnalga yozish** · `OP-LAYER-JOURNAL-001` · `TX-LAYER-JOURNAL-001` · ONE_TX

```text
POST /v1/mobile/layer-roll-readings → layer_roll_readings
  ↓ Qatlam, apparat, mark va revision
  ↓ POST uchun order va apparat qulfi, joriy jurnal va o‘lchov tekshiruvi
  ↓ 1
  1 [UNIT-CE0FA1884] BEGIN → layer_roll_journal → COMMIT | Err → rollback
  ↓ Jurnal reviziyasi va yangilangan qiymat
  ↳ Ayni observation va joriy mounted holatni ol
```

`E:src/db/postgres_production_map/layer_roll_readings.rs:306-406`

## DELIVER

**Start uchun yetkazilgan materialni qabul qilish** · `OP-DELIVER-001` · `TX-DELIVER-001` · ONE_TX

```text
POST /v1/mobile/admin/raw-material-start-receipt → raw_material_start_receipt
  ↓ Ko‘chirish doirasi, maqsad va shtrix
  ↓ Amal kaliti va joriy joy, versiya, ko‘chirish va voqea. Batch bitta TX
  ↓ 1
  1 [UNIT-20BE383FA] BEGIN → relocate → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Commitdan so‘ng assetlarni pool orqali o‘qish ham xato berishi mumkin
  ↳ Movement key va hozirgi fizik joyni solishtir
```

`E:src/db/postgres_inventory_movements_impl_parts/part_01.rs:184-305`

## LINK-ASK

**Material bog‘lashga ariza yaratish** · `OP-LINK-ASK-001` · `TX-LINK-ASK-001` · ONE_TX

```text
POST /v1/mobile/material-link-requests → material_link_requests
  ↓ Buyurtma, joy, so‘rov va nomzodlar. Qarordan oldingi get ham holat saqlashi mumkin
  ↓ Ariza satri qulfi. Yarashtirish, tanlov va tasdiqda bog‘lash. GET ro‘yxatida ID bo‘yicha mustaqil commit
  ↓ 1
  1 [UNIT-F2A5046D2] BEGIN → create → COMMIT | Err → rollback
  ↓ pg_notify commitga bog‘liq. Chatga yetkazish va keyingi qayta tekshiruv mustaqil
  ↳ Moverlar kesimida ID va statusni ko‘r
```

`E:src/db/postgres_production_map/material_link_requests.rs:172-218`

## LINK-CANCEL

**Arizani qaytarib olish** · `OP-LINK-CANCEL-001` · `TX-LINK-CANCEL-001` · ONE_TX

```text
POST /v1/mobile/material-link-requests → material_link_requests
  ↓ Buyurtma, joy, so‘rov va nomzodlar. Qarordan oldingi get ham holat saqlashi mumkin
  ↓ Ariza satri qulfi. Yarashtirish, tanlov va tasdiqda bog‘lash. GET ro‘yxatida ID bo‘yicha mustaqil commit
  ↓ 1
  1 [UNIT-FC57CA104] BEGIN → cancel → COMMIT | Err → rollback
  ↓ pg_notify commitga bog‘liq. Chatga yetkazish va keyingi qayta tekshiruv mustaqil
  ↳ Karta revision, status va assignmentni tekshir
```

`E:src/db/postgres_production_map/material_link_requests.rs:299-313`

## LINK-APPROVE

**Tanlangan shtrixlarni bog‘lash yoki arizani yaroqsiz qilish** · `OP-LINK-APPROVE-001` · `TX-LINK-APPROVE-001` · ALTERNATIVE_TX

```text
POST /v1/mobile/material-link-requests → material_link_requests
  ↓ Buyurtma, joy, so‘rov va nomzodlar. Qarordan oldingi get ham holat saqlashi mumkin
  ↓ Ariza satri qulfi. Yarashtirish, tanlov va tasdiqda bog‘lash. GET ro‘yxatida ID bo‘yicha mustaqil commit
  ↓ oldingi reconcile? → 1 yoki 2
  1 [UNIT-37985398B] BEGIN → decide → COMMIT | Err → rollback
  2 [UNIT-F6D803856] BEGIN → invalidate → COMMIT | Err → rollback
  ↓ pg_notify commitga bog‘liq. Chatga yetkazish va keyingi qayta tekshiruv mustaqil
  ↳ Karta revision, status va assignmentni tekshir
```

`E:src/db/postgres_production_map/material_link_requests.rs:220-297` · `E:src/db/postgres_production_map/material_link_requests.rs:315-324`

## LINK-REJECT

**Arizani rad etish** · `OP-LINK-REJECT-001` · `TX-LINK-REJECT-001` · ALTERNATIVE_TX

```text
POST /v1/mobile/material-link-requests → material_link_requests
  ↓ Buyurtma, joy, so‘rov va nomzodlar. Qarordan oldingi get ham holat saqlashi mumkin
  ↓ Ariza satri qulfi. Yarashtirish, tanlov va tasdiqda bog‘lash. GET ro‘yxatida ID bo‘yicha mustaqil commit
  ↓ oldingi reconcile? → 1
  1 [UNIT-37985398B] BEGIN → decide → COMMIT | Err → rollback
  ↓ pg_notify commitga bog‘liq. Chatga yetkazish va keyingi qayta tekshiruv mustaqil
  ↳ Karta revision, status va assignmentni tekshir
```

`E:src/db/postgres_production_map/material_link_requests.rs:220-297`

## WORKER-USE

**Operator materialini foydalanishga olish** · `OP-WORKER-USE-001` · `TX-WORKER-USE-001` · ONE_TX

```text
POST /v1/mobile/worker-material-use → worker_material_use
  ↓ Barcode va assignment, ishchi doirasi
  ↓ Buyurtma, apparat, sessiya va qoldiqni tekshirish. Ishlatish holati va material voqeasi
  ↓ 1
  1 [UNIT-07F432273] BEGIN → use_worker_material → COMMIT | Err → rollback
  ↓ Omborlar xabari. R129 bo‘sh ro‘yxat uchun zaxira yozuv tarmog‘i
  ↳ Shtrix egasi, queue va stockni ko‘r
```

`E:src/db/postgres_production_map/worker_material_use.rs:53-190`

## MATERIAL-RULE

**Apparatdagi xomashyo talablarini sozlash** · `OP-MATERIAL-RULE-001` · `TX-MATERIAL-RULE-001` · ONE_TX

```text
PUT /v1/mobile/admin/raw-material-rules → raw_material_rules
  ↓ Kanonik apparat, buyruq va tahrir
  ↓ Identifikator, reviziya, joriy bosh yozuv CAS, runtime proyeksiya va outbox
  ↓ 1
  1 [UNIT-5A8295B04] BEGIN → commit → COMMIT | Err → rollback
  ↓ Outboxni yetkazish alohida. Joriy revisionni qayta o‘qish
  ↳ Head revision va yangi policy/projectionni o‘qi
```

`E:src/db/postgres_canonical_apparatus/mutations.rs:30-127`

## RAW-LINK

**Xomashyoni buyurtmaga biriktirish** · `OP-RAW-LINK-001` · `TX-RAW-LINK-001` · ONE_TX

```text
POST /v1/mobile/admin/raw-material-assignments → raw_material_assignments
  ↓ Karta, zaxira va apparat qoidalari, jarayon guardi
  ↓ Band qilish, shtrixni bog‘lash va material voqeasi
  ↓ 1
  1 [UNIT-F8FD980DD] BEGIN → save_raw_material_assignment → COMMIT | Err → rollback
  ↓ Ombor xabari va javob modeli
  ↳ Joriy assignment va orderni solishtir
```

`E:src/db/postgres_production_map/materials/rules.rs:179-192`

## RAW-UNLINK

**Xomashyo biriktirmasini yechish** · `OP-RAW-UNLINK-001` · `TX-RAW-UNLINK-001` · SPLIT_POSSIBLE

```text
DELETE /v1/mobile/admin/raw-material-assignments → raw_material_assignments
  ↓ Assignment va zaxira himoyasini oldindan tekshirish
  ↓ DELETE va mos qoldiqni bo‘shatish. Keyin ikkita alohida jurnal chaqiruvi
  ↓ 1 → [2?] → [3?]
  1 [UNIT-16DEF3095] BEGIN → delete_raw_material_assignment → COMMIT | Err → rollback
  2 [UNIT-107082500] record_event → bitta SQL [implicit commit | abort]
  3 [UNIT-768C1A614] BEGIN → record_event → COMMIT | Err → rollback
  ↓ Engine xatosi yutiladi. Material voqeasi xatosi loglanadi
  ↳ Assignment, reserved va voqealarni solishtir
```

`E:src/db/postgres_production_map/materials/rules.rs:226-308` · `E:src/db/postgres_engine.rs:45-62` · `E:src/db/postgres_raw_material_events.rs:75-79`

`FAULT-UNLINK-HISTORY-001`

## RAW-INTAKE

**Faol ishga xomashyo qabul qilish** · `OP-RAW-INTAKE-001` · `TX-RAW-INTAKE-001` · ONE_TX

```text
POST /v1/mobile/admin/raw-material-intake → raw_material_intake
  ↓ Barcode va assignment, ishchi doirasi
  ↓ Buyurtma, apparat, sessiya va qoldiqni tekshirish. Ishlatish holati va material voqeasi
  ↓ 1
  1 [UNIT-21FF6550D] BEGIN → receive_raw_material_assignment → COMMIT | Err → rollback
  ↓ Omborlar xabari. R129 bo‘sh ro‘yxat uchun zaxira yozuv tarmog‘i
  ↳ Stock in_use va sessionni ko‘r
```

`E:src/db/postgres_production_map_parts/create_opening_wip.rs:166-270`

## STOCK-EDIT

**Tortilgan xomashyo qoldig‘ini tuzatish** · `OP-STOCK-EDIT-001` · `TX-STOCK-EDIT-001` · ONE_TX

```text
PUT /v1/mobile/admin/raw-material-stock → raw_material_stock
  ↓ Shtrix, ko‘rish chegarasi, chopda oldindan berilgan identifikator
  ↓ Tahrir va soft delete qoldiq, kirim va hodisani bog‘laydi
  ↓ 1
  1 [UNIT-D48A96BFD] BEGIN → update_stock_entry → COMMIT | Err → rollback
  ↓ Ombor xabari va qoldiqni qaytadan o‘qish
  ↳ Stock, source receipt va correction tarixini solishtir
```

`E:src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs:2-129`

## STOCK-DELETE

**Xomashyo qoldig‘ini yashirish** · `OP-STOCK-DELETE-001` · `TX-STOCK-DELETE-001` · ONE_TX

```text
DELETE /v1/mobile/admin/raw-material-stock → raw_material_stock
  ↓ Shtrix, ko‘rish chegarasi, chopda oldindan berilgan identifikator
  ↓ Tahrir va soft delete qoldiq, kirim va hodisani bog‘laydi
  ↓ 1
  1 [UNIT-A4CF82B60] BEGIN → soft_delete_stock_entry → COMMIT | Err → rollback
  ↓ Ombor xabari va qoldiqni qaytadan o‘qish
  ↳ Barcode bo‘yicha deleted va historyni ko‘r
```

`E:src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs:131-274`

## STOCK-PRINT

**Xomashyo yorlig‘i qayta chopini tasdiqlash** · `OP-STOCK-PRINT-001` · `TX-STOCK-PRINT-001` · BEST_EFFORT

```text
POST /v1/mobile/admin/raw-material-stock/reprint/confirm → raw_material_stock_reprint_confirm
  ↓ Yorliq chop qilingan va reprint_id tekshirilgan
  ↓ Engine mavjud bo‘lsa INSERT, xatoda faqat ogohlantirish
  ↓ client chop → 1 ixtiyoriy
  1 [UNIT-107082500] record_event → bitta SQL [implicit commit | abort]
  ↓ Javob audit yozuvini kafolatlamaydi
  ↳ EPC, yorliq va tarixda ayni reprint_idni sanash
```

`E:src/db/postgres_engine.rs:45-62`

`FAULT-REPRINT-TRACE-001`
