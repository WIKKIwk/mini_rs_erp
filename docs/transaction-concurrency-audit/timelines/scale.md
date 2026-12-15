# Tarozi, EPC va yorliq

[O‘qish tartibi](README.md) · [SQL va guardlar](../race-conditions/scenarios.csv)

## RACE-EPC-001 · Ikki tasdiq bir xil EPCga har xil net kiritadi

**STATICALLY_PROVEN** · INCORRECT_AGGREGATE · P1 · HIGH · PG · GAP-EPC-001

A `OP-BATCH-CONFIRM-001` · B `OP-BATCH-CONFIRM-001`. Tarozi, tayyorlov operatori.

**Boshlanish.** Bitta faol batch va owner, kontekst teng, tara 0. Yangi EPC E, assignment yo‘q, brutto A 10, B 12 kg. Oddiy item
**Sinxronlash.** B ikkala lookupda ham None olgach create oldida to‘xtaydi

1. A ham yangi deb o‘qiydi, draft D10 commit
2. A submit S10 receipt va stockni yozadi, receipt_posted:GSR-E event ham commit
3. A P10 batchga yozadi
4. B draft UPSERT receiptni yana draft 12 qiladi
5. B submit S12 stockni almashtiradi, event kaliti DO NOTHING. None xato emas
6. B P12 oldingi EPC uchun true

- A — OK 10. B — OK 12 bo‘lishi mumkin.
- **Kutiladi.** Birinchi qabul yagona, turli payload rad, ledger=stock=batch
- **Kod yo‘lida.** Stock va receipt 12, kirim hodisasi va batch 10. AD AS AP BD BS BP mahalliy modelda ham bor
- **Nazorat.** Teskari tartib, bir xil vazn, deleted, boshqa assignment, B stock sarflangach yetishi

`E:crates/mini_rs_gscale_domain/src/service/recording.rs:35-116` · `E:src/db/postgres_gscale_receipt_store.rs:28-146` · `E:src/db/postgres_gscale_receipt.rs:65-142,231-248` · `E:src/db/postgres_raw_material_events.rs:235-276` · `E:src/core/rps_batch/service.rs:179-248`

INV-EPC-001, INV-STOCK-REV-001, INV-BATCH-001 · PAIR-C7637492B

## RACE-EPC-SAME-001 · Bir xil EPC va bir xil payload faol batchni to‘xtatadi

**STATICALLY_PROVEN** · PARTIAL_COMPLETION · P2 · HIGH · PG · GAP-EPC-SAME-001

A `OP-BATCH-CONFIRM-001` · B `OP-BATCH-CONFIRM-001`. Tarozi, tayyorlov operatori.

**Boshlanish.** EPC yangi, bir rol, bir xil netto, revision va batch. Ikki lifecycle reader
**Sinxronlash.** Lookupdan so‘ng ikkala D tugaydi, B submitni ushlash

1. A va B bir xil draftni UPSERT qiladi
2. A submit draftni submitted qiladi va Pga yozadi
3. B submit UPDATE WHERE status=draft hech narsa qaytarmaydi
4. B fail_batch faol batchni to‘xtatib revisionni oshiradi va historyga yozadi

- A — OK. B — SubmitFailed.
- **Kutiladi.** Bir receipt, ikki mos tasdiq bitta natija sifatida ishlashi
- **Kod yo‘lida.** Stock to‘g‘ri saqlansa ham active=false va xato tarixi paydo bo‘lishi mumkin
- **Nazorat.** B avval, birinchi rollback, boshqa payloadni aslo success qilmaslik

`E:src/db/postgres_gscale_receipt_store.rs:47-128` · `E:src/http/handlers/rps_batch.rs:254-315` · `E:src/core/rps_batch/service.rs:148-218`

INV-EPC-001, INV-STOCK-REV-001, INV-BATCH-001, INV-BATCH-HISTORY-001 · PAIR-C7637492B

## RACE-EPC-OWNER-001 · Bitta EPC ikki owner batch jurnalida

**POTENTIAL_RISK** · DUPLICATE_CREATION · P1 · MEDIUM · PG · GAP-EPC-OWNER-001

A `OP-BATCH-CONFIRM-001` · B `OP-BATCH-CONFIRM-001`. Tarozi, tayyorlov operatori.

**Boshlanish.** Ikki ruxsatli owner bir xil warehouse, item, o‘lchamlar va net. Ikkalasi ham amaldagi batchga ega, assignment yo‘q. B A ning EPCsini qayta uzata oladi
**Sinxronlash.** B request body tayyor, server lookup A commitidan so‘ng

1. A E uchun receipt, stock va batch A ni saqlaydi
2. B o‘z batch kontekstidan o‘tadi, mavjud E ni ko‘radi
3. Matchingda item, warehouse, net, width, micron, length hamda assignment maydonlari teng
4. B o‘zining bo‘sh batch ro‘yxatiga E qo‘shishga urinadi

- A — OK. B — Ega bo‘yicha boshqa guard bo‘lmasa OK.
- **Kutiladi.** Bitta jismoniy kirim boshqa batchda yangi print deb hisoblanmasin
- **Kod yo‘lida.** Stock 1, turli batch jami 2 kirim kabi ko‘rinishi mumkin. USB generatsiyasida bir xil EPC chiqishi isbotlanmagan
- **Nazorat.** Bir owner yangi batch, bir xil batch retry, boshqa net

`E:src/http/handlers/rps_batch.rs:233-293` · `E:crates/mini_rs_gscale_domain/src/service/recording.rs:35-116` · `E:src/core/rps_batch/service.rs:179-248`

INV-EPC-001, INV-STOCK-REV-001 · PAIR-C7637492B

## RACE-EPC-LOCK-001 · Stock va receiptga teskari qulf tartibi

**POTENTIAL_RISK** · DEADLOCK · P2 · HIGH · PG2 · GAP-EPC-LOCK-001

A `OP-STOCK-EDIT-001` · B `OP-BATCH-CONFIRM-001`. Material mas’uli | Tarozi, tayyorlov operatori.

**Boshlanish.** RACE-EPC dan keyingi oraliq. C birinchi submitni saqlagan, kechikkan B o‘sha EPCni qayta draft qilgan. Available, reserved bo‘sh, bir xil source_receipt_id
**Sinxronlash.** A stock UPDATEdan so‘ng to‘xtaydi. B receipt UPDATEdan so‘ng to‘xtaydi

1. A stock FOR UPDATE, assignment yo‘q, stockni tahrirlaydi
2. B receiptni draftdan submittedga o‘tkazadi, hali commit yo‘q
3. B stock FOR UPDATE A ni kutadi
4. A receipt UPDATE B ni kutadi
5. PG birini 40P01 bilan to‘xtatishi, boshqasi davom etishi mumkin

- A — Victim bo‘lsa write error, aks holda OK. B — Victim bo‘lsa submit error va batch xatosi, aks holda OK.
- **Kutiladi.** Kamida biri rollback, yarim TX natijasi yo‘q
- **Kod yo‘lida.** A va B birga abadiy kutmaydi. Oldin commit qilingan draft va keyingi fail_batch alohida. Real lock sikli laboratoriyada tekshiriladi
- **Nazorat.** A yoki B victim, oldin soft delete, javob yo‘qolishi

`E:src/db/postgres_gscale_receipt_store_parts/update_stock_entry.rs:18-120` · `E:src/db/postgres_gscale_receipt_store.rs:47-69,104-145` · `E:src/db/postgres_gscale_receipt.rs:65-74`

INV-EPC-001, INV-STOCK-REV-001 · PAIR-9BA713313

## RACE-RPS-LOST-001 · Ikki service bir egadagi ikki turli EPCni yozadi

**POTENTIAL_RISK** · LOST_UPDATE · P1 · HIGH · PG2 · GAP-RPS-LOST-001

A `OP-BATCH-CONFIRM-001` · B `OP-BATCH-CONFIRM-001`. Tarozi, tayyorlov operatori.

**Boshlanish.** Bitta DBga alohida RpsBatchService, ayni batch, turli E1 va E2. Ikkala receipt allaqachon yozilgan
**Sinxronlash.** Ikkala record_print get bir xil ro‘yxatni o‘qigach putlarni ketma-ket bo‘shatish

1. A va B mustaqil mutation_lock bilan eski X oladi
2. A X+E1 ni owner orqali UPSERT va commit
3. B X+E2 ni revision predikatisiz UPSERT va commit
4. Ikkalasi true

- A — OK. B — OK bo‘lishi mumkin.
- **Kutiladi.** Batch X+E1+E2 va ikkita stock
- **Kod yo‘lida.** Batch X+E2, E1 kirimi mavjud. Bitta AppState da mutex getdan putgacha himoya qiladi. Deploy topologiyasi UNKNOWN
- **Nazorat.** Bitta process nazorati, bir xil EPC, yangi batch

`E:src/core/rps_batch/service.rs:16-32,179-218` · `E:src/db/postgres_rps_batch.rs:20-83,219-235,260-289`

INV-BATCH-001 · PAIR-C7637492B

## RACE-RPS-STOP-001 · Eski snapshot to‘xtagan batchni tiriltiradi

**POTENTIAL_RISK** · STALE_WRITE · P1 · HIGH · PG2 · GAP-RPS-STOP-001

A `OP-BATCH-STOP-001` · B `OP-BATCH-CONFIRM-001`. Tarozi, tayyorlov operatori.

**Boshlanish.** Mustaqil service, active X r, B confirm stockni yozgan
**Sinxronlash.** B record_printda active X ni o‘qigach to‘xtaydi

1. A stop expected rni tekshiradi
2. A current va history inactive r+1 qilib commit
3. B lokal nusxasiga E ni qo‘shadi, active bo‘lgani uchun oddiy putni tanlaydi
4. B eski r bilan UPSERT

- A — OK. B — OK bo‘lishi mumkin.
- **Kutiladi.** Stopdan so‘ng current inactive, historyda kechikkan EPC hisoblangan yoki aniq rad
- **Kod yo‘lida.** Current active, history inactive bo‘lishi mumkin. Bir nusxadagi lifecycle write guard holatni to‘sadi
- **Nazorat.** Bitta service, yangi batch Bdan oldin yaratilgan, eskirgan stop

`E:src/core/rps_batch/service.rs:88-112,179-248` · `E:src/db/postgres_rps_batch.rs:20-83,219-235,260-289`

INV-BATCH-001, INV-BATCH-HISTORY-001 · PAIR-DE82C0DA1

## RACE-PRINT-GAP-001 · Yorliq chiqarish va tasdiqlash orasida Stop

**STATICALLY_PROVEN** · PARTIAL_COMPLETION · P2 · HIGH · PG · GAP-PRINT-GAP-001

A `OP-BATCH-STOP-001` · B `OP-BATCH-CONFIRM-001`. Tarozi, tayyorlov operatori.

**Boshlanish.** R379 prepare yangi shtrix bilan tugagan, tashqi chop etilgan, R380 yuborilmagan
**Sinxronlash.** Fake qurilma chiqishida Bni ushlash

1. Prepare qaytganda read guard tugaydi
2. A stop write guard, inactive va history commit
3. B R380 read guard oladi, inactive batchni ko‘radi
4. B record_confirmed ga yetmaydi

- A — OK. B — BatchNotActive.
- **Kutiladi.** Tasdiqsiz label hisobga olinmasin va qayta topilsin
- **Kod yo‘lida.** Yorliq fizik mavjud, shu EPC uchun receipt yo‘q. Eski so‘rov o‘z-o‘zidan saqlanmaydi
- **Nazorat.** A tara o‘zgartirishi, USB xatosi, confirm commitidan keyingi uzilish

`E:src/http/handlers/rps_batch.rs:199-259` · `E:src/core/rps_batch/service.rs:88-112,220-248`

INV-BATCH-001 · PAIR-DE82C0DA1
