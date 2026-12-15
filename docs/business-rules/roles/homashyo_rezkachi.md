# homashyo_rezkachi

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Biriktirilgan omborda xomashyoni bo‘lish, tafovutni saqlash va natijani qayta chop etish. Rezka masteri va eski repack roli bilan tenglashtirilmaydi.

**Doira** Asosiy · [`HomashyoRezkachi`:115](../../../src/core/authz/normalize.rs#L115) · [`homashyoRezkachi`:15](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L15)

**Tayinlovsiz default to‘plam** [`raw_material.split`:96](../../../src/core/authz_catalog.rs#L96).

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Maxsus rol va grant tekshiruvlari [kirish qoidalarida](../rules/access.md).

| Modul | Karta | Amal |
|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-001](../rules/access.md#br-access-001) | Rol huquqini aniqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-013](../rules/access.md#br-access-013) | Ishlab chiqarish hisobiga kirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-014](../rules/access.md#br-access-014) | Profil va tayinlovni yangilash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-015](../rules/access.md#br-access-015) | Sessiya muddatini va bekor qilinishini tekshirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-016](../rules/access.md#br-access-016) | Hisobdan chiqish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-008](../rules/history.md#br-history-008) | Skan izohini ko‘rsatish |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-001](../rules/split.md#br-split-001) | Bo‘linadigan rulonni skanerlash |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-002](../rules/split.md#br-split-002) | Oddiy rulonni bo‘lish |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-004](../rules/split.md#br-split-004) | Vazn tafovutini qayd qilish va qo‘llash |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-005](../rules/split.md#br-split-005) | Bo‘lishni saqlash va qayta yuborish |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-006](../rules/split.md#br-split-006) | Bola rulon yorlig‘ini qayta olish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) | Paddon QR chop etish va muhrlash |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-002](../rules/waste.md#br-waste-002) | Quti va sikllarni ko‘rish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-004](../rules/waste.md#br-waste-004) | Qutini uskunaga bog‘lash |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-006](../rules/waste.md#br-waste-006) | Chiqindini siklga qo‘shish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-007](../rules/waste.md#br-waste-007) | Qutini topshirish va almashtirish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-011](../rules/stock.md#br-stock-011) | Ombor mas’ulini biriktirish va olish |
