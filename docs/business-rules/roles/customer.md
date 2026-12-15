# customer

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Inventar va tutashuv dalili. Eski customer kalitli apparat tayinlovi hamda autentifikatsiyalangan QR chopi. Mijoz kabineti tekshiruvga kirmaydi.

**Doira** Inventar · [`Customer`:109](../../../src/core/authz/normalize.rs#L109) · [`customer`:7](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L7)

**Tayinlovsiz default to‘plam** [`customer.access`:150](../../../src/core/authz_catalog.rs#L150).

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Maxsus rol va grant tekshiruvlari [kirish qoidalarida](../rules/access.md).

| Modul | Karta | Amal |
|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-008](../rules/access.md#br-access-008) | Rol, guruh va apparatni tayinlash |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-001](../rules/machine.md#br-machine-001) | Uskuna doirasini olish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) | Paddon QR chop etish va muhrlash |
