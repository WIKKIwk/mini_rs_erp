# werka

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Faqat ishlab chiqarish bilan tutashgan kirim, tayyor mahsulot, WIP, paddon va zaxira. Aniq werka va ombor tayinlovi talab qilinadigan yo‘llar bor.

**Doira** MES bilan tutashuv · [`Werka`:108](../../../src/core/authz/normalize.rs#L108) · [`werka`:6](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L6)

**Tayinlovsiz default to‘plam** [`werka.access`:138](../../../src/core/authz_catalog.rs#L138) · [`push.token.manage`:174](../../../src/core/authz_catalog.rs#L174) · [`inventory.movement.manage`:298](../../../src/core/authz_catalog.rs#L298) · [`gscale.catalog.read`:322](../../../src/core/authz_catalog.rs#L322) · [`gscale.print`:328](../../../src/core/authz_catalog.rs#L328) · [`rps.batch.manage`:334](../../../src/core/authz_catalog.rs#L334) · [`raw_material.assign`:358](../../../src/core/authz_catalog.rs#L358).

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Maxsus rol va grant tekshiruvlari [kirish qoidalarida](../rules/access.md).

| Modul | Karta | Amal |
|---|---|---|
| [QR va chop etish](../rules/qr.md) | [BR-QR-004](../rules/qr.md#br-qr-004) | QR qayta chop etish |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-004](../rules/material.md#br-material-004) | Yetkazishni qabul qilish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-008](../rules/history.md#br-history-008) | Skan izohini ko‘rsatish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) | Paddon QR chop etish va muhrlash |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) | Paddon vaznini hisoblash |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-010](../rules/paddon.md#br-paddon-010) | Paddonni omborga qabul qilish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-011](../rules/paddon.md#br-paddon-011) | Bitta tayyor WIPni qabul qilish |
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
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-017](../rules/stock.md#br-stock-017) | Kirim QR dan hujjatni topish |
