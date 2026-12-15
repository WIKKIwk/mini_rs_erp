# material_taminotchi

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Mahsulot guruhlari, topshiriqlar, material kirimi, tarozi, xomashyo paddoni, joylash va transfer. Ombor biriktiruvi va guruh doirasi alohida.

**Doira** Asosiy · [`MaterialTaminotchi`:121](../../../src/core/authz/normalize.rs#L121) · [`materialTaminotchi`:13](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L13)

**Tayinlovsiz default to‘plam** [`catalog.item.create`:197](../../../src/core/authz_catalog.rs#L197) · [`inventory.movement.manage`:298](../../../src/core/authz_catalog.rs#L298) · [`material.paddon.pack`:304](../../../src/core/authz_catalog.rs#L304) · [`gscale.catalog.read`:322](../../../src/core/authz_catalog.rs#L322) · [`gscale.print`:328](../../../src/core/authz_catalog.rs#L328) · [`rps.batch.manage`:334](../../../src/core/authz_catalog.rs#L334) · [`raw_material.assign`:358](../../../src/core/authz_catalog.rs#L358).

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Maxsus rol va grant tekshiruvlari [kirish qoidalarida](../rules/access.md).

| Modul | Karta | Amal |
|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-001](../rules/access.md#br-access-001) | Rol huquqini aniqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-008](../rules/access.md#br-access-008) | Rol, guruh va apparatni tayinlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-012](../rules/access.md#br-access-012) | Ta’minotchi va material guruhini boshqarish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-013](../rules/access.md#br-access-013) | Ishlab chiqarish hisobiga kirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-014](../rules/access.md#br-access-014) | Profil va tayinlovni yangilash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-015](../rules/access.md#br-access-015) | Sessiya muddatini va bekor qilinishini tekshirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-016](../rules/access.md#br-access-016) | Hisobdan chiqish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) | Uskuna yaratish, tahrirlash va faoliyatini tugatish |
| [QR va chop etish](../rules/qr.md) | [BR-QR-005](../rules/qr.md#br-qr-005) | Skan uchun boshlang‘ich ma’lumot |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-002](../rules/material.md#br-material-002) | Material bog‘lash |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-003](../rules/material.md#br-material-003) | Rulon eni |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-004](../rules/material.md#br-material-004) | Yetkazishni qabul qilish |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-006](../rules/material.md#br-material-006) | Bog‘lash so‘rovi |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-010](../rules/material.md#br-material-010) | Material balansi |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-011](../rules/material.md#br-material-011) | Materialni orderdan uzish |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-003](../rules/calc.md#br-calc-003) | Qatlam variantini tanlash |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-007](../rules/history.md#br-history-007) | Jurnal izohlarini yozish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-008](../rules/history.md#br-history-008) | Skan izohini ko‘rsatish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-013](../rules/history.md#br-history-013) | Buyurtma fotosini olish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) | Paddon QR chop etish va muhrlash |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-012](../rules/paddon.md#br-paddon-012) | Xomashyo paddoni kirimi |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-013](../rules/paddon.md#br-paddon-013) | Rulonlarni xomashyo paddoniga biriktirish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-014](../rules/paddon.md#br-paddon-014) | Paddondan to‘liq va qisman chiqim |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-015](../rules/paddon.md#br-paddon-015) | Paddon chiqimi yorlig‘ini belgilash |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) | Mahsulot va qolip katalogi |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-003](../rules/sync.md#br-sync-003) | Jonli kanalga kirish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-005](../rules/sync.md#br-sync-005) | Navbat hodisalarini qayta olish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-007](../rules/sync.md#br-sync-007) | Ta’minot vazifalarini ajratish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-008](../rules/sync.md#br-sync-008) | Material yoki qolip uchun signal berish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-013](../rules/sync.md#br-sync-013) | Sahifani saqlash va tiklash |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-001](../rules/batch.md#br-batch-001) | GScale material vazifalari va katalogi |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-002](../rules/batch.md#br-batch-002) | RPS partiya ochish |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-003](../rules/batch.md#br-batch-003) | Partiya parametrlarini yangilash |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-004](../rules/batch.md#br-batch-004) | Partiyadan drayver orqali chop etish |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-005](../rules/batch.md#br-batch-005) | Mijoz printerini tasdiqlash |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-006](../rules/batch.md#br-batch-006) | Partiyani yopish va tarixni ko‘rish |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-007](../rules/batch.md#br-batch-007) | Partiyasiz QR kirimi |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-008](../rules/batch.md#br-batch-008) | Avtomatik tarozi chopi |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-001](../rules/stock.md#br-stock-001) | Inventar va joylarni o‘qish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-002](../rules/stock.md#br-stock-002) | Aktivni joylashtirish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-003](../rules/stock.md#br-stock-003) | Aktivlarni omborga qaytarish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-004](../rules/stock.md#br-stock-004) | Omborlararo transfer so‘rash |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-005](../rules/stock.md#br-stock-005) | Ichki transfer |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-006](../rules/stock.md#br-stock-006) | Transferni tasdiqlash, jo‘natish va olish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-007](../rules/stock.md#br-stock-007) | Transferni rad etish yoki bekor qilish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-008](../rules/stock.md#br-stock-008) | Inventar va ombor o‘zgarishlarini kuzatish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-009](../rules/stock.md#br-stock-009) | Ombor va rulon ro‘yxati |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-011](../rules/stock.md#br-stock-011) | Ombor mas’ulini biriktirish va olish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-012](../rules/stock.md#br-stock-012) | Xomashyo qoldig‘i va hodisalarini ko‘rish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-013](../rules/stock.md#br-stock-013) | Xomashyoni tuzatish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-014](../rules/stock.md#br-stock-014) | Xomashyoni hisobdan yashirish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-015](../rules/stock.md#br-stock-015) | Xomashyo yorlig‘ini qayta chop etish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-016](../rules/stock.md#br-stock-016) | Materialga mos orderni topish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-017](../rules/stock.md#br-stock-017) | Kirim QR dan hujjatni topish |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-004](../rules/train.md#br-train-004) | O‘quv materialini ulash va Start |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) | Mahsulotni ishlab chiqarish uchun qidirish |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) | Mahsulot guruhi daraxtini o‘zgartirish |
