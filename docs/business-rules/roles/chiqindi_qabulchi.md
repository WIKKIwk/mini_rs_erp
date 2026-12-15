# chiqindi_qabulchi

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Chiqindi qutilari, sikl, tortish, og‘ish sababi va tegishli ombor. Hisobot beruvchi ishchi bilan qabul qiluvchining qarorlari ajralgan.

**Doira** Asosiy · [`ChiqindiQabulchi`:120](../../../src/core/authz/normalize.rs#L120) · [`chiqindiQabulchi`:20](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L20)

**Tayinlovsiz default to‘plam** [`waste.receive`:42](../../../src/core/authz_catalog.rs#L42).

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Maxsus rol va grant tekshiruvlari [kirish qoidalarida](../rules/access.md).

| Modul | Karta | Amal |
|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-001](../rules/access.md#br-access-001) | Rol huquqini aniqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-013](../rules/access.md#br-access-013) | Ishlab chiqarish hisobiga kirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-014](../rules/access.md#br-access-014) | Profil va tayinlovni yangilash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-015](../rules/access.md#br-access-015) | Sessiya muddatini va bekor qilinishini tekshirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-016](../rules/access.md#br-access-016) | Hisobdan chiqish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-002](../rules/waste.md#br-waste-002) | Quti va sikllarni ko‘rish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-003](../rules/waste.md#br-waste-003) | Quti ochish va sozlash |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-008](../rules/waste.md#br-waste-008) | Chiqindi qabul qilish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-009](../rules/waste.md#br-waste-009) | Eski kirimga ombor tanlash va qutini bo‘shatish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-011](../rules/stock.md#br-stock-011) | Ombor mas’ulini biriktirish va olish |
