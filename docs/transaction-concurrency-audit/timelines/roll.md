# Rulon va WIP

[O‘qish tartibi](README.md) · [SQL va guardlar](../race-conditions/scenarios.csv)

## RACE-QR-001 · Ikki xodim ayni QRni skan qiladi

**PROTECTED** · CHECK_THEN_ACT · P1 · HIGH · PG2 · GAP-QR-001

A `OP-START-001` · B `OP-START-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** QR lookup ikkala mijozda waiting, O uchun ruxsatli muqobil M1,M2. A QR, B batch_id yuboradi
**Sinxronlash.** Lookupdan keyin ikkala yozuv rejalangan, A order lockni oladi

1. Lookup hech narsani band qilmaydi
2. A batch FOR UPDATE, waiting va route mos
3. B shu order yoki batchda kutadi
4. A in_use va S1ga egalikni commit qiladi
5. B owner M1,S1ni ko‘radi, o‘zining M2,S2si emas, abort

- A — OK. B — ProgressBatchNotAccepted yoki ertaroq rad.
- **Kutiladi.** Bitta egasi va claim
- **Kod yo‘lida.** Partial UNIQUE sessionlar orasida yetarli emas, asosiy dalil batch qayta o‘qilishi
- **Nazorat.** Turli QR va bir xil orderning boshqa ruxsatli kirimi

`E:src/core/production_map/service_parts/resolve_canonical_apparatus.rs:125-162` · `E:src/db/postgres_production_map/stage_execution.rs:351-384` · `E:migrations/postgres/0184_scanned_wip_inputs.sql:25-28`

INV-WIP-001, INV-CLAIM-001 · PAIR-10C393C2E

## RACE-TWO-SESSIONS-001 · Bir opening ruloni ikkita sessiyaga

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-TWO-SESSIONS-001

A `OP-START-001` · B `OP-MERGE-001`. Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Bir order, ikki mos stage candidate, opening B waiting. Ikkinchi session allaqachon boshqa kirim bilan active
**Sinxronlash.** Bning yangi input tanlovi tugagach A commit

1. A opening satrini status bilan o‘zgartiradi
2. A ta’sirlangan satr 1 bo‘lgach commit
3. B oldingi session hamda joriy kirimini bloklaydi
4. B candidate Bni FOR UPDATE oladi, waiting emas
5. B qaytadi va yangi link saqlanmaydi

- A — OK. B — MergeInputNotAccepted yoki oldin rad.
- **Kutiladi.** Opening faqat bitta sessionga tegishli
- **Kod yo‘lida.** Bir xil slotni qayta olishning maxsus shartlarini boshqa sessionga tatbiq etib bo‘lmaydi
- **Nazorat.** A rollback, ikki xil yangi kirim, eski Merge

`E:src/db/postgres_production_map/queue/helpers.rs:143-174,234-283` · `E:src/db/postgres_production_map/opening_wip_helpers_parts/update_opening_wip_batch_tx.rs:1-44`

INV-OPENING-001, INV-CLAIM-001 · PAIR-193940FF3

## RACE-DOUBLE-CONSUME-001 · Bitta rulon ikki marta sarflanadi

**PROTECTED** · DOUBLE_CONSUMPTION · P1 · HIGH · PG · GAP-DOUBLE-CONSUME-001

A `OP-CONSUME-001` · B `OP-CONSUME-001`. Tayyorlov masteri yoki tarozi vakili.

**Boshlanish.** Bir master va O, 10 kg lot, talab 10. B boshqa request_id, o‘zgarmagan KG
**Sinxronlash.** A owner advisory olgan, B shu ownerda kutadi

1. A orderni FOR UPDATE oladi, oldingi consumption yo‘q
2. A lot, status, allocation va receiptni birga yozadi
3. B begin ownerda kutadi
4. A commit
5. B yangi key bilan eski consumptionni ko‘radi va sarfdan oldin to‘xtaydi

- A — OK. B — Conflict. Bir xil request va payload bo‘lsa avvalgi natija.
- **Kutiladi.** Samarali qoldiq nol, 10 kg bitta allocation
- **Kod yo‘lida.** Owner va orderga bitta sarf. Boshqa master alohida tekshiriladi
- **Nazorat.** A abort, ikki master, qisman qoldiq

`E:src/db/postgres_preparation_parts/consume.rs:7-51,77-149` · `E:src/db/postgres_preparation_parts/list_responsibilities.rs:286-308` · `E:migrations/postgres/0093_preparation_master.sql:23-54`

INV-PREP-REQUEST-001, INV-ALLOCATION-001, INV-AVAILABLE-001 · PAIR-07A39B885

## RACE-CONSUME-RETURN-001 · WIP ishlatilishi va skanni qaytarish

**PROTECTED** · DOUBLE_CONSUMPTION · P1 · HIGH · PG2 · GAP-CONSUME-RETURN-001

A `OP-FINISH-001` · B `OP-SCAN-RETURN-001`. Aparatchi, Rezka masteri, Brigader doirasida | Aparatchi.

**Boshlanish.** S active, bir scan, hali ish qilinmagan. B oldindan return_token olgan. A tegishli kirimdan yakun qiladi
**Sinxronlash.** B token tayyor, A order lock olgan

1. A owner, progress va yakunni yozadi
2. B shu orderda kutadi
3. A commit
4. B history_tx va projectni qaytadan chaqiradi
5. Consumed yoki session_changed bloklaydi, oldingi token yaramaydi

- A — OK. B — Rad.
- **Kutiladi.** Yakunlangan ishning kirimi waitingga qaytmaydi
- **Kod yo‘lida.** Material-only dalil va oxirgi link uchun can_finish ham tekshiriladi
- **Nazorat.** B oldin qaytarsa oxirgi link yopiladi, A eski queue bilan rad. Ko‘p link alohida

`E:src/db/postgres_production_map/scanned_wip.rs:286-334,397-478` · `E:src/db/postgres_production_map/scanned_wip_parts/operations.rs:20-92`

INV-SESSION-001, INV-WIP-001, INV-PROGRESS-001 · PAIR-C199E7159

## RACE-SPLIT-CONSUME-001 · Split va tayyorlov sarfi bir lotda

**PROTECTED** · DOUBLE_CONSUMPTION · P1 · MEDIUM · PG · GAP-SPLIT-CONSUME-001

A `OP-SPLIT-001` · B `OP-CONSUME-001`. Rezka yoki tayyorlov ishchisi | Tayyorlov masteri yoki tarozi vakili.

**Boshlanish.** Ikkala scopega ham mos keladigan bitta available lot, boshqa eligible stock yo‘q. Childlar boshqa ID. B eski parentni tanlagan
**Sinxronlash.** B lot SELECTi Aning stock qulfida kutadi, boshqa lock kesishmasin

1. A parent FOR UPDATE va splittable, revision, o‘lchovni tekshiradi
2. B FOR UPDATE OF s kutadi
3. A parent qty=0 consumed, children, split va eventlar COMMIT
4. B statement avvalgi satrga shartni qayta tatbiq qiladi, parent mos emas
5. Yetarli lot topilmasa B rollback

- A — OK. B — Insufficient yoki yangi SELECTda yaroqli childlardan to‘g‘ri sarf.
- **Kutiladi.** Parentni ikki marta ishlatmaslik
- **Kod yo‘lida.** B oldin qisman sarflasa A expected_kg yoki revision mos emas. Bir xil scope bo‘lmasa yo‘llardan biri ertaroq rad
- **Nazorat.** Childlar keyingi alohida so‘rovda, issue bilan farq

`E:src/db/postgres_raw_material_split.rs:320-432,465-596` · `E:src/db/postgres_preparation_parts/consume.rs:58-129` · `E:migrations/postgres/0097_raw_material_split.sql:12-48`

INV-AVAILABLE-001, INV-BARCODE-001 · PAIR-9334EFFE0

## RACE-MERGE-SPLIT-001 · Queue Merge va raw Split kalitlarini solishtirish

**PROTECTED** · DISJOINT_KEYS · P3 · HIGH · PG · GAP-MERGE-SPLIT-001

A `OP-MERGE-001` · B `OP-SPLIT-001`. Aparatchi, Rezka masteri, Brigader doirasida | Rezka yoki tayyorlov ishchisi.

**Boshlanish.** Bir xil yozuvga o‘xshash QR, alohida raw parent va mos WIP. Orada qo‘shimcha assignment yo‘q
**Sinxronlash.** Ikkala validatsiya o‘z manbasini topganidan keyin

1. A session va progress yoki opening batchni FOR UPDATE oladi
2. B alohida raw stock ota satrini oladi
3. A yangi WIPni biriktiradi
4. B raw parentni nol qilib bolalarni yozadi
5. Mos kelgan ikki mustaqil transaction turli kalitlarda tugaydi

- A — Yaroqli WIP bo‘lsa OK. B — Yaroqli raw bo‘lsa OK.
- **Kutiladi.** Bitta fizik manba ekanligi faqat QR matnidan kelib chiqmaydi
- **Kod yo‘lida.** Bevosita umumiy stock satri aniqlanmadi. A uchun faqat raw barcode berilsa WIP sifatida ruxsat bo‘lmasligi kerak
- **Nazorat.** Mergerga faqat raw, splitga faqat WIP. Boshqa assignment bo‘lsa alohida kuzatish

`E:src/db/postgres_production_map/queue/helpers.rs:182-283` · `E:src/db/postgres_raw_material_split.rs:327-387`

INV-WIP-001, INV-SPLIT-001 · Kalitlar alohida

## RACE-ROLLBACK-NEXT-001 · Reopen va keyingi ishlov

**PROTECTED** · STALE_READ · P1 · HIGH · PG2 · GAP-ROLLBACK-NEXT-001

A `OP-REOPEN-001` · B `OP-WIP-RECEIVE-001`. Aparatchi, Rezka masteri | Ombor qabuli, ishlab chiqarish egasi.

**Boshlanish.** Rezka chiqimi waiting, ombor qabuliga yaroqli, locked paddon yo‘q. A oldin preview olgan
**Sinxronlash.** A preview rollback va execute orasida Bni commit qildirish

1. A preview bandlik qoldirmaydi
2. B order, apparatlar va WIP FOR UPDATE oladi, expectedni tekshiradi
3. B kirim va finished stockni commit qiladi
4. A execute yana prepare qiladi, output receipt yoki status o‘zgargan
5. A source_not_free yoki stale_target bilan chiqadi

- A — Rad. B — OK.
- **Kutiladi.** Qabul qilingan mahsulot qayta bo‘shamaydi
- **Kod yo‘lida.** Reactivation eski preview bilan keyingi egani bekor qilmaydi. Laminatsiyada oldingi output emas, input davom etadi
- **Nazorat.** Paddon avval qulflansa, B rollback, boshqa order

`E:src/db/postgres_production_map/reactivation_parts/prepare.rs:225-260` · `E:src/db/postgres_production_map/reactivation_parts/preview.rs:49-106` · `E:src/db/postgres_production_map/warehouse_wip.rs:87-131`

INV-WIP-001 · PAIR-2F900A0E4

## RACE-CANCEL-MATERIAL-001 · Start bekori va materialning boshqa ishlatilishi

**PROTECTED** · STALE_WRITE · P1 · MEDIUM · PG2 · GAP-CANCEL-MATERIAL-001

A `OP-CANCEL-001` · B `OP-WORKER-USE-001`. Aparatchi, Rezka masteri | Aparatchi.

**Boshlanish.** S ishlatilmagan Start, qaytariladigan resurslar bor. B shu sessiyaga qo‘shimcha material kiritishga vakolatli
**Sinxronlash.** Bning muvaffaqiyatli material va assignment o‘zgarishidan oldin A eski token olgan

1. A tokenni ko‘radi
2. B order va M lock, worker materialni bog‘laydi, session va voqeani commit qiladi
3. A Sni oladi, checkpoint ro‘yxati va oxirgi material dalilini tekshiradi
4. Assignment yoki oldingi resurs farqlansa restorega kirmaydi

- A — Rad. B — Yaroqli bo‘lsa OK.
- **Kutiladi.** Keyingi ish yoki material saqlanadi
- **Kod yo‘lida.** Boshqa order uchun allaqachon in_use shtrixga claim darhol rad ham bo‘lishi mumkin
- **Nazorat.** Sof Cancel bo‘lsa stock qaytsin, keyingi yangi claim saqlansin

`E:src/db/postgres_production_map/cancel_start.rs:236-292` · `E:src/db/postgres_production_map/cancel_start/checkpoint.rs:35-86` · `E:src/db/postgres_production_map/worker_material_use.rs:70-179`

INV-MATERIAL-001, INV-SESSION-001 · PAIR-7FC69C250

## RACE-SCAN-TOKEN-001 · Ayni claimni ikki marta qaytarish

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-SCAN-TOKEN-001

A `OP-SCAN-RETURN-001` · B `OP-SCAN-RETURN-001`. Aparatchi.

**Boshlanish.** Ishlatilmagan, qaytarishga ruxsatli batch va bir actor uchun ayni token. Sessionda yana bitta kirim bor
**Sinxronlash.** A claimni qaytargach commitdan oldin B boshlasin

1. A order va apparat ostida tarix va projection tekshiradi
2. A stock yoki WIPni qaytarib boshqa inputni kerak bo‘lsa tanlaydi, claimda return_token saqlanadi
3. B lockdan keyin token va batch orqali receiptni o‘qiydi
4. Order, apparat, stage, session va worker teng. Qayta yozmaydi

- A — OK. B — OK.
- **Kutiladi.** Bir marta ozod etish
- **Kod yo‘lida.** Receipt topilmasa active claim va token qayta tekshiriladi. Yangi claim bo‘lsa eski replay uni uzmasin
- **Nazorat.** Boshqa worker, oxirgi roll, keyin qayta skan

`E:src/db/postgres_production_map/scanned_wip_parts/operations.rs:20-80,128-169` · `E:migrations/postgres/0184_scanned_wip_inputs.sql:3-28`

INV-WIP-001, INV-CLAIM-001 · PAIR-775FD2BB9
