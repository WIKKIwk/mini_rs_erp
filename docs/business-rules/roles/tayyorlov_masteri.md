# tayyorlov_masteri

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Tayyorlov buyurtmalari, jamoa, ombor, retsept, sarf, partiya va ishlab chiqarish jurnali. Tayyorlov ishchisi nomidan bichimni davom ettirish uchun umumiy master huquqi yetmaydi.

**Doira** Asosiy · [`TayyorlovMasteri`:113](../../../src/core/authz/normalize.rs#L113) · [`tayyorlovMasteri`:11](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L11)

**Tayinlovsiz default to‘plam** [`preparation.access`:102](../../../src/core/authz_catalog.rs#L102) · [`gscale.catalog.read`:322](../../../src/core/authz_catalog.rs#L322) · [`gscale.print`:328](../../../src/core/authz_catalog.rs#L328) · [`rps.batch.manage`:334](../../../src/core/authz_catalog.rs#L334) · [`raw_material.assign`:358](../../../src/core/authz_catalog.rs#L358).

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Maxsus rol va grant tekshiruvlari [kirish qoidalarida](../rules/access.md).

| Modul | Karta | Amal |
|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-001](../rules/access.md#br-access-001) | Rol huquqini aniqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-005](../rules/access.md#br-access-005) | Tayyorlov ishchisi yo‘llari |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-007](../rules/access.md#br-access-007) | Rol va huquq to‘plamini saqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-013](../rules/access.md#br-access-013) | Ishlab chiqarish hisobiga kirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-014](../rules/access.md#br-access-014) | Profil va tayinlovni yangilash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-015](../rules/access.md#br-access-015) | Sessiya muddatini va bekor qilinishini tekshirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-016](../rules/access.md#br-access-016) | Hisobdan chiqish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) | Uskuna yaratish, tahrirlash va faoliyatini tugatish |
| [QR va chop etish](../rules/qr.md) | [BR-QR-005](../rules/qr.md#br-qr-005) | Skan uchun boshlang‘ich ma’lumot |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-002](../rules/material.md#br-material-002) | Material bog‘lash |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-003](../rules/material.md#br-material-003) | Rulon eni |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-010](../rules/material.md#br-material-010) | Material balansi |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-011](../rules/material.md#br-material-011) | Materialni orderdan uzish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-005](../rules/history.md#br-history-005) | Tayyorlov jurnalini guruhlash |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-006](../rules/history.md#br-history-006) | Tarixiy netto |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-007](../rules/history.md#br-history-007) | Jurnal izohlarini yozish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-008](../rules/history.md#br-history-008) | Skan izohini ko‘rsatish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-013](../rules/history.md#br-history-013) | Buyurtma fotosini olish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-001](../rules/prep.md#br-prep-001) | Material mas’ulini tayinlash va yechish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-002](../rules/prep.md#br-prep-002) | Tayyorlov buyurtmasini tanlash |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-003](../rules/prep.md#br-prep-003) | Apparat sozlamasini saqlash |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-004](../rules/prep.md#br-prep-004) | Ishchi ochish va tahrirlash |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-005](../rules/prep.md#br-prep-005) | Ishchi loginini boshqarish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-006](../rules/prep.md#br-prep-006) | Ishchini kesimga o‘tkazish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-008](../rules/prep.md#br-prep-008) | Seriyo ochish, nomlash va o‘chirish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-009](../rules/prep.md#br-prep-009) | Material omborlarini tanlash |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-010](../rules/prep.md#br-prep-010) | Ichki omborni boshqarish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-011](../rules/prep.md#br-prep-011) | Kirim va GScale oddiy kirimi |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-012](../rules/prep.md#br-prep-012) | Transferni tayyorlovga qabul qilish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-013](../rules/prep.md#br-prep-013) | Kirimni qaytarish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-014](../rules/prep.md#br-prep-014) | Tayyorlov sarfini ajratish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-015](../rules/prep.md#br-prep-015) | Tayyorlov so‘rovini tiklash |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-016](../rules/prep.md#br-prep-016) | Tayyorlov zaxirasi va harakatlarini ko‘rish |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-001](../rules/cut.md#br-cut-001) | Bichim topshirish |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-002](../rules/cut.md#br-cut-002) | Bichim va Seriyoni tahrirlash |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-003](../rules/cut.md#br-cut-003) | Bichim navbatini siljitish |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-007](../rules/cut.md#br-cut-007) | Bichimni muzlatish, erta yopish yoki bekor qilish |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-010](../rules/cut.md#br-cut-010) | Eski rulon uchun Rezka sxemasi |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-011](../rules/cut.md#br-cut-011) | Bichim tarixi va kunlik ish |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-012](../rules/cut.md#br-cut-012) | Kadr va variant rejasini tanlash |
| [Retsept va reja](../rules/formula.md) | [BR-FORMULA-001](../rules/formula.md#br-formula-001) | Retsept kutubxonasi va buyurtma doirasi |
| [Retsept va reja](../rules/formula.md) | [BR-FORMULA-002](../rules/formula.md#br-formula-002) | Shnek tarkibini yozish va o‘chirish |
| [Retsept va reja](../rules/formula.md) | [BR-FORMULA-003](../rules/formula.md#br-formula-003) | Komplekt va variantni nomlash |
| [Retsept va reja](../rules/formula.md) | [BR-FORMULA-004](../rules/formula.md#br-formula-004) | Variantni tanlash va orderdan olib tashlash |
| [Retsept va reja](../rules/formula.md) | [BR-FORMULA-005](../rules/formula.md#br-formula-005) | Shnek ulushi va qo‘shimchalarni taqsimlash |
| [Retsept va reja](../rules/formula.md) | [BR-FORMULA-006](../rules/formula.md#br-formula-006) | Boshqa retseptdan foydalanish |
| [Retsept va reja](../rules/formula.md) | [BR-FORMULA-007](../rules/formula.md#br-formula-007) | Retseptning hisobiy kg qiymatini ko‘rsatish |
| [Retsept va reja](../rules/formula.md) | [BR-FORMULA-008](../rules/formula.md#br-formula-008) | Rulon retseptini tarixga bog‘lash |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) | Paddon QR chop etish va muhrlash |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-012](../rules/paddon.md#br-paddon-012) | Xomashyo paddoni kirimi |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-013](../rules/paddon.md#br-paddon-013) | Rulonlarni xomashyo paddoniga biriktirish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-014](../rules/paddon.md#br-paddon-014) | Paddondan to‘liq va qisman chiqim |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-015](../rules/paddon.md#br-paddon-015) | Paddon chiqimi yorlig‘ini belgilash |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-002](../rules/waste.md#br-waste-002) | Quti va sikllarni ko‘rish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-004](../rules/waste.md#br-waste-004) | Qutini uskunaga bog‘lash |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-006](../rules/waste.md#br-waste-006) | Chiqindini siklga qo‘shish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-007](../rules/waste.md#br-waste-007) | Qutini topshirish va almashtirish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-003](../rules/sync.md#br-sync-003) | Jonli kanalga kirish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-005](../rules/sync.md#br-sync-005) | Navbat hodisalarini qayta olish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-009](../rules/sync.md#br-sync-009) | Tayyorlov jurnalini yangilash |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-001](../rules/batch.md#br-batch-001) | GScale material vazifalari va katalogi |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-002](../rules/batch.md#br-batch-002) | RPS partiya ochish |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-003](../rules/batch.md#br-batch-003) | Partiya parametrlarini yangilash |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-004](../rules/batch.md#br-batch-004) | Partiyadan drayver orqali chop etish |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-005](../rules/batch.md#br-batch-005) | Mijoz printerini tasdiqlash |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-006](../rules/batch.md#br-batch-006) | Partiyani yopish va tarixni ko‘rish |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-007](../rules/batch.md#br-batch-007) | Partiyasiz QR kirimi |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-008](../rules/batch.md#br-batch-008) | Avtomatik tarozi chopi |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-001](../rules/stock.md#br-stock-001) | Inventar va joylarni o‘qish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-004](../rules/stock.md#br-stock-004) | Omborlararo transfer so‘rash |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-005](../rules/stock.md#br-stock-005) | Ichki transfer |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-006](../rules/stock.md#br-stock-006) | Transferni tasdiqlash, jo‘natish va olish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-007](../rules/stock.md#br-stock-007) | Transferni rad etish yoki bekor qilish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-008](../rules/stock.md#br-stock-008) | Inventar va ombor o‘zgarishlarini kuzatish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-011](../rules/stock.md#br-stock-011) | Ombor mas’ulini biriktirish va olish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-012](../rules/stock.md#br-stock-012) | Xomashyo qoldig‘i va hodisalarini ko‘rish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-015](../rules/stock.md#br-stock-015) | Xomashyo yorlig‘ini qayta chop etish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-016](../rules/stock.md#br-stock-016) | Materialga mos orderni topish |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-004](../rules/train.md#br-train-004) | O‘quv materialini ulash va Start |
