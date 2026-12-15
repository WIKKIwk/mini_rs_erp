# Xomashyo va og‘irlik

[O‘qish tartibi](README.md) · [SQL va guardlar](../race-conditions/scenarios.csv)

## RACE-AVAILABLE-001 · Ikki amal bir available lotni ko‘rdi

**PROTECTED** · PHANTOM_READ · P1 · HIGH · PG2 · GAP-AVAILABLE-001

A `OP-RAW-LINK-001` · B `OP-CONSUME-001`. Material mas’uli | Tayyorlov masteri yoki tarozi vakili.

**Boshlanish.** Mos 10 kg erkin lot, boshqa zaxira yo‘q. A boshqa orderga link, B 8 kg sarf. Birinchi owner locklar kesishmaydi
**Sinxronlash.** A stockni olgach assignment INSERT ni hali commit qilmasin. B lot operatorini boshlash va kutishni tekshirish

1. A stock FOR UPDATE va assignment INSERT qiladi, stock tuple qiymati o‘zgarmaydi
2. B SELECT FOR UPDATE OF s eski NOT EXISTS bilan kutadi
3. A event bilan commit qiladi
4. B lockni oladi va yangi SELECT EXISTS bilan eligibility tekshiradi
5. Assignment ko‘rinadi, lot chetlab o‘tiladi, yetishmovchilikda rollback

- A — OK. B — Insufficient.
- **Kutiladi.** 10 kg assignmentli lot va nol allocation
- **Kod yo‘lida.** Bdagi ikkinchi statement yangi linkni ko‘radi. Bu RC sharti
- **Nazorat.** A rollback, muqobil yetarli lot, reversal bilan farqi

`E:src/db/postgres_production_map/materials/rules.rs:194-224,402-432` · `E:src/db/postgres_preparation_parts/consume.rs:58-123`

INV-BARCODE-001, INV-AVAILABLE-001 · PAIR-9498D6334

## RACE-OVERDRAW-001 · Parallel sarf miqdordan oshishi

**PROTECTED** · DOUBLE_CONSUMPTION · P1 · HIGH · PG · GAP-OVERDRAW-001

A `OP-CONSUME-001` · B `OP-CONSUME-001`. Tayyorlov masteri yoki tarozi vakili.

**Boshlanish.** Bitta master, turli eligible O1 va O2, bitta 10 kg lot, har biri 7 kg, boshqa lot yo‘q
**Sinxronlash.** Bni Aning owner advisorysi ortida ushlash

1. A order va lotni olib 7 kg allocation hamda 3 kg qoldiq saqlaydi
2. B kutadi
3. A commit qiladi
4. B joriy 3 kgni ko‘radi, 7 ni to‘ldira olmaydi
5. Bning vaqtincha o‘zgartirishlari rollback

- A — OK. B — Insufficient.
- **Kutiladi.** 3 kg available, bitta 7 kg sarf, nol manfiy balans
- **Kod yo‘lida.** Ikkinchi owner lockdan keyin yangi qoldiqni ko‘radi
- **Nazorat.** B 3 kg bo‘lsa to‘liq consumed, A abort qilsa B o‘tadi

`E:src/db/postgres_preparation_parts/consume.rs:7-26,59-148` · `E:src/db/postgres_preparation_parts/list_responsibilities.rs:286-308`

INV-AVAILABLE-001, INV-ALLOCATION-001 · PAIR-07A39B885

## RACE-WEIGHT-001 · Ikki operator bitta chiqim vaznini tuzatadi

**PROTECTED** · LOST_UPDATE · P1 · HIGH · PG2 · GAP-WEIGHT-001

A `OP-CORRECT-001` · B `OP-CORRECT-001`. Chiqimni tuzatuvchi.

**Boshlanish.** Batch waiting, revision 4, qatlam qoldig‘i emas. Avval mulkdor va begona, keyin bir mulkdorning ikki sessiyasi
**Sinxronlash.** Ikkala forma revision 4da, A mileage lockni oladi

1. A order va M lockdan so‘ng WHERE revision=4, waiting va owner bilan yangilaydi
2. A history old/new, mileage va revision 5ni commit qiladi
3. B ayni revision UPDATEsi nol
4. B sababni SELECT FOR UPDATE orqali ajratadi va rollback

- A — OK. B — Begona forbidden yoki eski owner conflict.
- **Kutiladi.** Bir tuzatish, revision 5, bitta history
- **Kod yo‘lida.** Ikkita begona operator teng huquqli deb olinmaydi. Vaqtga bog‘langan alias tekshiriladi
- **Nazorat.** Alias amal qilgan sana, allaqachon processed, layer remainder

`E:src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:189-257,284-377` · `E:migrations/postgres/0047_progress_batch_corrections.sql:18`

INV-CORRECTION-001, INV-OUTPUT-001 · PAIR-1491C1B77

## RACE-WEIGHT-FINISH-001 · Rezka kadr tahriri va Finish

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG2 · GAP-WEIGHT-FINISH-001

A `OP-CORRECT-001` · B `OP-FINISH-001`. Chiqimni tuzatuvchi | Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Ochiq Rezka session va recorded frame, active payload revision 2. Batch hali waiting
**Sinxronlash.** B expected=2 bilan tayyor, A correction commit qiladi

1. A batch revision va correctionni yozadi
2. A tegishli session FOR UPDATE olib frame va output_revisionni 3ga o‘zgartiradi
3. B order olishgacha kutadi
4. A commit
5. B session payloadini solishtiradi, 2 mos emas, rollback

- A — OK. B — RezkaOutputCycleConflict.
- **Kutiladi.** Kadr yangi, yakun eski yig‘indi bilan saqlanmaydi
- **Kod yo‘lida.** Himoya aynan recorded framega tatbiq. Yopilgach tuzatish uchun boshqa tekshiruv
- **Nazorat.** Yopish oldin, frame topilmasa, boshqa batch

`E:src/core/production_map/progress_session/service_progress_correction.rs:40-120` · `E:src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:351-377` · `E:src/db/postgres_production_map_parts/apply_queue_progress_tx.rs:157-181`

INV-SESSION-001, INV-OUTPUT-001 · PAIR-0B8206CFB

## RACE-TARE-001 · Tara va batch natijasini birga yozish

**PROTECTED** · STALE_READ · P1 · HIGH · PG · GAP-TARE-001

A `OP-TARE-001` · B `OP-BATCH-CONFIRM-001`. Tarozi, tayyorlov operatori.

**Boshlanish.** Bir AppState, faol batch, revision r, B eski tara bilan tayyorlangan tasdiq
**Sinxronlash.** A lifecycle write guard olgach Bga read guard olishga ruxsat

1. A joriy batchni tekshiradi, tara va revisionni saqlaydi
2. B guard oladi, requestni yangi revisionga solishtiradi
3. Mos kelmasa B draftni ham yaratmaydi
4. Teskari tartibda B record_print tugaguncha A write guardni ola olmaydi

- A — To‘g‘ri inputda OK. B — Stale bo‘lsa rad.
- **Kutiladi.** Satr faqat tasdiqlangan taradan hisoblanadi
- **Kod yo‘lida.** Guard bitta service nusxasida. Fizik chop etish va server tasdig‘i oralig‘ida guard yo‘q
- **Nazorat.** B oldin, yangi revision, ikkita service

`E:src/core/rps_batch/service_parts/request_validation.rs:19-78` · `E:src/core/rps_batch/service.rs:33-109,179-248` · `E:src/http/handlers/rps_batch.rs:233-299`

INV-BATCH-001, INV-EPC-001 · PAIR-81E50943C

## RACE-RETURN-001 · Kirimni bekor qilish va undan yangi sarf

**PROTECTED** · DOUBLE_CONSUMPTION · P1 · HIGH · PG2 · GAP-RETURN-001

A `OP-REVERSE-001` · B `OP-CONSUME-001`. Tayyorlov masteri yoki tarozi vakili.

**Boshlanish.** Bir master, bitta saqlangan untouched receipt va aynan shu lot yetadi. Ikki request_id
**Sinxronlash.** A owner guard olgach B boshlanadi

1. A receipt va stock FOR UPDATE oladi, o‘zgarmagan miqdorni tekshiradi
2. B owner lock kutadi
3. A deleted, reversal va ledgerni commit qiladi
4. B yangi tanlovda lotni topmaydi va rollback qiladi

- A — OK. B — Yetarli emas.
- **Kutiladi.** Bitta reversal, nol yangi allocation
- **Kod yo‘lida.** B oldin bo‘lsa quantity yoki allocation A ni to‘xtatadi. Bu tayyorlov receipt reversal, skan qaytarish boshqa yo‘l
- **Nazorat.** Birinchi qisman sarf, boshqa mos lot, boshqa master

`E:src/db/postgres_preparation_parts/create_material.rs:252-388,448-456` · `E:src/db/postgres_preparation_parts/consume.rs:8-50,63-105` · `E:migrations/postgres/0119_preparation_receipt_reversals.sql:14-35`

INV-AVAILABLE-001, INV-PREP-REQUEST-001, INV-LOT-001 · PAIR-04C1F72D4

## RACE-LINK-REVERSE-001 · Biriktirishni kutgan reversal eski mavjudlik belgilarini ishlatadi

**POTENTIAL_RISK** · PHANTOM_READ · P1 · HIGH · PG · GAP-LINK-REVERSE-001

A `OP-RAW-LINK-001` · B `OP-REVERSE-001`. Material mas’uli | Tayyorlov masteri yoki tarozi vakili.

**Boshlanish.** Oddiy assignmentga mos yangi receipt, available, reserved bo‘sh, qty=initial, transfer yo‘q. A ruxsatli boshqa xodim, B receipt egasi. RC
**Sinxronlash.** A stock FOR UPDATE va assignment INSERTdan keyin kutadi. B snapshot olganini va ayni stock lockni kutishini uchinchi kuzatuvchi tasdiqlaydi

1. B owner advisorydan keyin receipt va stock hamda EXISTSlarni bitta statementda boshlaydi
2. B hali A ning assignment va eventini ko‘rmaydi
3. A stockni o‘zgartirmasdan assignment va hodisani commit qiladi
4. B lock olgach shu SELECT snapshotida qoladi, assigned_warehouse yangi so‘rovi assignmentni tekshirmaydi
5. B eligible deb bilsa status=available predikati bilan deleted va reversal yozadi

- A — OK. B — Kutilgan conflict, amalda OK ehtimoli.
- **Kutiladi.** Bog‘langan stock tirik va reversal yo‘q, yoki reversal yutsa assignment yo‘q
- **Kod yo‘lida.** Assignment o‘chirilgan lotga ishora qilishi mumkin. Yangilangan stock versiyasi bilan kutish boshqa holat
- **Nazorat.** A oldin commit, B oldin lock, A rollback, consume va stock-editdagi yangi SELECT nazorati

`E:src/db/postgres_production_map/materials/rules.rs:194-224,402-432` · `E:src/db/postgres_preparation_parts/create_material.rs:273-388,448-456` · `E:src/db/postgres_preparation_parts/consume.rs:84-89` · `E:migrations/postgres/0119_preparation_receipt_reversals.sql:14-35`

INV-AVAILABLE-001, INV-BARCODE-001, INV-RAW-HISTORY-001 · PAIR-77C11F805

## RACE-UNLINK-ABA-001 · Eski olib tashlash yangi bog‘lamaga tegishi

**POTENTIAL_RISK** · STALE_WRITE · P1 · HIGH · PG · GAP-UNLINK-ABA-001

A `OP-RAW-UNLINK-001` · B `OP-RAW-LINK-001`. Material mas’uli.

**Boshlanish.** Bir order O, shtrix X, eski M1, available. Bir xil orderga boshqa ruxsatli M2ga biriktirish mumkin
**Sinxronlash.** A handler eski bog‘lamani topgach, guarddan oldin to‘xtaydi

1. C eski bog‘lamani olib tashlab commit qiladi
2. B O va X ni endi M2ga bog‘laydi va commit qiladi
3. A guard oladi, EXISTS O+X true, status available
4. A DELETE RETURNING faqat O+X va valid apparatus bo‘yicha M2ni o‘chiradi

- A — OK bo‘lishi mumkin. B — OK.
- **Kutiladi.** A eskirgan qaror M2ni jim bekor qilmasin
- **Kod yo‘lida.** ABA, eski UI M1ni ko‘rsatgan, yakunda M2 ham yo‘q. O+X ni doim uzish atayin talab qilinganmi aniqlansin
- **Nazorat.** B boshqa order, in_use, ayni bog‘lama takrori

`E:src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs:105-140` · `E:src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs:166-201` · `E:src/db/postgres_production_map/materials/rules.rs:226-305`

INV-BARCODE-001, INV-RAW-HISTORY-001 · PAIR-556C222C0

## RACE-STOCK-CAS-001 · Ikki ombor tuzatishi bir xil eski og‘irlikdan

**STATICALLY_PROVEN** · LOST_UPDATE · P1 · HIGH · PG · GAP-STOCK-CAS-001

A `OP-STOCK-EDIT-001` · B `OP-STOCK-EDIT-001`. Material mas’uli.

**Boshlanish.** Material ta’minotchi, bir xil scope va group, available, bir GScale lot 10 kg. A 11 va B 12 kg yuboradi
**Sinxronlash.** Ikkala forma ham 10 kgni ko‘rgan, A stock lockni oladi

1. A va B handler precheckdan o‘tadi
2. A FOR UPDATE va assignment SELECT, stock va receiptni 11 qilib hodisa bilan commit
3. B kutib 11ni oladi, hali available. Talabda oldingi kilo yoki revision yo‘q
4. B 12ni saqlaydi, receipt ham o‘zgaradi

- A — OK. B — OK.
- **Kutiladi.** Parallel tahrir aniqlansin yoki ikkinchi xodim oldingi tuzatishni ko‘rib tasdiqlasin
- **Kod yo‘lida.** Yakun 12, ikkala amalda ham OK. Audit izi saqlanishi joriy qiymatning jim almashishini to‘xtatmaydi. Oxirgi yozuvchi siyosati tasdiqlansin
- **Nazorat.** B bir xil qiymat bilan, assignment A dan keyin, nol receipt UPDATE

`E:src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs:146-234` · `E:src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs:18-127`

INV-AVAILABLE-001, INV-STOCK-REV-001 · PAIR-DB0021041

## RACE-PARTIAL-KG-001 · Qisman sarfdan keyin eski stock tahriri

**POTENTIAL_RISK** · STALE_WRITE · P1 · MEDIUM · PG · GAP-PARTIAL-KG-001

A `OP-CONSUME-001` · B `OP-STOCK-EDIT-001`. Tayyorlov masteri yoki tarozi vakili | Material mas’uli.

**Boshlanish.** Bir tayyorlov loti 10 kg, ayni warehouse va item groupga material ta’minotchi tahriri ham ruxsatli bo‘lsa. A 4 kg sarflaydi. B avvalgi 10ga asoslanib 11 yuboradi
**Sinxronlash.** B preflightdan keyin A commit

1. A stockni 6 available qiladi, allocation 4 va event yozadi
2. B stock lockdan keyin status va assignmentni tekshiradi
3. B UPDATE qty=11, receipt bo‘lmasa ham rows_affected tekshiruvsiz davom etadi
4. B correction ledgerini ko‘rish

- A — OK. B — Ikkala scope mos kelsa OK ehtimoli.
- **Kutiladi.** Qoldiq, tarix va oldingi sarf bo‘yicha farq tasdiqsiz yozilmasin
- **Kod yo‘lida.** Asl receipt 10, allocation 4, qoldiq 11 bo‘lishi mumkin. Ruxsatli correction delta hisobga olinishi kerak, fizik zarar deb tasdiqlanmadi
- **Nazorat.** To‘liq consumed rad, assignmentli rad, boshqa warehouse, aniq ruxsatli correction

`E:src/db/postgres_preparation_parts/consume.rs:63-145` · `E:src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_stock.rs:146-234` · `E:src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs:18-127` · `E:migrations/postgres/0093_preparation_master.sql:39-60`

INV-AVAILABLE-001 · PAIR-CE9D7F7C5

## RACE-MULTI-OWNER-001 · Bitta orderda ikki mas’ul master

**BUSINESS_DECISION_REQUIRED** · INCORRECT_AGGREGATE · P1 · MEDIUM · PG2 · GAP-MULTI-OWNER-001

A `OP-CONSUME-001` · B `OP-CONSUME-001`. Tayyorlov masteri yoki tarozi vakili.

**Boshlanish.** Order 100 kg, ikki qatlamga turli masterlar haqiqatan javobgar bo‘la olishi sharti. Har birida o‘z omborida yetarli material
**Sinxronlash.** Ikkalasi 100 kg bilan keladi. B orderni kutadi

1. A owner va orderni oladi, kamida bir qatlam mos. O‘z order sarfini saqlaydi
2. B order lock oladi
3. B owner+order bo‘yicha avvalgi sarfni topmaydi, mas’uliyatini tekshiradi
4. B boshqa lotdan 100 kg bo‘yicha yozishga urinadi

- A — OK. B — Scope ruxsat bersa OK.
- **Kutiladi.** UNKNOWN. Reja KG orderga bittami yoki har qatlam va master uchunmi
- **Kod yo‘lida.** Order lock parallel yozishni navbatlaydi. Partial UNIQUE owner ichida, jami 200 bo‘lishi biznesda to‘g‘rimi ochiq
- **Nazorat.** Bir master ikki so‘rov rad, mas’uliyatsiz rad, turli orderlar

`E:src/db/postgres_preparation_parts/consume.rs:8-50,126-145` · `E:migrations/postgres/0093_preparation_master.sql:23-35`

INV-PREP-REQUEST-001 · PAIR-07A39B885

## RACE-PAINT-001 · Ikkinchi hisob qabul qilinmaydi, ikki operatorga ham OK

**STATICALLY_PROVEN** · STALE_WRITE · P1 · HIGH · PG · GAP-PAINT-001

A `OP-PAINT-CLOSE-001` · B `OP-PAINT-CLOSE-001`. Aparatchi, bo‘yoqchi.

**Boshlanish.** Bir so‘rov waiting_for_boyoqchi_input, ikkala telefonda tegishli huquq bor, normalizatsiyadan keyin A va B miqdori boshqa, ikkalasi yaroqli
**Sinxronlash.** A UPDATEdan keyin commitni tut, Bni UPDATEga kirit

1. A shartli UPDATE bilan items A va completed yozib qatorni qulflaydi
2. B ayni IDda shartli UPDATEda kutadi
3. A o‘z natijasini SELECT qiladi va commit qiladi
4. RCda B sharti yangi versiyada yolg‘on, execute 0 qator, son tekshirilmaydi
5. B SELECTda A qiymatini oladi, commit va HTTP 200. V2 qaytgan qiymatni tashlab B draftini tozalaydi

- A — 200, A. B — 200, A, B natijasi emas.
- **Kutiladi.** Boshqa hisob bilan eskirgan yakunlash ziddiyatni bildirsin, bir xil input replay bo‘lsin
- **Kod yo‘lida.** Faqat A saqlanadi. Jazm bilan aytiladigan qismi ikkala javob muvaffaqiyatli va onSave draftni o‘chiradi. B niyati DBga tushmaydi
- **Nazorat.** Bir xil yakunlash, turli qiymat, commitdan so‘ng replay, topilmagan ID, A rollback

`E:src/http/handlers/returned_paint.rs:80-102` · `E:src/core/returned_paint.rs:302-315` · `E:src/db/postgres_returned_paint.rs:76-123` · `V:lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart:190-209` · `V:lib/src/features/boyoqchi/presentation/boyoqchi_astatka_screen.dart:62-72`

INV-PAINT-001 · PAIR-7B1158F5C
