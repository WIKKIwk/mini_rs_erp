# Metalayzer

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-metal) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/metal.md) · [Kirish va SQL](../trace/metal.md) · [Sinovlar](../coverage/metal.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-METAL-001

**Metalayzer materialini skanerlash** — ishlov uchun mavjud rulonni topish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`metalayzer`](../roles/metalayzer.md)
- **Kirish** [`GET /v1/mobile/metalayzer/material`](../http/part-11.md#api-251)
- **Shart va natija** Metalayzer va MetalayzerAccess, biriktirilgan ombor nomi, bo‘sh bo‘lmagan barcode → miqdor, ombor va is_metalayzer qaytadi.
- **Rad va istisno** Begona ombor, consumed, deleted yoki qty ≤ 0 yaroqsiz. V2 demo yoki boshqa rol bilan yubormaydi. O‘zgargan hisob yoki noto‘g‘ri kodli javob rad.
- **Ta’sir va saqlanadigan holat** Qidirish qoldiqni band qilmaydi. Belgilangan rulon qayta o‘qiladi. Skan yakuniy tasdiqni anglatmaydi.
- **ERP** [`src/http/handlers/metalayzer.rs:25`](../../../src/http/handlers/metalayzer.rs#L25) `authorize` · [`src/http/handlers/metalayzer.rs:49`](../../../src/http/handlers/metalayzer.rs#L49) `warehouses` · [`src/http/handlers/metalayzer.rs:185`](../../../src/http/handlers/metalayzer.rs#L185) `material`
- **V2** [`lib/src/core/api/metalayzer/mobile_api_metalayzer.dart:54`](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L54) `metalayzerScope` · [`lib/src/core/api/metalayzer/mobile_api_metalayzer.dart:106`](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L106) `_metalayzerRequest` · [`lib/src/app/access/route_access.dart:65`](../../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L65) `allows`
- **Saqlash** [`src/db/postgres_gscale_receipt_store.rs:178`](../../../src/db/postgres_gscale_receipt_store.rs#L178) `raw_material_stock_by_barcode`
- **Tekshiruv** **ERP** [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock`:274](../../../tests/metalayzer.rs#L274) · o‘tdi [E05](../test-runs.md#e05). [Testlar va yetishmagan ssenariy](../coverage/metal.md#br-metal-001) · [Iz](../trace/metal.md#br-metal-001)
- **O‘zgarish ta’siri** [BR-METAL-002](../rules/metal.md#br-metal-002) Metallashni tasdiqlash · [BR-STOCK-001](../rules/stock.md#br-stock-001) Inventar va joylarni o‘qish

## BR-METAL-002

**Metallashni tasdiqlash** — miqdorni sarflamasdan ishlov belgisini saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`metalayzer`](../roles/metalayzer.md)
- **Kirish** [`POST /v1/mobile/metalayzer/complete`](../http/part-11.md#api-250)
- **Shart va natija** Ruxsatli ombordagi musbat qoldiq, barcode bo‘yicha FOR UPDATE → is_metalayzer true, updated_at yangilanadi. Yangi miqdor talab qilinmaydi.
- **Rad va istisno** O‘chirilgan, sarflangan, begona yoki 0 rulon rad. V2 false yoki boshqa kod javobini muvaffaqiyat deb qabul qilmaydi.
- **Ta’sir va saqlanadigan holat** Takror true bo‘lsa UPDATE yo‘q. qty, UOM va band qilish maydoni saqlanadi. Mazkur yo‘lda teskari unmark yo‘q.
- **ERP** [`src/http/handlers/metalayzer.rs:224`](../../../src/http/handlers/metalayzer.rs#L224) `complete` · [`crates/mini_rs_gscale_domain/src/service/stock.rs:56`](../../../crates/mini_rs_gscale_domain/src/service/stock.rs#L56) `mark_raw_material_metalayzer`
- **V2** [`lib/src/core/api/metalayzer/mobile_api_metalayzer.dart:66`](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L66) `metalayzerComplete`
- **Saqlash** [`src/db/postgres_gscale_receipt_store.rs:232`](../../../src/db/postgres_gscale_receipt_store.rs#L232) `mark_raw_material_metalayzer` · [`migrations/postgres/0197_raw_material_metalayzer.sql:2`](../../../migrations/postgres/0197_raw_material_metalayzer.sql#L2) `mini_raw_material_stock` · [`src/db/postgres_gscale_receipt_store.rs:248`](../../../src/db/postgres_gscale_receipt_store.rs#L248) `mark_raw_material_metalayzer` · [`src/db/postgres_gscale_receipt_store.rs:254`](../../../src/db/postgres_gscale_receipt_store.rs#L254) `mark_raw_material_metalayzer` · [`src/db/postgres_gscale_receipt_store.rs:258`](../../../src/db/postgres_gscale_receipt_store.rs#L258) `mark_raw_material_metalayzer`
- **Tekshiruv** **ERP** [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock`:274](../../../tests/metalayzer.rs#L274) · o‘tdi [E05](../test-runs.md#e05). [Testlar va yetishmagan ssenariy](../coverage/metal.md#br-metal-002) · [Iz](../trace/metal.md#br-metal-002)
- **O‘zgarish ta’siri** [BR-METAL-001](../rules/metal.md#br-metal-001) Metalayzer materialini skanerlash · [BR-METAL-003](../rules/metal.md#br-metal-003) Metallanganlar tarixini varaqlash · [BR-SPLIT-002](../rules/split.md#br-split-002) Oddiy rulonni bo‘lish

## BR-METAL-003

**Metallanganlar tarixini varaqlash** — sarflangan rulonni ham topish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`metalayzer`](../roles/metalayzer.md)
- **Kirish** [`GET /v1/mobile/metalayzer/materials`](../http/part-11.md#api-252)
- **Shart va natija** Biriktirilgan omborlar, is_metalayzer true, deleted emas → ID bo‘yicha C tartibida cursor dan keyingi 1–100 qator, default 50. Qo‘shimcha qator keyingi sahifani bildiradi.
- **Rad va istisno** Consumed va nol miqdor ro‘yxatda bo‘lishi mumkin. V2 takroriy cursor, tasdiqsiz qator, eski hisob javobini qabul qilmaydi.
- **Ta’sir va saqlanadigan holat** O‘qish. Hisob almashganda oldingi sahifalar bekor qilinadi. Skan uchun mavjudlik filtri bundan qat’iyroq.
- **ERP** [`src/http/handlers/metalayzer.rs:126`](../../../src/http/handlers/metalayzer.rs#L126) `materials`
- **V2** [`lib/src/core/api/metalayzer/mobile_api_metalayzer.dart:69`](../../../../accord_mobile_v2/lib/src/core/api/metalayzer/mobile_api_metalayzer.dart#L69) `metalayzerMaterials`
- **Saqlash** [`src/db/postgres_gscale_receipt_store.rs:293`](../../../src/db/postgres_gscale_receipt_store.rs#L293) `metalayzer_materials`
- **Tekshiruv** **ERP** [`marked_material_list_is_scoped_paginated_and_includes_consumed_stock`:203](../../../tests/metalayzer.rs#L203) · o‘tdi [E05](../test-runs.md#e05). [Testlar va yetishmagan ssenariy](../coverage/metal.md#br-metal-003) · [Iz](../trace/metal.md#br-metal-003)
- **O‘zgarish ta’siri** [BR-METAL-001](../rules/metal.md#br-metal-001) Metalayzer materialini skanerlash · [BR-METAL-002](../rules/metal.md#br-metal-002) Metallashni tasdiqlash
