# metalayzer

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Materialni skan, metallashni belgilash, tarix. O‘zining tor rol chegarasi bor. Metallash o‘z-o‘zidan ombor miqdorini o‘zgartirmaydi.

**Doira** Asosiy · [`Metalayzer`:119](../../../src/core/authz/normalize.rs#L119) · [`metalayzer`:19](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L19)

**Tayinlovsiz default to‘plam** [`metalayzer.access`:48](../../../src/core/authz_catalog.rs#L48).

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
| [Chiqindi](../rules/waste.md) | [BR-WASTE-002](../rules/waste.md#br-waste-002) | Quti va sikllarni ko‘rish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-004](../rules/waste.md#br-waste-004) | Qutini uskunaga bog‘lash |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-006](../rules/waste.md#br-waste-006) | Chiqindini siklga qo‘shish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-007](../rules/waste.md#br-waste-007) | Qutini topshirish va almashtirish |
| [Metalayzer](../rules/metal.md) | [BR-METAL-001](../rules/metal.md#br-metal-001) | Metalayzer materialini skanerlash |
| [Metalayzer](../rules/metal.md) | [BR-METAL-002](../rules/metal.md#br-metal-002) | Metallashni tasdiqlash |
| [Metalayzer](../rules/metal.md) | [BR-METAL-003](../rules/metal.md#br-metal-003) | Metallanganlar tarixini varaqlash |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-011](../rules/stock.md#br-stock-011) | Ombor mas’ulini biriktirish va olish |
