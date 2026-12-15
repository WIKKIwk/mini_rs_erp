# tayyorlov_ishchisi

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Faol membership va apparat turi bilan ajratilgan yo‘llar. O‘zining bichim navbati yoki tegishli kesish oqimi. Master interfeysi, boshqa jamoa va boshqa worker_id uchun buyruq yopiq. Kunlik chiqindi va jonli ticket tafovutlariga qarang.

**Doira** Asosiy · [`TayyorlovIshchisi`:114](../../../src/core/authz/normalize.rs#L114) · [`tayyorlovIshchisi`:12](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L12)

**Tayinlovsiz default to‘plam** Umumiy capability yo‘q.

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Filtr ustuni faqat shu kartada sanalgan HTTP juftliklariga tegishli. Aralash bo‘lsa usul bo‘yicha [HTTP](../HTTP.md) ga qarang.

| Modul | Karta | Amal | Filtr |
|---|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-001](../rules/access.md#br-access-001) | Rol huquqini aniqlash | — |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-005](../rules/access.md#br-access-005) | Tayyorlov ishchisi yo‘llari | ✓ |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-013](../rules/access.md#br-access-013) | Ishlab chiqarish hisobiga kirish | — |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-014](../rules/access.md#br-access-014) | Profil va tayinlovni yangilash | ✓ |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-015](../rules/access.md#br-access-015) | Sessiya muddatini va bekor qilinishini tekshirish | — |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-016](../rules/access.md#br-access-016) | Hisobdan chiqish | ✓ |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-006](../rules/prep.md#br-prep-006) | Ishchini kesimga o‘tkazish | × / ✓ |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-004](../rules/cut.md#br-cut-004) | Bichim Start va Resume | ✓ |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-005](../rules/cut.md#br-cut-005) | Bichim Pause va astatka | ✓ |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-006](../rules/cut.md#br-cut-006) | Rulonni ajratish va bichimni tugatish | ✓ |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-008](../rules/cut.md#br-cut-008) | Bichim natijasini kirim qilish | ✓ |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-009](../rules/cut.md#br-cut-009) | Bichim yorlig‘ini chop etish | ✓ |
| [Tayyorlov kesimi](../rules/cut.md) | [BR-CUT-011](../rules/cut.md#br-cut-011) | Bichim tarixi va kunlik ish | ✓ / × / WS |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-001](../rules/split.md#br-split-001) | Bo‘linadigan rulonni skanerlash | ✓ |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-003](../rules/split.md#br-split-003) | Katta va kichik Rezka yo‘li | ✓ |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-005](../rules/split.md#br-split-005) | Bo‘lishni saqlash va qayta yuborish | ✓ |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-006](../rules/split.md#br-split-006) | Bola rulon yorlig‘ini qayta olish | ✓ |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-001](../rules/waste.md#br-waste-001) | Kunlik chiqindini o‘qish | × |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-003](../rules/sync.md#br-sync-003) | Jonli kanalga kirish | × / WS |
