# Metalayzer · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-metal) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/metal.md) · [Kirish va SQL](../trace/metal.md) · [Sinovlar](../coverage/metal.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-METAL-001

[BR-METAL-001](../rules/metal.md#br-metal-001) Metalayzer materialini skanerlash · ERP + V2 · [Test](../coverage/metal.md#br-metal-001)

- **Ijrochi va qaytarish** Boshqa metalayzer o‘ziga tayinlangan ombor kesimida skanerlaydi. Skanerdan chiqish qoldiqni o‘zgartirmaydi. [BR-METAL-002](../rules/metal.md#br-metal-002).
- **Takror va parallel amal** Ikki qurilma bir rulonni ko‘rishi mumkin. Skan va tasdiq orasida qoldiq yoki ombor o‘zgarsa tasdiqdagi joriy tekshiruv hal qiladi.
- **V2 konteksti** [`AppRoutes.metalayzer`](../navigation.md#route-metalayzer)
- **So‘rov va qabul** [API-251](../http/part-11.md#api-251) `GET /v1/mobile/metalayzer/material`
- **ERP tekshiruvi** [`authorize`:25](../../../src/http/handlers/metalayzer.rs#L25) · [`warehouses`:49](../../../src/http/handlers/metalayzer.rs#L49) · [`material`:185](../../../src/http/handlers/metalayzer.rs#L185)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:193](../../../src/db/postgres_gscale_receipt_store.rs#L193) |

**Boshqa murojaatlar** [BR-METAL-003](../rules/metal.md#br-metal-003)

## BR-METAL-002

[BR-METAL-002](../rules/metal.md#br-metal-002) Metallashni tasdiqlash · ERP asosiy · [Test](../coverage/metal.md#br-metal-002)

- **Ijrochi va qaytarish** Shu omborga kirishi bor boshqa metalayzer ham belgini ko‘ra oladi. Belgini olish uchun teskari amal topilmadi. [BR-METAL-003](../rules/metal.md#br-metal-003).
- **Takror va parallel amal** Stock qatori qulflanadi. Belgilangan bo‘lsa ham joriy ombor, o‘chirilganlik va sarf tekshiriladi. Yaroqli takrorda sana yangilanmaydi.
- **V2 konteksti** [`AppRoutes.metalayzer`](../navigation.md#route-metalayzer)
- **So‘rov va qabul** [API-250](../http/part-11.md#api-250) `POST /v1/mobile/metalayzer/complete`
- **ERP tekshiruvi** [`mark_raw_material_metalayzer`:56](../../../crates/mini_rs_gscale_domain/src/service/stock.rs#L56)
- **Tranzaksiya belgilari** [`BEGIN`:237](../../../src/db/postgres_gscale_receipt_store.rs#L237) · [`FOR UPDATE`:244](../../../src/db/postgres_gscale_receipt_store.rs#L244) · [`COMMIT`:264](../../../src/db/postgres_gscale_receipt_store.rs#L264)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:244](../../../src/db/postgres_gscale_receipt_store.rs#L244) · [`UPDATE`:259](../../../src/db/postgres_gscale_receipt_store.rs#L259) · [`DDL`:2](../../../migrations/postgres/0197_raw_material_metalayzer.sql#L2) |

**Boshqa murojaatlar** [BR-STOCK-014](../rules/stock.md#br-stock-014)

## BR-METAL-003

[BR-METAL-003](../rules/metal.md#br-metal-003) Metallanganlar tarixini varaqlash · ERP asosiy · [Test](../coverage/metal.md#br-metal-003)

- **Ijrochi va qaytarish** Hisob almashganda yangi ombor doirasida qayta o‘qiladi. Tarixdan rulon holatini qaytarib bo‘lmaydi.
- **Takror va parallel amal** Cursor ID bo‘yicha yuradi. Oldingi sahifaga mos ID keyin belgilansa joriy davomidagi sahifada ko‘rinmasligi mumkin. Bir butun tarix nusxasini muzlatish ko‘rinmadi.
- **V2 konteksti** [`AppRoutes.metalayzerMaterials`](../navigation.md#route-metalayzermaterials)
- **So‘rov va qabul** [API-252](../http/part-11.md#api-252) `GET /v1/mobile/metalayzer/materials`
- **ERP tekshiruvi** [`materials`:126](../../../src/http/handlers/metalayzer.rs#L126)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:312](../../../src/db/postgres_gscale_receipt_store.rs#L312) |
