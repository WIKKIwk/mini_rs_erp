# Harakat, chiqindi va bichim

[O‘qish tartibi](README.md) · [SQL va guardlar](../race-conditions/scenarios.csv)

## RACE-TRANSFER-001 · Xomashyo jo‘natilishi va bekori

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG2 · GAP-TRANSFER-001

A `OP-TRANSFER-DISPATCH-001` · B `OP-TRANSFER-CANCEL-001`. Tayyorlov yoki zaxira vakili.

**Boshlanish.** Approved, jo‘natuvchi vakolatli, xomashyo liniyasi, turli harakat kalitlari, ichki avtomatik yo‘l emas
**Sinxronlash.** A transfer_for_update_tx olganidan so‘ng B boshlansin

1. A identity, holat va assetlarni tekshiradi
2. B boshqa key advisorydan o‘tib transfer satrida kutadi
3. A dispatch va in_transitni commit qiladi
4. B yangi statusda cancelga ruxsat yo‘qligini ko‘radi

- A — OK. B — InvalidTransition.
- **Kutiladi.** Bir jo‘natma, rezerv noto‘g‘ri bo‘shatilmaydi
- **Kod yo‘lida.** Receive faqat in_transitda. Cancelga ayni shu holatda ruxsat yo‘q
- **Nazorat.** B oldin, ikki Receive, ichki approve, key boshqa transferga ishlatilgan

`E:src/db/postgres_inventory_movements_impl_parts/part_03.rs:3-93,110-159`

INV-TRANSFER-001, INV-TRANSFER-STOCK-001 · PAIR-9D81E0152

## RACE-LINK-001 · Material so‘rovida rozilik va bekor

**PROTECTED** · STALE_READ · P2 · HIGH · PG2 · GAP-LINK-001

A `OP-LINK-APPROVE-001` · B `OP-LINK-CANCEL-001`. Aparatchi, material mas’uli.

**Boshlanish.** Pending request L. A vakolatli, B so‘rov egasi
**Sinxronlash.** A initial get tugagach B cancel

1. B load_tx ostida pendingni cancelled va revision bilan saqlaydi
2. A order va apparatni lock qiladi
3. A load_tx qayta o‘qiydi va nonpendingni qaytaradi
4. A hech narsa biriktirmaydi

- A — Cancelled obyekt yoki oldinroq rad. B — OK.
- **Kutiladi.** Bekor, yangi assignment yo‘q
- **Kod yo‘lida.** HTTP OKning o‘zi approved degani emas. Qaytgan status kerak
- **Nazorat.** A oldin, parallel reconcile, tanlov eskirgan

`E:src/db/postgres_production_map/material_link_requests.rs:220-252,284-314`

INV-LINK-001 · PAIR-2BA4B8DB3

## RACE-BIN-001 · Bir siklni ikki tarozi qabul qiladi

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-BIN-001

A `OP-BIN-RECEIVE-001` · B `OP-BIN-RECEIVE-001`. Qabul qiluvchi.

**Boshlanish.** Tasdiqlangan warehouse, sikl C, expected mos. A va B brutto boshqa, ikkalasida zarur izoh bor
**Sinxronlash.** A apparat va idish advisory olgach B urinishni boshlaydi

1. A net, tara va tolerance, siklni muhrlash, receipt va kredit bilan commit
2. B lockdan keyin cycle ni yangidan oladi
3. B receipt gross farqli, conflict

- A — OK. B — Conflict.
- **Kutiladi.** Bitta qabul, bitta kredit
- **Kod yo‘lida.** Aynan mos gross, source, note, actor va warehouse bilan qayta o‘qish mumkin
- **Nazorat.** Ikki xil odam, o‘sha actor ayni qiymat, reset, yangi gross

`E:src/db/postgres_waste_bins.rs:542-617` · `E:migrations/postgres/0208_waste_bins.sql:30-36` · `E:migrations/postgres/0210_waste_warehouses.sql:7`

INV-CYCLE-001, INV-CREDIT-001 · PAIR-87C189BB1

## RACE-CUT-001 · Bir rolli bichim yakuni ikki telefon orqali

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-CUT-001

A `OP-CUT-FINISH-001` · B `OP-CUT-FINISH-001`. Tayyorlov ishchisi.

**Boshlanish.** Bitta team, bitta worker va job r, rolls bilan haqiqiy finish. Birinchi juftda ayni request_id va payload
**Sinxronlash.** A team guard oldi, B kutadi

1. A joriy job, revision va actionni tekshiradi
2. A rolls, status va revision+1, command, barcode eventini yozadi va commit qiladi
3. B eski eventni request_id bilan topadi, recorded_rolls olib tashlab inputni solishtiradi
4. B joriy job va avvalgi label_barcode bilan qaytadi

- A — OK. B — Replay OK.
- **Kutiladi.** Bitta roll to‘plami va bitta event
- **Kod yo‘lida.** Yangi key va eski rev bo‘lsa conflict. Fizik yorliq ikkinchi marta chiqmasligi alohida tekshiruv
- **Nazorat.** Boshqa worker, boshqa payload, detach bilan bir payt, job keyinroq tahrirlangan

`E:src/db/postgres_preparation/cutting_work.rs:988-1098` · `E:src/http/handlers/preparation/cutting_work.rs:362-386` · `E:migrations/postgres/0241_preparation_cutting_controls.sql:17-36`

INV-CUT-001, INV-CUT-EVENT-001 · PAIR-E697F3AE2

## RACE-PADDON-001 · Bir QRni ikki paddonga qo‘shish

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-PADDON-001

A `OP-PALLET-ADD-001` · B `OP-PALLET-ADD-001`. Paddon operatori.

**Boshlanish.** Tarkib tahriri ochiq ikki mos paddon, bitta erkin progress batch
**Sinxronlash.** A alohida paddonni olgach B ikkinchi kod bilan boshlaydi

1. Ikkala so‘rov o‘z paddonini tekshiradi
2. A batch FOR UPDATE va ruxsatli tarkib INSERT
3. B batchda kutadi
4. A commit
5. B boshqa aktiv membership yoki unique bilan rad

- A — OK. B — Rad yoki umumiy qayta o‘qish.
- **Kutiladi.** Bitta aktiv membership
- **Kod yo‘lida.** Paddonlar har xil bo‘lsa ham aktiv batch uchun partial UNIQUE amal qiladi
- **Nazorat.** A oldin remove, B eski status, bir so‘rovda ikki QR

`E:src/db/postgres_production_map/paddon/helpers.rs:350-437` · `E:migrations/postgres/0044_paddons.sql:17-31`

INV-PALLET-ITEM-001, INV-WIP-001 · PAIR-982BDFF41

## RACE-MOLD-STALE-001 · Berib bo‘lingan qolip katakka eski saqlashdan qaytadi

**STATICALLY_PROVEN** · STALE_WRITE · P1 · HIGH · PG · GAP-MOLD-STALE-001

A `OP-MOLD-OUT-001` · B `OP-MOLD-LOCATION-001`. Qolip mas’uli va operator | Qolip mas’uli.

**Boshlanish.** Ombor va mahsulot mos, bitta spec va S katakda 1 dona, transfer, session, rework, paddon va arxiv yo‘q. B o‘sha qabulning avvalgi tanasini yana yuboradi. Yangi fizik kirim bo‘lmagan
**Sinxronlash.** B upsert_locationda normalize tugasin, put_location oldida tut

1. B mahsulotni o‘qib S va 1 ni tayyorlaydi
2. A qolip advisory va location FOR UPDATE oladi, 1 ni yechib Sni o‘chiradi, open checkout X yozadi va commit qiladi
3. B hashtext advisory oladi, spec mavjud, boshqa idlarni DELETE qilish hech narsa topmaydi
4. B INSERT S=1 qiladi. Storage va rework triggerida to‘siq yo‘q, open checkout tekshirilmaydi, commit

- A — OK, X. B — OK, S.
- **Kutiladi.** X ochiq paytda o‘sha fizik kirim ikkinchi marta mavjud qolmasin
- **Kod yo‘lida.** Bitta ochiq berish va yana S=1. Bu ikki maqsadli fizik kirim bo‘lsa kutiladigan qoida alohida. Aynan replayda ikki ko‘rinish isbotlanadi
- **Nazorat.** A rollback, qaytarishdan keyin, bir xil ID, qo‘shimcha haqiqiy dona, near-simultaneous move

`E:src/http/handlers/qolip_parts/part_01.rs:452-466` · `E:src/core/qolip/service_impl_parts/part_02.rs:3-61` · `E:src/db/postgres_qolip/locations.rs:33-121` · `E:src/db/postgres_qolip/checkouts.rs:23-68,114-186` · `E:migrations/postgres/0174_qolip_storage_guards.sql:23-55` · `E:migrations/postgres/0165_qolip_reworks.sql:42-67`

INV-MOLD-LOCATION-001, INV-MOLD-OUT-001 · PAIR-2A918A950

## RACE-MOLD-DELTA-001 · Qisman ko‘chirish bir xil tanada ikkinchi marta yechiladi

**STATICALLY_PROVEN** · DUPLICATE_CREATION · P1 · HIGH · PG · GAP-MOLD-DELTA-001

A `OP-MOLD-MOVE-001` · B `OP-MOLD-MOVE-001`. Qolip mas’uli.

**Boshlanish.** Ruxsatli bir blokda S=3 dona, D bo‘sh, to‘siqsiz, bir xil item, size, code. Bir dona ko‘chirish haqidagi bitta niyat. Qisman miqdor APIga keldi
**Sinxronlash.** B dastlabki tekshiruvdan o‘tsin, TXga kirishdan oldin A tugasin

1. A S va D idlarini tartiblab qulflaydi, D yo‘q. S yana 3, UPDATE S=2, INSERT D=1, commit
2. B shu location_id va 1 bilan kiradi, S ham D ham lock ostida
3. B joriy S=2, 1 yetarli. UPDATE S=1 va D=2, commit

- A — OK D=1. B — OK D=2.
- **Kutiladi.** Bitta niyat uchun S=2 D=1
- **Kod yo‘lida.** S=1 D=2, yig‘indi to‘g‘ri bo‘lsa ham joylashuv noto‘g‘ri. V2 doim qisman yuboradi deb olinmadi
- **Nazorat.** S=1da ikkinchisi rad, ataylab ikki ID, batchda ikkinchi qatorda xato, inverse move

`E:src/http/handlers/qolip_parts/part_02.rs:192-238` · `E:src/core/qolip/normalize.rs:333-384,399-426` · `E:src/db/postgres_qolip/locations.rs:194-208,236-346` · `E:migrations/postgres/0001_mini_erp_foundation.sql:532-556` · `E:migrations/postgres/0174_qolip_storage_guards.sql:23-55`

INV-MOLD-LOCATION-001 · PAIR-BEA110205

## RACE-MOLD-LOCK-001 · Ikki guruh ko‘chirishda alohida juftlar tartiblangan, to‘plam teskari

**POTENTIAL_RISK** · DEADLOCK · P2 · HIGH · PG · GAP-MOLD-LOCK-001

A `OP-MOLD-MOVE-BATCH-001` · B `OP-MOLD-MOVE-BATCH-001`. Qolip mas’uli.

**Boshlanish.** Ikki boshqa kod va turli mavjud manba X,Y. A ularni X,Y, B esa Y,X ketma-ketligida boshqa bo‘sh kataklarga ko‘chiradi. Barcha joylar ruxsatli
**Sinxronlash.** Service ikkala ro‘yxatni tekshirib bo‘lsin, har TX birinchi move tugashi bilan latch

1. A Xni FOR UPDATE qiladi, ko‘chiradi, commit hali yo‘q
2. B Yni shu yo‘sinda oladi. Boshqa kod va boshqa target
3. A ikkinchi juftlikdagi Yni o‘qib lockda kutadi
4. B ikkinchi juftlikda Xni kutadi. Deadlock detector yoki qisqaroq timeout bittasini bekor qilishi mumkin
5. Tirik qolgan transaction manbani qayta o‘qiydi

- A — B bekor bo‘lsa A OK, aks holda xato. B — A bekor bo‘lsa B OK, aks holda xato.
- **Kutiladi.** Bir TX to‘liq saqlanadi, yarmi emas
- **Kod yo‘lida.** Har bir juftda sort bor, tashqi for input in moves kirish tartibida. 40P01 yoki timeout real PGda tekshiriladi
- **Nazorat.** Bir xil tartib, bir qatorda muvaffaqiyatsiz rollback, biri checkout, ikki service

`E:src/core/qolip/service_impl_parts/part_02.rs:246-283` · `E:src/db/postgres_qolip/locations.rs:194-208,236-275` · `E:migrations/postgres/0174_qolip_storage_guards.sql:23-55`

INV-MOLD-LOCATION-001 · PAIR-78534B3B5

## RACE-MOLD-RETURN-001 · Bir ochiq checkout ikki marta qaytariladi

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG · GAP-MOLD-RETURN-001

A `OP-MOLD-IN-001` · B `OP-MOLD-IN-001`. Qolip mas’uli va operator.

**Boshlanish.** Bitta ochiq X, qaytarishga hold yo‘q, yaroqli katak
**Sinxronlash.** Ikkala dastlabki status o‘qilganidan keyin A davom etsin

1. A session va qolipni tayyorlaydi, open sharti bilan UPDATE RETURNING o‘tadi
2. A restore va release qiladi, commit
3. B tayyorlashdan o‘tsa ham open predikati endi yolg‘on, qator yo‘q
4. B existsga qarab rad qiladi, qayta restore bo‘lmaydi

- A — OK. B — NotReturnable yoki oldingi guard.
- **Kutiladi.** Bitta tiklash
- **Kod yo‘lida.** Bir returned X va bitta tiklangan miqdor
- **Nazorat.** A rollback, boshqa katak, faol hold, retry limiti

`E:src/db/postgres_qolip/checkouts_parts/restore_checkout_location_tx.rs:80-150`

INV-MOLD-OUT-001, INV-MOLD-LOCATION-001 · PAIR-AEB680022

## RACE-PLACE-ACK-001 · Joy va versiya boshqa-boshqa yozuvdan qaytadi

**STATICALLY_PROVEN** · NON_REPEATABLE_READ · P2 · HIGH · PG · GAP-PLACE-ACK-001

A `OP-RELOCATE-001` · B `OP-RELOCATE-001`. Ish joyi va ombor vakili.

**Boshlanish.** Ishlab chiqarish xomashyosi X da v1. Ikkala actor shu omborni boshqarishi mumkin, receipt yo‘q, transfer yo‘q. Y va Z faol. Turli kalit
**Sinxronlash.** A commit qaytgach fetch_asset oldida to‘xtat, B saqlab javob olsin

1. A advisory key va assetni qulflaydi, Y uchun placement upsert RETURNING 2 va hodisa yozadi
2. A commit bilan locklarni bo‘shatadi, 2 ni lokal saqlaydi
3. B boshqa key bilan aktivni oladi, Y→Z va 3 ni saqlab commit qiladi
4. B Z va 3 ni oladi
5. A pool orqali Z va 3 ni qayta o‘qiydi, faqat placement_versionni 2 ga almashtiradi

- A — OK Z v2. B — OK Z v3.
- **Kutiladi.** A o‘z Y v2 yoki joriy Z v3 ni yaxlit oladi
- **Kod yo‘lida.** DBda Z v3 va ikki qonuniy hodisa. A javobida hech qachon saqlanmagan Z v2. Bu bitta TX ichidagi isolation buzilishi emas
- **Nazorat.** Bir kalit replay, A yolg‘iz, B rollback, B A dan avval, event tartibi

`E:src/db/postgres_inventory_movements_impl_parts/part_01.rs:184-211,224-265,298-304` · `E:src/db/postgres_inventory_movements_parts/part_01.rs:390-419` · `E:src/http/handlers/admin/system/inventory_movements.rs:151-173` · `V:lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_01.dart:227-249`

INV-PLACE-001 · PAIR-F3D6FFDA7

## RACE-TRANSFER-DROP-001 · Ishlab chiqarish materiali transferi va manba omborni o‘chirish

**PROTECTED** · PHANTOM_READ · P1 · HIGH · PG · GAP-TRANSFER-DROP-001

A `OP-TRANSFER-001` · B `OP-WAREHOUSE-DROP-001`. Tayyorlov yoki zaxira vakili | Admin, qolip va ombor mas’uli.

**Boshlanish.** Bitta raw aktiv, ikki alohida yaroqli ombor, destination assigned. Internal emas, requested hosil qiladigan actor. Deletega vakolat, delete_products true. Boshqa rezerv yo‘q
**Sinxronlash.** A manbani KEY SHARE qilganda B UPDATE kutishini alohida ulanishdan tasdiqla

1. A manba va maqsad omborni KEY SHARE oladi
2. B source FOR UPDATE kutadi
3. A transfer, satrlar va rezervni yozib commit qiladi
4. B qulf olgach yangi snapshot so‘rovida active reservationni ko‘radi, rad etadi

- A — OK Requested. B — HasActiveReservations.
- **Kutiladi.** Transfer manbasi saqlanadi
- **Kod yo‘lida.** RCda transfer mavjud va manba o‘chmagan. Teskari tartibda A WarehouseNotFound
- **Nazorat.** Transfer rollback, tayyorlovdan chiqqan material, B avval, RRda abort yoki boshqa snapshotni tahlil qilish

`E:src/db/postgres_inventory_movements_impl_parts/part_02.rs:113-135,155-199` · `E:src/db/postgres_inventory_movements_parts/part_03.rs:2-35` · `E:src/db/postgres_warehouse_impl_parts/part_02.rs:111-170` · `E:src/db/postgres_warehouse.rs:27-119` · `E:src/db/tests/warehouse.rs:138-197`

INV-WAREHOUSE-001, INV-TRANSFER-001 · PAIR-B263CED22
