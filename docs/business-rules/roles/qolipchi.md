# qolipchi

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Qolip, katak, berish, qaytarish, to‘plam, ta’mir, arxiv, metraj va bosmaga resurs tayyorlash. Mahsulotga ko‘chirish uchun aniq qolipchi roli tekshiriladi.

**Doira** Asosiy · [`Qolipchi`:111](../../../src/core/authz/normalize.rs#L111) · [`qolipchi`:9](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L9)

**Tayinlovsiz default to‘plam** [`inventory.movement.manage`:298](../../../src/core/authz_catalog.rs#L298) · [`qolip.manage`:346](../../../src/core/authz_catalog.rs#L346).

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Maxsus rol va grant tekshiruvlari [kirish qoidalarida](../rules/access.md).

| Modul | Karta | Amal |
|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-001](../rules/access.md#br-access-001) | Rol huquqini aniqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-013](../rules/access.md#br-access-013) | Ishlab chiqarish hisobiga kirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-014](../rules/access.md#br-access-014) | Profil va tayinlovni yangilash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-015](../rules/access.md#br-access-015) | Sessiya muddatini va bekor qilinishini tekshirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-016](../rules/access.md#br-access-016) | Hisobdan chiqish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) | Uskuna yaratish, tahrirlash va faoliyatini tugatish |
| [QR va chop etish](../rules/qr.md) | [BR-QR-005](../rules/qr.md#br-qr-005) | Skan uchun boshlang‘ich ma’lumot |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-008](../rules/history.md#br-history-008) | Skan izohini ko‘rsatish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-013](../rules/history.md#br-history-013) | Buyurtma fotosini olish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) | Paddon QR chop etish va muhrlash |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) | Qolipni ishchiga berish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) | Qolipni joyga qaytarish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) | Blok va katakni boshqarish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-007](../rules/qolip.md#br-qolip-007) | Katak va qolip QR |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) | Mahsulot va qolip katalogi |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) | To‘plamni tuzish, nomlash va ulashish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-010](../rules/qolip.md#br-qolip-010) | Qolipni boshqa mahsulotga o‘tkazish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) | Qayta ishlashga yuborish va qaytarish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) | Qolip paddoni va arxiv |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-013](../rules/qolip.md#br-qolip-013) | Qolipga tegishli ma’lumot va fayl |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) | Qolip metrajini yuritish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-003](../rules/sync.md#br-sync-003) | Jonli kanalga kirish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-005](../rules/sync.md#br-sync-005) | Navbat hodisalarini qayta olish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-007](../rules/sync.md#br-sync-007) | Ta’minot vazifalarini ajratish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-008](../rules/sync.md#br-sync-008) | Material yoki qolip uchun signal berish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-013](../rules/sync.md#br-sync-013) | Sahifani saqlash va tiklash |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-001](../rules/stock.md#br-stock-001) | Inventar va joylarni o‘qish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-002](../rules/stock.md#br-stock-002) | Aktivni joylashtirish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-003](../rules/stock.md#br-stock-003) | Aktivlarni omborga qaytarish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-004](../rules/stock.md#br-stock-004) | Omborlararo transfer so‘rash |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-005](../rules/stock.md#br-stock-005) | Ichki transfer |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-006](../rules/stock.md#br-stock-006) | Transferni tasdiqlash, jo‘natish va olish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-007](../rules/stock.md#br-stock-007) | Transferni rad etish yoki bekor qilish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-008](../rules/stock.md#br-stock-008) | Inventar va ombor o‘zgarishlarini kuzatish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-011](../rules/stock.md#br-stock-011) | Ombor mas’ulini biriktirish va olish |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-007](../rules/plan.md#br-plan-007) | Combo tafsilotini olish |
