# Natija, jurnal va tarix

[O‘qish tartibi](README.md) · [SQL va guardlar](../race-conditions/scenarios.csv)

## RACE-OUTPUT-001 · Bir Rezka natijasi bir vaqtda ikki marta

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-OUTPUT-001

A `OP-OUTPUT-001` · B `OP-OUTPUT-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Active Rezka, bitta cycle, bir xil revision va yangi frame 1
**Sinxronlash.** Ikkalasi expected_session_id va revisionni oldindan olgan

1. A order va apparatni qulflaydi, joriy revisionni tekshiradi
2. A frame, progress, event, session revision r+1 bilan commit
3. B lockdan so‘ng joriy payloadni o‘qiydi
4. B eski r bilan rollback

- A — OK. B — RezkaOutputCycleConflict.
- **Kutiladi.** Bitta ishlab chiqarilgan batch
- **Kod yo‘lida.** Keyin qayta tayyorlangan so‘rov uchun boshqa natija mumkin. Recorded slot input solishtiriladi
- **Nazorat.** A rollback, bir xil input replay, boshqa cycle

`E:src/core/production_map/queue/execution.rs:308-314` · `E:src/core/production_map/queue/execution_parts/queue_action_intent.rs:305-310` · `E:src/db/postgres_production_map_parts/apply_queue_progress_tx.rs:158-181` · `E:src/core/production_map/progress_session/rezka_output_report.rs:20-104`

INV-OUTPUT-001, INV-SESSION-001, INV-HISTORY-001 · PAIR-2A09FB3DF

## RACE-JOURNAL-001 · Qatlam jurnalida parallel o‘lchov

**PROTECTED** · LOST_UPDATE · P1 · HIGH · PG2 · GAP-JOURNAL-001

A `OP-LAYER-JOURNAL-001` · B `OP-LAYER-JOURNAL-001`. Aparatchi.

**Boshlanish.** Ochiq S, mounted roll X, layer 1 revision 5, counter 100. A 110, B 120, bir xil vakolatli actor
**Sinxronlash.** Ikkala markda expected=5

1. A order va apparat lock, last=5. A revision 6 insert va commit
2. B lockdan so‘ng journalni SELECT qiladi
3. B revision 6ni ko‘rib counter boshqa ekanini aniqlaydi
4. B yozmasdan qaytadi

- A — OK. B — Correction conflict.
- **Kutiladi.** Bitta rev 6, counter 110
- **Kod yo‘lida.** Aynan bir xil counter, barcode va actor bo‘lsa mavjud journal OK. Keyingi revision ham saqlanib qoladi
- **Nazorat.** B boshqa actor, ayni qiymat, counter orqaga

`E:src/db/postgres_production_map/layer_roll_readings.rs:310-406` · `E:migrations/postgres/0217_layer_roll_readings.sql:2-22`

INV-LAYER-001, INV-SESSION-001 · PAIR-BA9C5FB2F

## RACE-HISTORY-001 · Reprint tasdig‘i tarixga ikki marta tushishi

**STATICALLY_PROVEN** · DUPLICATE_CREATION · P2 · HIGH · PG · GAP-HISTORY-001

A `OP-STOCK-PRINT-001` · B `OP-STOCK-PRINT-001`. Material mas’uli.

**Boshlanish.** Engine faol, bitta bosilgan yorliq, bir xil yaroqli reprint_id, stock saqlangan
**Sinxronlash.** A va B stockni o‘qiganidan keyin ikkala record_event

1. A tasodifiy e1 bilan INSERT, autocommit
2. B ayni idempotency_key bilan boshqa e2ni yaratadi
3. UNIQUE faqat event_id uchun, e2 alohida commit
4. Ikkala handler ham tasdiqlaydi

- A — OK. B — OK.
- **Kutiladi.** Bitta reprint uchun bitta mantiqiy tasdiq
- **Kod yo‘lida.** Ikki label_reprinted hodisasi bitta reprint_id bilan mumkin. Tasdiqning o‘zi qog‘oz chiqarmaydi
- **Nazorat.** Boshqa bosish boshqa ID, xuddi shu ID boshqa barcode, audit write xatosi

`E:src/http/handlers/admin/production_maps/raw_material_reprint.rs:84-101,187-230` · `E:src/db/postgres_engine.rs:45-61,98-104` · `E:migrations/postgres/0001_mini_erp_foundation.sql:966-979`

INV-STOCK-PRINT-001 · PAIR-DFB5F3C11

## RACE-REOPEN-MARK-001 · Reopen va eski sessiya uchun yangi jurnal

**PROTECTED** · STALE_WRITE · P1 · MEDIUM · PG2 · GAP-REOPEN-MARK-001

A `OP-REOPEN-001` · B `OP-LAYER-JOURNAL-001`. Aparatchi, Rezka masteri | Aparatchi.

**Boshlanish.** Layer yo‘li bor yopilgan S. Reopen preview ruxsatli bo‘lgan fixture, B yangi revision uchun S ni saqlagan
**Sinxronlash.** Bni journal_tx dan oldin ushlash

1. A order va M ostida yangi continuation S2ni yaratadi, commit
2. B lock oladi, faqat ochiq executionni o‘qiydi
3. B uchun S joriy emas, saqlangan revision ham yo‘q
4. B xato bilan qaytadi

- A — Mos fixtureda OK. B — Stale yoki oldingi scope rad.
- **Kutiladi.** Yangi eski mark yo‘q, S2ga o‘zidan o‘zi ko‘chmaydi
- **Kod yo‘lida.** Bir xil avvalgi kuzatuv replayi faqat o‘qishi mumkin. Muayyan bosqich ikkala ruxsatga ham mosligi tekshirilsin
- **Nazorat.** Oldin yozilgan kuzatuv, history scope, yangi session mark

`E:src/db/postgres_production_map/reactivation_parts/preview.rs:109-121,176-189` · `E:src/db/postgres_production_map/layer_roll_readings.rs:252-295,312-356`

INV-SESSION-001, INV-LAYER-001 · PAIR-EFE7D9B16

## RACE-RECLOSE-REPLAY-001 · Reclose bilan eski Reopen qayta keladi

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG2 · GAP-RECLOSE-REPLAY-001

A `OP-RECLOSE-001` · B `OP-REOPEN-001`. Aparatchi, Rezka masteri.

**Boshlanish.** R token bilan continuation yaratilgan. A mos qayta yopish. B o‘sha actor va eski R
**Sinxronlash.** Bni receipt o‘qishidan oldin ushlash

1. A order va apparatus ostida last va workedni tekshiradi
2. A reactivation-reclose:R ni yozadi va commit qiladi
3. B reactivation:R ni topadi, scope mos
4. B boshqa continuation ochmaydi

- A — OK. B — Avval bajarilganiga OK.
- **Kutiladi.** Yopiq holat saqlanadi
- **Kod yo‘lida.** OK joriy holat ochiq degani emas. Ikkala receipt saqlanadi
- **Nazorat.** A dan oldin B, token boshqa, keyingi haqiqiy Reopen

`E:src/db/postgres_production_map/reactivation/reclose.rs:13-128,177-218` · `E:src/db/postgres_production_map/reactivation_parts/preview.rs:27-80`

INV-HISTORY-001, INV-SESSION-001 · PAIR-9A8F0175B

## RACE-FIRST-NOTE-001 · Hali yaratilmagan izohga ikki yozuvchi

**PROTECTED** · DUPLICATE_CREATION · P2 · HIGH · PG2 · GAP-FIRST-NOTE-001

A `OP-ORDER-NOTE-001` · B `OP-ORDER-NOTE-001`. Tayyorlov, inventar muharriri.

**Boshlanish.** Order ikkala sessiya jurnalida ko‘rinadi, note yo‘q, har ikkisi expected 0
**Sinxronlash.** A advisory olgach B boshlanadi

1. A SELECT bo‘sh, revision 0 deb oladi
2. B ayni order advisoryda kutadi
3. A INSERT revision 1 va commit
4. B rowni yangi SELECT bilan ko‘radi, 0 mos emas

- A — OK. B — Conflict.
- **Kutiladi.** Bitta note, revision 1
- **Kod yo‘lida.** Yo‘q satrda FOR UPDATE himoya bermaydi, advisory avval ishlaydi
- **Nazorat.** A rollback, boshqa order, ikki existing edit

`E:src/db/postgres_preparation/production_notes.rs:13-56` · `E:migrations/postgres/0198_preparation_production_order_notes.sql:6`

INV-NOTE-001 · PAIR-DB154B23C

## RACE-LAYER-FINISH-001 · Yangi ochiq qatlam bilan yakun

**PROTECTED** · CHECK_THEN_ACT · P1 · HIGH · PG2 · GAP-LAYER-FINISH-001

A `OP-LAYER-JOURNAL-001` · B `OP-FINISH-001`. Aparatchi | Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Laminatsiyada active session, oxirgi qatlam oldin yopiq, yangi mos shtrix mavjud
**Sinxronlash.** B oldindan tayyor, A mount commitidan keyin order lock olsin

1. A current session va roll bilan yangi mounted satrni yozadi
2. B queue va materialni TXda o‘zgartirishga urinadi
3. Session status UPDATE completedda trigger latest per layer barcode borligini ko‘radi
4. 23514 yoki avvalgi guard, butun B qaytadi

- A — OK. B — Xato.
- **Kutiladi.** Qatlam yopilmasdan completed va chiqim saqlanmaydi
- **Kod yo‘lida.** Teskari tartibda A current active shartiga tushmaydi. Trigger faqat UPDATEda
- **Nazorat.** Oldin qatlamni yopish, ikki layer, approval

`E:src/db/postgres_production_map/layer_roll_readings.rs:312-405` · `E:src/db/postgres_production_map/progress/helpers.rs:128-145` · `E:migrations/postgres/0217_layer_roll_readings.sql:24-41`

INV-LAYER-001, INV-SESSION-001 · PAIR-7D213C190

## RACE-OUTPUT-RETRY-001 · Siklsiz RollComplete javobdan keyin qayta yuboriladi

**POTENTIAL_RISK** · DUPLICATE_CREATION · P1 · MEDIUM · PG · GAP-OUTPUT-RETRY-001

A `OP-OUTPUT-001` · B `OP-OUTPUT-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Rezka active, bir chiqim, saved yo‘q, record_frame_index yo‘q, cycle va epoch bo‘sh. Yangi outputga yetadigan input. Eski yoki alternativ mijoz
**Sinxronlash.** A commitdan keyin javobni yutish. B aynan o‘sha bodyni qayta parse qiladi

1. A RollComplete, batch va yangi cycle bilan commit, state in_progress qoladi
2. B handlerda bo‘sh epochdan o‘tadi
3. Sessionning yangi revisioni serverda qayta olinadi, saved bo‘shligi sabab cycle bo‘sh bo‘lishi mumkin
4. Yangi event va batch bilan ikkinchi chiqimga urinadi

- A — Committed, javob yo‘q. B — Boshqa limitlar ruxsat bersa OK ehtimoli.
- **Kutiladi.** Bir fizik natijaga bir chiqim
- **Kod yo‘lida.** Duplicate ehtimoli. Haqiqiy mobil cycle beradi yoki boshqa input cheklovi bor yo‘llarni ajrating
- **Nazorat.** Yaroqli yangi sikl, oldingi cycle rad, recorded frame, Finish bilan yopish

`E:src/http/handlers/admin/production_maps/queue_action_request.rs:91-101` · `E:src/http/handlers/admin/production_maps/queue_actions.rs:80-92` · `E:src/core/production_map/queue/state.rs:139-150` · `E:src/core/production_map/queue/execution.rs:308-314` · `E:src/core/production_map/progress_session/rezka_output_report.rs:20-63` · `E:src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs:454-473`

INV-OUTPUT-001, INV-SESSION-001, INV-HISTORY-001 · PAIR-2A09FB3DF

## RACE-LAM-001 · Oddiy laminatsiya hisobotini javob yo‘qolgach takrorlash

**STATICALLY_PROVEN** · DUPLICATE_CREATION · P1 · HIGH · PG · GAP-LAM-001

A `OP-LAM-001` · B `OP-LAM-001`. Bosma, laminatsiya, Rezka operatori.

**Boshlanish.** Boshlangan laminatsiya, ruxsat saqlanadi, muzlatilmagan, layers va shift yo‘q. Oddiy hisobot, misol uchun chiqindi 0, yangi niyat bo‘lmagan. Entropy farqli
**Sinxronlash.** A commitdan keyin javobni tashla, o‘sha tanani qaytar

1. A mahalliy guardda avvalgi to yoki startni oladi, yangi ID1 oladi
2. A order va apparat lock, joriy anchor mos, report saqlanadi va commit
3. B ham shu tanadan yangi ID2 yasaydi, from=oldingi to, end katta yoki teng
4. B joriy anchorga mos. ON CONFLICT faqat report_idga, ikki xil ID saqlanadi

- A — Commit, javob yo‘q. B — OK, yangi interval.
- **Kutiladi.** Takror uzatilganda bitta hisobot, ongli yangi hisobotda ikki interval
- **Kod yo‘lida.** Ikkita hisobot saqlanishi mumkin. Musbat chiqindida waste request ham report_idga bog‘liq, jismoniy chiqindi ikki marta hisoblangan deb olinmadi. V2 laminate integrated oqimi non-null natija bilan qaytadi. Oddiy endpoint qabul qiladi, faol laminate ekranidan shu yuborish isbotlanmagan
- **Nazorat.** Bir soniya, boshqa soniya, musbat chiqindi, boshqa actor, ziddiyatli input, integrated LAM-SHIFT

`E:src/http/handlers/admin/production_maps/astatka.rs:260-282,310-338` · `E:src/core/production_map/astatka/service.rs:60-114` · `E:src/db/postgres_production_map/stage_execution.rs:134-203` · `E:src/db/postgres_production_map/astatka/helpers.rs:112-148` · `E:src/db/postgres_production_map/waste.rs:62-94` · `E:migrations/postgres/0040_laminatsiya_astatka_reports.sql:1-27` · `V:lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:2806-2812,2862-2875` · `V:lib/src/features/production/presentation/orders/worker/layer_remainders.dart:5-21,165-181,271-298` · `V:lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:417-438`

INV-REPORT-001, INV-WASTE-001 · PAIR-DE1BA9CA3
