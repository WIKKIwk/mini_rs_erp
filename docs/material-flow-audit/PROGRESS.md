# Material oqimi auditi

2026-12-15. Kod bazasi ERP `a388df3a7a315f6b425e014141de86cd9a972102`, V2 `5487c38bc36dc87939d5d933c29f602477584c51`. Ishlab chiqarish kodi, testlar, migratsiyalar va boshqa auditlar o‘zgartirilmaydi. Faol PostgreSQL bilan aloqa yo‘q.

**Pauza, 2026-12-15.** To‘liq tugagan bosqichlar **0/24**. 01 va 02 bo‘yicha dastlabki ish saqlandi. 03–24 ochiq.

## Saqlangan natija

- [Metodika](METHODOLOGY.md) va audit chegaralari yozildi. Ikkala repoda CodeGraph holati tekshirildi. Avvalgi auditlar va 7/16 tajriba yo‘naltiruvchi manba sifatida ko‘rildi. Joriy koddagi nuqsonlar hali tasdiqlanmadi.
- [Sxema o‘quvchisi](scripts/schema.py) ERP dagi 0001–0242 migratsiyalarini PostgreSQL ga ulanmasdan o‘qidi. 242 fayldan 193 ta jadval va 5 ta view ta’rifi ajratildi. Bu doiraga vaqtinchalik va materialga aloqasiz jadvallar ham kiradi. Material obyektlari soni hali aniqlanmadi.
- Ustun, kalit, cheklov, indeks va trigger ta’riflari uchun manba fayl va satr saqlanadi. Majburiy olib tashlanadigan cheklovlardan mos kelmagani 0 ta. Natija faqat yuqori darajadagi ochiq DDL ni qamraydi. Funksiya, DO bloklari va vaqtinchalik jadvalning sessiya oxiridagi taqdiri bajarilmaydi. Haqiqiy baza holati bilan solishtirilmadi.
- SQL diagnostikasi, sintetik ssenariylar, Rust va Flutter testlari bu auditda bajarilmadi. Yangi test fayli yo‘q.

## Davom etish nuqtasi

1. **01 dan davom eting.** ERP ildizida Python 3.9+ va `pglast==7.25` mavjud muhitda `python3 -B docs/material-flow-audit/scripts/schema.py` JSON ni standart chiqishga beradi. Ushbu kesimda oxirgi satr ajratkichisiz JSON SHA-256 qiymati `bebc2454edcae9406d60bdcbc2bba7d2555b5e4fb439664cdea3ba6c18cf7613`. Hosila fayl va tashqi paketlar commitga kiritilmadi.
2. Avval `material-entity-inventory.csv` uchun biznes obyektlarini ajrating. `mini_raw_material_stock`, `mini_raw_material_assignments`, `mini_order_run_sessions`, `mini_progress_batches`, `mini_opening_wip_batches` va `mini_scanned_wip_inputs` dan boshlang. Rust va V2 modelini jadval yoki JSON dagi dalilga bog‘lang. 02 da FK, JSON va hisoblab topiladigan bog‘lanishlarni alohida belgilang, ER diagrammani tuzing.
3. Keyingi tahlil uchun muhim farq bor. [0184](../../migrations/postgres/0184_scanned_wip_inputs.sql#L3) da skan holati, ikki voqea ko‘rsatkichi va qaytarish tokeni bor. [ProgressBatchInputLink](../../src/core/production_map/progress_session/progress.rs#L204) manba ID sini saqlaydi, har bir manbadan sarflangan miqdor bu strukturada yo‘q. Boshqa yozuvlarda miqdor dalili borligi hali tekshirilmagan. 08, 09 va 13 da `tests/cancel_start/scanned_wip.rs` va `tests/cancel_start.rs` orqali eski noaniq sarf va yangi ishlatilmagan rulon holatlarini alohida tekshiring.

## Bosqichlar

| № | Tekshiruv | Holat | Natija |
| --- | --- | --- | --- |
| 01 | Material obyektlarini sanash | Qisman | Jadval va model nomlari ko‘rildi. Obyektlar ro‘yxati va CSV qolgan. |
| 02 | PostgreSQL bog‘lanishlari | Qisman | DDL o‘qildi. Materialga tegishli FK va boshqa aloqalar tahlili hamda ER diagramma qolgan. |
| 03 | Material identifikatori | Ochiq | — |
| 04 | QR yaratish, o‘qish va qayta chop etish | Ochiq | — |
| 05 | Material holatlari | Ochiq | — |
| 06 | Ishlab chiqarish bosqichlari | Ochiq | — |
| 07 | Miqdor va og‘irlik hisobi | Ochiq | — |
| 08 | Ko‘p kirimli sessiyalar | Ochiq | — |
| 09 | Kelib chiqish va avlodlar | Ochiq | — |
| 10 | Bo‘lish | Ochiq | — |
| 11 | Birlashtirish va yangi kirim | Ochiq | — |
| 12 | Startni bekor qilish | Ochiq | — |
| 13 | Bitta materialni qaytarish | Ochiq | — |
| 14 | Boshlang‘ich WIP | Ochiq | — |
| 15 | Eski yozuvlar | Ochiq | — |
| 16 | Ijrochi va egalik | Ochiq | — |
| 17 | Paddon va bobina | Ochiq | — |
| 18 | Tuzatish va tarix | Ochiq | — |
| 19 | Invariantlar | Ochiq | — |
| 20 | Faqat o‘qish diagnostikasi | Ochiq | — |
| 21 | Mustaqil simulyatsiya | Ochiq | — |
| 22 | Test qamrovi | Ochiq | — |
| 23 | Topilmalarning dalillari | Ochiq | — |
| 24 | Yakuniy tekshiruv va hisobot | Ochiq | — |
