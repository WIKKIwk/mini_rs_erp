# Karta, buyurtma va navbat

[Izoh va batafsil ketma-ketlik](README.md) · [SQL](../operations/operation-sql.csv) · [Bosqichlar](../failure-matrix.csv)

## MOLD-SETTING

**Startdagi qolip tasdig‘i siyosati** · `OP-MOLD-SETTING-001` · `TX-MOLD-SETTING-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/qolip-start-settings → production_map_qolip_start_settings
  ↓ Kiritilgan sozlama va vakolat
  ↓ Qolipda siyosat va engine hodisasi birga. Yorliq va paddon maydonlari COALESCE bilan bitta UPDATE
  ↓ 1
  1 [UNIT-9DA3EEECF] BEGIN → update → COMMIT | Err → rollback
  ↓ Oldingi amallar yangi siyosatni qaytadan ko‘rmasligi mumkin
  ↳ Yangi revision va flagni o‘qi
```

`E:src/db/postgres_production_map/qolip_start_settings.rs:16-51`

## REZKA-ASSIGN

**Rezka masteri ishchiga apparatlar ajratishi** · `OP-REZKA-ASSIGN-001` · `TX-REZKA-ASSIGN-001` · FILE_STATE

```text
PUT /v1/mobile/rezka-master/workers → assign_worker
  ↓ Vakolat va joriy rol. R467 oldingi to‘plam va chiqarilayotgan apparatdagi active ishlarni solishtiradi
  ↓ Bir jarayon mutexi ostida xotiradagi map o‘zgaradi. Vaqtinchalik fayl yozilib rename qilinadi
  ↓ 1
  1 [UNIT-2EBC445DE] put_role_assignment → RAM → temp → rename
  ↓ Saqlash xatosi xotira o‘zgarishini qaytarmaydi. Invalidation faqat muvaffaqiyatdan so‘ng
  ↳ User, oldingi va yangi cut setni qayta ol
```

`E:src/store/role_store.rs:66-75`

`FAULT-ROLES-FILE-001`

## REZKA-ORDER

**Rezka ish parametrlarini saqlash** · `OP-REZKA-ORDER-001` · `TX-REZKA-ORDER-001` · ONE_TX

```text
PUT /v1/mobile/rezka-master/order-settings → order_settings
  ↓ Mavjud karta, apparat, mahsulot va tahrir manbasi
  ↓ Karta yozuvida order qulfi, shartli expected_revision, yo‘nalish va graf. Print-side uchun tanlov va preferensiya
  ↓ 1
  1 [UNIT-28A7E6663] BEGIN → put_map_inner → COMMIT | Err → rollback
  ↓ Yangi karta nusxasi va tahririni so‘rash
  ↳ Order options va saqlangan print side ni yukla
```

`E:src/db/postgres_production_map/catalog/maps.rs:13-38`

## PRINT-SIDE

**Buyurtma bosma tomonini tanlash** · `OP-PRINT-SIDE-001` · `TX-PRINT-SIDE-001` · ONE_TX

```text
PUT /v1/mobile/rezka-master/print-side → print_side
  ↓ Mavjud karta, apparat, mahsulot va tahrir manbasi
  ↓ Karta yozuvida order qulfi, shartli expected_revision, yo‘nalish va graf. Print-side uchun tanlov va preferensiya
  ↓ 1
  1 [UNIT-600540DFD] BEGIN → set_order_print_side → COMMIT | Err → rollback
  ↓ Yangi karta nusxasi va tahririni so‘rash
  ↳ Order options va saqlangan print side ni yukla
```

`E:src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs:5-32`

## REOPEN

**Yakunlangan ishni nazorat bilan qayta ochish** · `OP-REOPEN-001` · `TX-REOPEN-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/reactivation → production_map_reactivation
  ↓ Preview, kirish huquqi, qolip tayyorlash va materiallar
  ↓ Holat, tegishli kirimlar va rezerv tekshiriladi, sarf teskari yoziladi, lifecycle va sessiya qayta ochiladi
  ↓ 1
  1 [UNIT-88A7EEE89] BEGIN → execute → COMMIT | Err → rollback
  ↓ Ombor invalidation va javob. Yangi ish boshlanganini mustaqil tekshirish
  ↳ Oxirgi session, reversal, output reservation va statusni o‘qi
```

`E:src/db/postgres_production_map/reactivation_parts/preview.rs:49-338`

`FAULT-REOPEN-END-001`

## RECLOSE

**Qayta ochilgan ishni yopish** · `OP-RECLOSE-001` · `TX-RECLOSE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/reactivation/reclose → production_map_reactivation_reclose
  ↓ Qayta ochilgan ish, actor va target
  ↓ Sessiyalar, materiallar va keyingi ishni tekshirish, asl yakunni qayta tiklash, jadval va tarix
  ↓ 1
  1 [UNIT-48B18065D] BEGIN → execute → COMMIT | Err → rollback
  ↓ Ombor va order holatini qayta olish
  ↳ Continuation, oxirgi yozuv va physical remainderni tekshir
```

`E:src/db/postgres_production_map/reactivation/reclose.rs:13-218`

`FAULT-RECLOSE-END-001`

## REPAUSE

**Davom ettirishni qaytarib avvalgi pauzaga o‘tish** · `OP-REPAUSE-001` · `TX-REPAUSE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/re-pause → production_map_re_pause
  ↓ Session, actor va so‘rovdagi kutilgan holat
  ↓ Order va apparat qulfi ichida checkpoint yoki policy. Bir xil tx da queue writer ishlaydi
  ↓ 1
  1 [UNIT-FA9F609A1] BEGIN → re_pause → COMMIT | Err → rollback
  ↓ Live signal va joriy sessionni qayta olish
  ↳ Oldingi va joriy worker, holat va latest eventni tekshir
```

`E:src/db/postgres_production_map/re_pause.rs:53-141`

## TEMP-PAUSE

**Vaqtincha to‘xtatish** · `OP-TEMP-PAUSE-001` · `TX-TEMP-PAUSE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/temporary-pause → production_map_temporary_pause
  ↓ Session, actor va so‘rovdagi kutilgan holat
  ↓ Order va apparat qulfi ichida checkpoint yoki policy. Bir xil tx da queue writer ishlaydi
  ↓ 1
  1 [UNIT-E65A66E00] BEGIN → execute → COMMIT | Err → rollback
  ↓ Live signal va joriy sessionni qayta olish
  ↳ Session, joriy token va held batchni qayta ol
```

`E:src/db/postgres_production_map/temporary_pause.rs:31-87`

## CANCEL

**Start oqibatlarini bekor qilish** · `OP-CANCEL-001` · `TX-CANCEL-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/cancel-start → production_map_cancel_start
  ↓ Bekor qilish nishoni va ruxsat
  ↓ Order va apparat, sessiya va checkpoint mosligi. Kirim, material, navbat, event va lifecycle birga
  ↓ 1
  1 [UNIT-E1DCA7ABB] BEGIN → execute → COMMIT | Err → rollback
  ↓ Eski snapshotni qayta qo‘llamaslik. Haqiqiy QR va sessiyani so‘rash
  ↳ Eski session va joriy QR, checkpoint, queue va stockni tekshir
```

`E:src/db/postgres_production_map/cancel_start.rs:174-340`

`FAULT-CANCEL-END-001`

## SCAN-RETURN

**Skan qilingan WIPni qaytarish** · `OP-SCAN-RETURN-001` · `TX-SCAN-RETURN-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/scanned-wips/return → production_map_return_scanned_wip
  ↓ Skan nishoni va ruxsat
  ↓ Claim va tarixi. WIPni tiklash, kerak bo‘lsa boshqa kirimni ko‘tarish yoki sessiyani yopish va voqea
  ↓ 1
  1 [UNIT-2C2B3C2FB] BEGIN → execute → COMMIT | Err → rollback
  ↓ Session va QRni qayta o‘qish
  ↳ Claim tarixi, qolgan kirimlar va ownerni ko‘r
```

`E:src/db/postgres_production_map/scanned_wip_parts/operations.rs:20-169`

`FAULT-RETURN-END-001`

## ALERT

**Buyurtma haqida ogohlantirish yuborish** · `OP-ALERT-001` · `TX-ALERT-001` · SPLIT_POSSIBLE

```text
POST /v1/mobile/admin/production-maps/order-alert → production_map_order_alert
  ↓ Biriktirma va qabul qiluvchilar
  ↓ Har bir qabul qiluvchining DM va xabari mustaqil
  ↓ har recipient uchun [1 → 2] → Telegram enqueue
  1 [UNIT-7914A9246] BEGIN → create_or_get_dm → COMMIT | Err → rollback
  2 [UNIT-7074198CA] BEGIN → send_message → COMMIT | Err → rollback
  ↓ Telegram navbati va qisman yetkazish. Har qabul qiluvchini tekshirish
  ↳ Request bo‘yicha har qabul qiluvchi va navbatni tekshir, ommaviy retry qilma
```

`E:src/db/postgres_chat/write_parts/part_01.rs:37-92` · `E:src/db/postgres_chat/write_parts/part_01.rs:94-294`

`FAULT-ALERT-PART-001`

## FLEXO

**Ochilgan kartada lak parametrini o‘zgartirish** · `OP-FLEXO-001` · `TX-FLEXO-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/order-edit → production_map_order_edit
  ↓ Saqlangan manba, tahrir, marshrut yoki hujjat raqami
  ↓ Joriy xarita va hisob yoki document revision solishtiriladi. Joriy operatsiyaning o‘zgarishlari bitta TX
  ↓ 1
  1 [UNIT-A93CE9BAC] BEGIN → edit_flexo_lak → COMMIT | Err → rollback
  ↓ Konfliktda qayta o‘qish. Eski formani ko‘r-ko‘rona qaytarmaslik
  ↳ Map, history va confirmation talabini qayta ol
```

`E:src/db/postgres_mini_order/order_edit/flexo_lak.rs:10-269`

## ORDER-EDIT

**Ochilgan buyurtma va kartani tahrirlash** · `OP-ORDER-EDIT-001` · `TX-ORDER-EDIT-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/order-edit → production_map_order_edit
  ↓ Saqlangan manba, tahrir, marshrut yoki hujjat raqami
  ↓ Joriy xarita va hisob yoki document revision solishtiriladi. Joriy operatsiyaning o‘zgarishlari bitta TX
  ↓ 1
  1 [UNIT-EEFF38BD6] BEGIN → save → COMMIT | Err → rollback
  ↓ Konfliktda qayta o‘qish. Eski formani ko‘r-ko‘rona qaytarmaslik
  ↳ Raqam, calculation va ikkala revisionni qayta ol
```

`E:src/db/postgres_mini_order/order_edit.rs:399-501`

## DOCUMENT

**Buyurtma hujjat raqamini almashtirish** · `OP-DOCUMENT-001` · `TX-DOCUMENT-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/order-document-number → production_map_order_document_number
  ↓ Saqlangan manba, tahrir, marshrut yoki hujjat raqami
  ↓ Joriy xarita va hisob yoki document revision solishtiriladi. Joriy operatsiyaning o‘zgarishlari bitta TX
  ↓ 1
  1 [UNIT-F3E0D3488] BEGIN → update → COMMIT | Err → rollback
  ↓ Konfliktda qayta o‘qish. Eski formani ko‘r-ko‘rona qaytarmaslik
  ↳ Raqam, calculation va ikkala revisionni qayta ol
```

`E:src/db/postgres_mini_order/document_number.rs:24-58`

## MAP-REV

**Kutilgan tahrir bilan kartani saqlash** · `OP-MAP-REV-001` · `TX-MAP-REV-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps → production_maps
  ↓ Mavjud karta, apparat, mahsulot va tahrir manbasi
  ↓ Karta yozuvida order qulfi, shartli expected_revision, yo‘nalish va graf. Print-side uchun tanlov va preferensiya
  ↓ 1
  1 [UNIT-28A7E6663] BEGIN → put_map_inner → COMMIT | Err → rollback
  ↓ Yangi karta nusxasi va tahririni so‘rash
  ↳ Map grafi va edit_revisionni yukla
```

`E:src/db/postgres_production_map/catalog/maps.rs:13-38`

## MAP

**Kutilgan tahrirsiz kartani saqlash** · `OP-MAP-001` · `TX-MAP-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps → production_maps
  ↓ Mavjud karta, apparat, mahsulot va tahrir manbasi
  ↓ Karta yozuvida order qulfi, shartli expected_revision, yo‘nalish va graf. Print-side uchun tanlov va preferensiya
  ↓ 1
  1 [UNIT-28A7E6663] BEGIN → put_map_inner → COMMIT | Err → rollback
  ↓ Yangi karta nusxasi va tahririni so‘rash
  ↳ Map va WIP fingerprintni tekshir, tahrir uchun yangi revision so‘ra
```

`E:src/db/postgres_production_map/catalog/maps.rs:13-38`

## CAPACITY

**Apparat quvvatini sozlash** · `OP-CAPACITY-001` · `TX-CAPACITY-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/capacity → production_map_capacity
  ↓ Kanonik apparat, buyruq va tahrir
  ↓ Identifikator, reviziya, joriy bosh yozuv CAS, runtime proyeksiya va outbox
  ↓ 1
  1 [UNIT-5A8295B04] BEGIN → commit → COMMIT | Err → rollback
  ↓ Outboxni yetkazish alohida. Joriy revisionni qayta o‘qish
  ↳ Head revision va yangi policy/projectionni o‘qi
```

`E:src/db/postgres_canonical_apparatus/mutations.rs:30-127`

## DOWNTIME

**Apparat bo‘sh turish oralig‘ini saqlash** · `OP-DOWNTIME-001` · `TX-DOWNTIME-001` · ONE_TX

```text
POST/PUT /v1/mobile/admin/production-maps/capacity/downtime → production_map_capacity_downtime
  ↓ Apparat va vaqt maydoni, bandlik hisoblari
  ↓ Apparat qulfi. Rezervga tegishli kalitlar va tegishli interval yoki status
  ↓ 1
  1 [UNIT-C29869DE1] BEGIN → put_apparatus_downtime → COMMIT | Err → rollback
  ↓ Jadvalni qayta olish
  ↳ Ikkala apparat uchun ID, boshlanish, tugash va sababni solishtir
```

`E:src/db/postgres_production_map/capacity/helpers.rs:41-80`

## RESERVE

**Apparat jadvalida vaqt band qilish** · `OP-RESERVE-001` · `TX-RESERVE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/schedule → production_map_schedule
  ↓ Apparat va vaqt maydoni, bandlik hisoblari
  ↓ Apparat qulfi. Rezervga tegishli kalitlar va tegishli interval yoki status
  ↓ 1
  1 [UNIT-CBAE573B5] BEGIN → put_apparatus_schedule_reservation → COMMIT | Err → rollback
  ↓ Jadvalni qayta olish
  ↳ Saqlangan muddat, start va endni tekshir
```

`E:src/db/postgres_production_map/capacity/helpers.rs:141-253`

## UNRESERVE

**Rezervni bekor qilish** · `OP-UNRESERVE-001` · `TX-UNRESERVE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/schedule/cancel → production_map_schedule_cancel
  ↓ Apparat va vaqt maydoni, bandlik hisoblari
  ↓ Apparat qulfi. Rezervga tegishli kalitlar va tegishli interval yoki status
  ↓ 1
  1 [UNIT-9DF4E22B7] BEGIN → cancel_apparatus_schedule_reservation → COMMIT | Err → rollback
  ↓ Jadvalni qayta olish
  ↳ Haqiqiy reservation statusini yukla
```

`E:src/db/postgres_production_map/capacity/helpers.rs:255-321`

## ORDER

**Yangi buyurtma, karta, hisob va shablon** · `OP-ORDER-001` · `TX-ORDER-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/with-order → production_map_save_with_order
  ↓ Shablon, owner, karta va raqam. Yangi orderda replay tekshiruvi
  ↓ Yangi order va bog‘liqlari, shablon tahriri yoki oldingi pendingni yakunlashdan biri atomar
  ↓ 1
  1 [UNIT-92094C7E8] BEGIN → create_order_atomic → COMMIT | Err → rollback
  ↓ Live signal. Yangi orderda sheet append TXdan tashqarida. Ajratilgan raqam qaytmasligi mumkin
  ↳ Dastlabki draft, owner va tanani saqla. Javobdagi map va orderni o‘qi
```

`E:src/db/postgres_mini_order.rs:352-425`

## PENDING

**Oldindan ochilgan buyurtmani to‘ldirish** · `OP-PENDING-001` · `TX-PENDING-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/with-order → production_map_save_with_order
  ↓ Shablon, owner, karta va raqam. Yangi orderda replay tekshiruvi
  ↓ Yangi order va bog‘liqlari, shablon tahriri yoki oldingi pendingni yakunlashdan biri atomar
  ↓ 1
  1 [UNIT-C8CCDFC1A] BEGIN → complete → COMMIT | Err → rollback
  ↓ Live signal. Yangi orderda sheet append TXdan tashqarida. Ajratilgan raqam qaytmasligi mumkin
  ↳ Pending va completed mapni ochib mazmunni solishtir
```

`E:src/db/postgres_production_map/pending_orders.rs:88-171`

## TEMPLATE

**Shablon kartasini saqlash yoki tiklash** · `OP-TEMPLATE-001` · `TX-TEMPLATE-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/with-order → production_map_save_with_order
  ↓ Shablon, owner, karta va raqam. Yangi orderda replay tekshiruvi
  ↓ Yangi order va bog‘liqlari, shablon tahriri yoki oldingi pendingni yakunlashdan biri atomar
  ↓ 1
  1 [UNIT-2AE8ED588] BEGIN → save_template_map_atomic → COMMIT | Err → rollback
  ↓ Live signal. Yangi orderda sheet append TXdan tashqarida. Ajratilgan raqam qaytmasligi mumkin
  ↳ Owner, template, source_map_id va forkni solishtir
```

`E:src/db/postgres_mini_order.rs:177-190`

## MAP-ORDER

**Buyurtmali saqlashning qolgan yangilash tarmog‘i** · `OP-MAP-ORDER-001` · `TX-MAP-ORDER-001` · SPLIT_POSSIBLE

```text
PUT /v1/mobile/admin/production-maps/with-order → production_map_save_with_order
  ↓ Oldingi karta va shablon nusxasi
  ↓ Alternativ put_map yoki put_maps_batch, keyin shartli template upsert alohida TX
  ↓ [1 yoki 2] → [fallbackda 3, Err → restore urinish]
  1 [UNIT-28A7E6663] BEGIN → put_map_inner → COMMIT | Err → rollback
  2 [UNIT-874F1EE5E] BEGIN → put_maps_batch → COMMIT | Err → rollback
  3 [UNIT-2F7A8C6FE] BEGIN → upsert → COMMIT | Err → rollback
  ↓ Xatoda avvalgi nusxani yangi yozuv bilan tiklashga uriniladi, tiklash ham xato bera oladi
  ↳ Karta, copy va shablon mosligini alohida tekshir
```

`E:src/db/postgres_production_map/catalog/maps.rs:13-38` · `E:src/db/postgres_production_map_parts/maps.rs:46-63` · `E:src/db/postgres_calculate_order.rs:176-191`

`FAULT-MAP-COMP-001`

## AUTO-ORDER

**Shablon orqali avtomatik buyurtma ochish** · `OP-AUTO-ORDER-001` · `TX-AUTO-ORDER-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/auto-open → production_map_auto_open
  ↓ Shablon, owner, karta va raqam. Yangi orderda replay tekshiruvi
  ↓ Yangi order va bog‘liqlari, shablon tahriri yoki oldingi pendingni yakunlashdan biri atomar
  ↓ 1
  1 [UNIT-92094C7E8] BEGIN → create_order_atomic → COMMIT | Err → rollback
  ↓ Live signal. Yangi orderda sheet append TXdan tashqarida. Ajratilgan raqam qaytmasligi mumkin
  ↳ Tugmani takrorlamasdan yangi orderlar, owner, mahsulot va raqamni qidir
```

`E:src/db/postgres_mini_order.rs:352-425`

## OPEN-WIP

**Boshlang‘ich WIP partiyasini yaratish** · `OP-OPEN-WIP-001` · `TX-OPEN-WIP-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/opening-wip → production_map_opening_wip
  ↓ Partiya, ruxsat, yo‘nalish va o‘lchov
  ↓ Yaratishda kalit, fingerprint va bolalar birga. Olib tashlashda foydalanish sharti
  ↓ 1
  1 [UNIT-C2E8BA2CD] BEGIN → create_opening_wip → COMMIT | Err → rollback
  ↓ Nizo bo‘lsa rollbackdan keyin kalitni o‘qish. Delete javobi commitdan keyin
  ↳ Receipt va child barcode hamda WIPni qayta ol
```

`E:src/db/postgres_production_map/opening_wip_helpers.rs:217-280`

## DROP-WIP

**Boshlang‘ich WIPni olib tashlash** · `OP-DROP-WIP-001` · `TX-DROP-WIP-001` · ONE_TX

```text
DELETE /v1/mobile/admin/production-maps/opening-wip → production_map_opening_wip
  ↓ Partiya, ruxsat, yo‘nalish va o‘lchov
  ↓ Yaratishda kalit, fingerprint va bolalar birga. Olib tashlashda foydalanish sharti
  ↓ 1
  1 [UNIT-37F598159] BEGIN → delete_opening_wip_batch → COMMIT | Err → rollback
     ↳ commitdan so‘ng alohida o‘qish
  ↓ Nizo bo‘lsa rollbackdan keyin kalitni o‘qish. Delete javobi commitdan keyin
  ↳ Batch void va parent statusini qayta ol
```

`E:src/db/postgres_production_map/opening_wip_helpers.rs:282-426`

`FAULT-DROP-READ-001`

## MOVE

**Buyurtmani apparatlar orasida ko‘chirish** · `OP-MOVE-001` · `TX-MOVE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/move → production_map_move
  ↓ Mos apparatlar, kutayotgan orderlar va eski sequence
  ↓ Orderlar va apparatlar qulfi, sequence solishtirish, kartalar va navbatlar birga
  ↓ 1
  1 [UNIT-4513EFF87] BEGIN → put_maps_with_sequences → COMMIT | Err → rollback
  ↓ Yangilangan xarita va tartibni olish
  ↳ Har map va ikki navbatni o‘qi, qolganini qayta rejalashtir
```

`E:src/db/postgres_production_map_parts/maps.rs:65-107`

## MOVE-BATCH

**Bir nechta buyurtmani apparatlar orasida ko‘chirish** · `OP-MOVE-BATCH-001` · `TX-MOVE-BATCH-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/move-batch → production_map_move_batch
  ↓ Mos apparatlar, kutayotgan orderlar va eski sequence
  ↓ Orderlar va apparatlar qulfi, sequence solishtirish, kartalar va navbatlar birga
  ↓ 1
  1 [UNIT-4513EFF87] BEGIN → put_maps_with_sequences → COMMIT | Err → rollback
  ↓ Yangilangan xarita va tartibni olish
  ↳ Har map va ikki navbatni o‘qi, qolganini qayta rejalashtir
```

`E:src/db/postgres_production_map_parts/maps.rs:65-107`

## SWITCH

**Ishni boshqa apparatga o‘tkazish** · `OP-SWITCH-001` · `TX-SWITCH-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/apparatus-transfer → production_map_apparatus_transfer
  ↓ Ishni ko‘chirish rejasi, manba va maqsad
  ↓ Transfer kaliti, rezerv, order va apparatlar, ikkala tomondagi holat va material
  ↓ 1
  1 [UNIT-9BD3A322E] BEGIN → commit_apparatus_transfer → COMMIT | Err → rollback
  ↓ Eski va yangi apparatni qayta so‘rash
  ↳ Transfer receipt va yangi apparatdagi ishni tekshir
```

`E:src/db/postgres_production_map/transfer/helpers.rs:85-286`

## SEQ-MOVE

**Navbatda bitta pozitsiyani ko‘chirish** · `OP-SEQ-MOVE-001` · `TX-SEQ-MOVE-001` · ONE_TX

```text
POST /v1/mobile/admin/production-maps/sequence → production_map_sequence
  ↓ Ko‘chadigan order yoki to‘liq ro‘yxat
  ↓ Move buyruq va versiyalarni tekshiradi. Oddiy saqlashga xuddi shu preconditionni avtomatik tatbiq qilib bo‘lmaydi
  ↓ 1
  1 [UNIT-FCDF2ECAE] BEGIN → commit_once → COMMIT | Err → rollback
  ↓ Navbat voqeasi va live signal. Move ziddiyatida chegaralangan retry
  ↳ Ayni command va bazaviy ro‘yxatni saqla, hash mos kelmasa to‘liq yukla
```

`E:src/db/postgres_production_map/sequence_move.rs:35-218`

## SEQUENCE

**Navbat tartibini qayta yozish** · `OP-SEQUENCE-001` · `TX-SEQUENCE-001` · ALTERNATIVE_TX

```text
PUT /v1/mobile/admin/production-maps/sequence → production_map_sequence
  ↓ Ko‘chadigan order yoki to‘liq ro‘yxat
  ↓ Move buyruq va versiyalarni tekshiradi. Oddiy saqlashga xuddi shu preconditionni avtomatik tatbiq qilib bo‘lmaydi
  ↓ 1 yoki 2
  1 [UNIT-D0C27A7E7] BEGIN → save_apparatus_sequence → COMMIT | Err → rollback
  2 [UNIT-FCDF2ECAE] BEGIN → commit_once → COMMIT | Err → rollback
  ↓ Navbat voqeasi va live signal. Move ziddiyatida chegaralangan retry
  ↳ Queue state va sequence revisionni qayta ol
```

`E:src/db/postgres_production_map/catalog/catalog.rs:416-429` · `E:src/db/postgres_production_map/sequence_move.rs:35-218`

## POLICY

**Apparat navbat siyosatini o‘zgartirish** · `OP-POLICY-001` · `TX-POLICY-001` · ONE_TX

```text
PUT /v1/mobile/admin/production-maps/queue-policies → production_map_queue_policies
  ↓ Kanonik apparat, buyruq va tahrir
  ↓ Identifikator, reviziya, joriy bosh yozuv CAS, runtime proyeksiya va outbox
  ↓ 1
  1 [UNIT-5A8295B04] BEGIN → commit → COMMIT | Err → rollback
  ↓ Outboxni yetkazish alohida. Joriy revisionni qayta o‘qish
  ↳ Head revision va yangi policy/projectionni o‘qi
```

`E:src/db/postgres_canonical_apparatus/mutations.rs:30-127`
