# sales_manager

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Faqat ishlab chiqarish rejalashi, mijoz va mahsulot, buyurtma va xarita hamda tegishli o‘qishlar. Savdo bo‘yicha mustaqil audit yo‘q.

**Doira** MES bilan tutashuv · [`SalesManager`:116](../../../src/core/authz/normalize.rs#L116) · [`salesManager`:16](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L16)

**Tayinlovsiz default to‘plam** [`sales.access`:66](../../../src/core/authz_catalog.rs#L66) · [`production.map.read`:72](../../../src/core/authz_catalog.rs#L72) · [`production.order.create`:78](../../../src/core/authz_catalog.rs#L78) · [`production.order.edit`:84](../../../src/core/authz_catalog.rs#L84) · [`production.map.edit`:90](../../../src/core/authz_catalog.rs#L90) · [`push.token.manage`:174](../../../src/core/authz_catalog.rs#L174) · [`catalog.item.read`:191](../../../src/core/authz_catalog.rs#L191) · [`catalog.item.create`:197](../../../src/core/authz_catalog.rs#L197) · [`catalog.item_group.read`:208](../../../src/core/authz_catalog.rs#L208) · [`party.customer.read`:250](../../../src/core/authz_catalog.rs#L250) · [`party.customer.manage`:256](../../../src/core/authz_catalog.rs#L256).

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Filtr ustuni faqat shu kartada sanalgan HTTP juftliklariga tegishli. Aralash bo‘lsa usul bo‘yicha [HTTP](../HTTP.md) ga qarang.

| Modul | Karta | Amal | Filtr |
|---|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-001](../rules/access.md#br-access-001) | Rol huquqini aniqlash | — |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-006](../rules/access.md#br-access-006) | Savdodan ishlab chiqarishga kirish | ✓ / × |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-001](../rules/map.md#br-map-001) | Xarita saqlash | ✓ |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-002](../rules/map.md#br-map-002) | Buyurtmani tahrirlash | ✓ |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-006](../rules/map.md#br-map-006) | Buyurtma ochish | ✓ |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-014](../rules/map.md#br-map-014) | Telegramdan pending qabul qilish | — |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-015](../rules/map.md#br-map-015) | Pendingdan avtomatik xarita ochish | — |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-016](../rules/map.md#br-map-016) | Buyurtmani tashqi jadvalga chiqarish | ✓ |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-002](../rules/calc.md#br-calc-002) | Buyurtma metrajini hisoblash | ✓ |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-004](../rules/calc.md#br-calc-004) | V2 andozani topish | ✓ |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-004](../rules/history.md#br-history-004) | Jarayon auditi | ✓ |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-013](../rules/history.md#br-history-013) | Buyurtma fotosini olish | ✓ |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-003](../rules/sync.md#br-sync-003) | Jonli kanalga kirish | ✓ / × |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-001](../rules/plan.md#br-plan-001) | Hisob andozasini o‘qish va qayta ishlatish | ✓ |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-002](../rules/plan.md#br-plan-002) | Tezkor andozani saqlash | ✓ |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-003](../rules/plan.md#br-plan-003) | Tezkor andozani o‘chirish | × |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-004](../rules/plan.md#br-plan-004) | Hisob rasmini saqlash va ko‘rish | ✓ |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-005](../rules/plan.md#br-plan-005) | Ko‘p mahsulotli kadrni hisoblash | ✓ |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-006](../rules/plan.md#br-plan-006) | Combo yaratish yoki yangi revision ochish | ✓ |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-007](../rules/plan.md#br-plan-007) | Combo tafsilotini olish | ✓ |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-008](../rules/plan.md#br-plan-008) | Combo bilan orderni tekshirish | ✓ |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-009](../rules/plan.md#br-plan-009) | Bosma tomonini andozadan eslash | ✓ |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) | Mahsulotni ishlab chiqarish uchun qidirish | ✓ |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) | Mahsulot yaratish | ✓ |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-008](../rules/catalog.md#br-catalog-008) | Mahsulot muqovasini almashtirish | × / ✓ |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-009](../rules/catalog.md#br-catalog-009) | Buyurtmaga mijoz ochish | ✓ |
