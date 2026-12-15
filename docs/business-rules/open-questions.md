# Biznes egasiga ochiq savollar

[Indeks](INDEX.md) · [Ziddiyatlar](inconsistencies.md) · [Yuqori xavflar](risks.md) · [Sinovlar](TESTS.md)

Har savolning qarori **UNKNOWN**. Amaldagi kodni tasdiqlangan talabga aylantirish uchun mas’ul tomonning aniq javobi kerak. Quyida taklif qilingan tekshiruvlar javobni oldindan belgilamaydi. Savol va hujjatdagi alohida da’volar 284 ta amaliy qoida soniga ikkinchi marta kiritilmadi.

## Q-01

**Paddonga kirgan yakuniy WIPni qaysi yo‘llardan alohida qabul qilish mumkin?** Universal QR a’zolik va snapshotni tekshiradi. Oldingi finished-goods yo‘lida tekshiruvlar boshqacha. Eski integratsiya hali qo‘llanishi, qaysi amal vakolatli ekani va ikkala yo‘lning takroriy javobi aniqlansin. [C-08](inconsistencies.md#c-08) · [Sinov](coverage/paddon.md#br-paddon-011).

## Q-02

**Tayyorlov ishchisi kunlik metr chiqindisini qaysi ekrandan ko‘rishi kerak?** V2 umumiy chiqindi sahifasini ochadi. ERP maxsus cutting daily yo‘lini ajratadi va umumiy waste so‘rovini to‘sadi. Qaysi sahifada qaysi birlik bo‘lishi kerakligi ochiq. [C-04](inconsistencies.md#c-04) · [BR-CUT-011](rules/cut.md#br-cut-011) · [BR-WASTE-001](rules/waste.md#br-waste-001).

## Q-03

**Rezka masteri qutini kuzatishi va siklga yozishi kerakmi?** Operator tekshiruvi rolni taniydi, URL filtri uni o‘tkazmaydi. O‘qish, qutiga qo‘shish, topshirish va qabul qilishning har biri uchun alohida qaror kerak. [C-05](inconsistencies.md#c-05) · [BR-WASTE-002](rules/waste.md#br-waste-002) · [BR-WASTE-006](rules/waste.md#br-waste-006) · [BR-WASTE-007](rules/waste.md#br-waste-007) · [BR-WASTE-008](rules/waste.md#br-waste-008).

## Q-04

**Bichim oynasi tayyorlov ishchisi uchun jonli yangilanish olishi shartmi?** Ticket olish va maxsus streamga kirish filtrlari farqlanadi. Ulanish bo‘lmasa ruxsat etilgan yangilanish kechikishi va qayta o‘qish natijasi qanday bo‘lishi kerak? [C-06](inconsistencies.md#c-06) · [BR-SYNC-003](rules/sync.md#br-sync-003) · [BR-CUT-004](rules/cut.md#br-cut-004).

## Q-05

**Kesuvchiga global ko‘rish yoqilganda boshqa uskunadagi begona order ko‘rinadimi?** Kod 403, mavjud test 200 kutmoqda. Boshqa apparatni kuzatish va unda ish boshlash uchun ikki mustaqil javob kerak. [C-03](inconsistencies.md#c-03) · [BR-MACHINE-001](rules/machine.md#br-machine-001) · [BR-SYNC-002](rules/sync.md#br-sync-002) · [BR-RUN-001](rules/run.md#br-run-001).

## Q-06

**Tayyorlov sarfida material foizlari jami aynan 100 bo‘lishi shartmi?** Hozirgi qator chegarasi va mavjud qoldiq tekshiruvi shneklar yig‘indisi qoidasidan farq qiladi. Kam va ortiq yig‘indi misollarida order kg va amaliy debet qanday bo‘lishi kerak? [BR-PREP-014](rules/prep.md#br-prep-014) · [BR-FORMULA-005](rules/formula.md#br-formula-005) · [Sinov](coverage/prep.md#br-prep-014).

## Q-07

**Loginni dastlabki yoki joriy master boshqaradimi?** Boshqa jamoaga o‘tkazish, master almashuvi va ishchi telefoni yangilangandagi eski sessiyaning amal qilish muddatini ajratish kerak. Birinchi a’zolik va hozirgi jamoa birga tekshiriladi. [BR-PREP-005](rules/prep.md#br-prep-005) · [BR-PREP-007](rules/prep.md#br-prep-007) · [BR-ACCESS-015](rules/access.md#br-access-015).

## Q-08

**Bir xil ref ikki rolda uchrashi mumkinmi?** Re-pause rol va refni solishtiradi. Laminatsiya smenasini takrorlash, qatlam hisoblagichi, ayrim Cancel Start, V2 split pending va o‘quv rasmi yo‘llari refga tayanadi. Eski yozuvlarda ham yagona identifikator kafolati qayerda berilgan? [BR-HISTORY-011](rules/history.md#br-history-011) · [BR-MATERIAL-008](rules/material.md#br-material-008) · [BR-CANCEL-001](rules/cancel.md#br-cancel-001) · [BR-PAUSE-006](rules/pause.md#br-pause-006) · [BR-SPLIT-005](rules/split.md#br-split-005) · [BR-TRAIN-008](rules/train.md#br-train-008) · [Juftliklar](cross-role.md).

## Q-09

**Rulon o‘lchovini tuzatish uchun navbatni o‘qish granti yetishi kerakmi?** Handler shu grant bilan ham qabul qiladi, keyin ref, revision va Waiting tekshiriladi. Saqlangan tarix, 500 ta natijali qidiruv va tuzatish vakolati orasidagi talab aniqlansin. [BR-QR-003](rules/qr.md#br-qr-003) · [BR-HISTORY-002](rules/history.md#br-history-002).

## Q-10

**Oraliq apparatdagi birinchi o‘rin boshlanmagan orderni o‘chirishga to‘sqinlik qiladimi?** Server dastlabki apparatlar bilan cheklanadi. V2 TestMode keyingi apparatni ham olishi mumkin. Qaysi talqin qabul sinoviga asos bo‘lishi kerak? [C-10](inconsistencies.md#c-10) · [BR-MAP-017](rules/map.md#br-map-017).

## Q-11

**Repack va xomashyo splitning qaysi biri qaysi ish joyida qo‘llanadi?** Birinchi yo‘lda saqlash vositasi ishchi konfiguratsiyaga ulanmagan. Domen sinovlari alohida store bilan ishlaydi. Eski client tugmasi uchun kutiladigan natija va qo‘llab-quvvatlanadigan konfiguratsiya ochiq. [C-09](inconsistencies.md#c-09) · [BR-SPLIT-002](rules/split.md#br-split-002) · [BR-SPLIT-007](rules/split.md#br-split-007).

## Q-12

**Favqulodda resetning tiklash chegarasi qayerda?** Backup tasdig‘i, orderlar, qoldiqlar, pending, paddon va shablonlarning koddagi doirasi belgilangan. Backup olingach parallel ochilgan order va tashqi jadval qanday muvofiqlashtirilishi kerak? [BR-MAP-013](rules/map.md#br-map-013) · [BR-MAP-016](rules/map.md#br-map-016) · [Sinov](coverage/map.md#br-map-013).

## Q-13

**Qaysi javob katalog xatosidan ustun turadi va navbat etaloni nimani himoya qiladi?** Kadr rejasida 400 yoki 500 tartibini belgilang. Navbatda qaytgan controls va ichki store murojaatlari soni uchun mustaqil qaror kerak. Bitta hash ularni birlashtiradi. [C-01](inconsistencies.md#c-01) · [C-02](inconsistencies.md#c-02).

## Q-14

**Tizim roli bilan bir xil nomli custom ta’rifni saqlash mumkinmi?** `tayyorlov_masteri` PUT va GET yo‘llarida bir xil cheklanmagan. Eski kolliziya bo‘lsa foydalanuvchiga ko‘rinadigan ta’rif va faol grantlar qaysi bo‘lishi kerak? [C-11](inconsistencies.md#c-11) · [BR-ACCESS-007](rules/access.md#br-access-007) · [BR-ACCESS-008](rules/access.md#br-access-008).

## Q-15

**Jismoniy chopdan keyin javob yo‘qolsa yangi EPC yoki o‘sha yorliq qayta ishlatiladimi?** Driver, client confirm, qisman bosilgan partiya va qayta chopdagi haqiqiy nusxa soni uchun yagona kutilma tekshirilmagan. [BR-BATCH-004](rules/batch.md#br-batch-004) · [BR-BATCH-005](rules/batch.md#br-batch-005) · [BR-BATCH-007](rules/batch.md#br-batch-007) · [BR-PADDON-015](rules/paddon.md#br-paddon-015) · [BR-QR-004](rules/qr.md#br-qr-004).

## Q-16

**Bir xil request ID bilan o‘zgargan ma’lumotga qaysi javob ko‘rsatiladi?** Rezka astatkada server mazmunni solishtiradi, TestMode eski reportni beradi. Bichimda recorded_rolls va boshqa buyruq maydonlarini ham alohida ko‘ring. [C-07](inconsistencies.md#c-07) · [BR-REZKA-006](rules/rezka.md#br-rezka-006) · [BR-CUT-004](rules/cut.md#br-cut-004) · [BR-CUT-006](rules/cut.md#br-cut-006).

## Q-17

**O‘quv navbatini qayta boshlash eski rulon va materiallarni ham tiklashi kerakmi?** Saqlash yo‘lida queue states va events tozalanadi. Eski input va materialni qayta yaratish avtomatikligi tasdiqlanmadi. [BR-TRAIN-003](rules/train.md#br-train-003) · [BR-TRAIN-004](rules/train.md#br-train-004) · [BR-TRAIN-007](rules/train.md#br-train-007).

## Q-18

**Tarixdagi qabulchi kim bo‘lishi kerak?** Stock va batch haqiqiy qabulchini oladi, lifecycle yangilashga umumiy `warehouse-worker` uzatiladi. Qaysi hisobotda qaysi shaxs ko‘rsatilishi kerak? [`finished_goods_stock_payload`:395](../../src/core/production_map/queue/support.rs#L395) · [`receive_finished_goods_batches_tx`:447](../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L447) · [BR-PADDON-010](rules/paddon.md#br-paddon-010) · [BR-PADDON-011](rules/paddon.md#br-paddon-011) · [BR-HISTORY-004](rules/history.md#br-history-004).

## Q-19

**Bitta ishlatilmagan rulonni o‘zi olgan Rezka masteri ham Startni yoki skanni qaytara olishi kerakmi?** URL, operator modeli va mijoz bunga joy qoldiradi. Saqlagich yangi nazorat nuqtasi va skan nusxasini faqat `aparatchi` uchun tayyorlaydi. Ikki rol uchun ayni uskuna, ayni shart va turli ref bilan kutilma, eski yozuvlar va ayni refdagi ikki rol holatini ajrating. [C-12](inconsistencies.md#c-12) · [BR-CANCEL-001](rules/cancel.md#br-cancel-001) · [BR-CANCEL-004](rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](rules/cancel.md#br-cancel-005).

## Q-20

**Taglikda turgan rulonni orderdan kim, qaysi oynadan uza oladi?** `on_paddon` da bog‘lanish va bandlikni bo‘shatish, rulonni taglikda qoldirish, eski bo‘sh status bilan nima qilish va guruhli amaldagi qisman muvaffaqiyat uchun kutilmani belgilang. [C-13](inconsistencies.md#c-13) · [BR-MATERIAL-011](rules/material.md#br-material-011) · [BR-MATERIAL-010](rules/material.md#br-material-010).

## Hujjatda qolgan da’volar

| Status | Da’vo | Tekshiruv chegarasi |
|---|---|---|
| DOCUMENTED | [Re-pause qo‘shilsa ham eski mobil mijozlar navbatni o‘qiy oladi](../resume-re-pause.md#L6). | Bugungi control va V2 parseri o‘qildi. Oldingi release binarylari va ularning parserlari bajarilmadi. [BR-PAUSE-005](rules/pause.md#br-pause-005) |
| DOCUMENTED | [Vaqtinchalik pauza maydonlari eski versiya bilan mos](../temporary-order-pause.md#L44). | Amaldagi qo‘shimcha maydonlar mavjud. Avval chiqarilgan barcha ilovalar uchun moslikka dalil yetarli emas. [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-SYNC-011](rules/sync.md#br-sync-011) |
| UNKNOWN | Ishchi server migratsiyalari, printer drayveri va ombor integratsiyasi aynan shu commitlarga mosligi. | DDL va service qurilishi tekshirildi. Ishchi server va qurilmalar bilan integratsiya sinovi o‘tkazilmadi. [Manbalar](database.md). |

## Qaror qayd etilganda

Savol ID si, sanasi, mas’ul tomon bergan aniq javob, istisno, eng yaqin rad misoli va ta’sirlangan BR identifikatorlarini birga yozing. Talab tasdiqlansa ham amaldagi kod va o‘tgan test dalili alohida yangilanadi. [Yangilash tartibi](README.md#yangilash).
