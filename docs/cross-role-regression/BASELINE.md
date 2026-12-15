# Dastlabki sinov

2026-12-15. ERP `f0ac7cb3ba6118d068049b35b887e7d8f303ad6d`, V2 `23d3404308e5d666e50a5a6733ccb436229fb366`. Dastlabki auditdagi E00–E18 va V1–V4 tanlovlari qayta bajarildi. V5 qo‘shimcha mobil qamrov. Faqat tanlangan to‘plamlar sanaldi. [Buyruqlar va log hash qiymatlari](coverage/baseline-commands.csv) hamda [nomma-nom natija](test-execution.csv).

| Repo | Tanlov | Ro‘yxat | Bajarildi | O‘tdi | Yiqildi | Ignored | Ishlatilmadi | Izoh |
|---|---|---:|---:|---:|---:|---:|---:|---|
| ERP | E00 | 17 | 17 | 17 | 0 | 0 | 0 |  |
| ERP | E01 | 267 | 267 | 267 | 0 | 0 | 0 |  |
| ERP | E02 | 87 | 86 | 85 | 1 | 1 | 0 | F3 |
| ERP | E02R | 1 | 1 | 0 | 1 | 0 | 0 | F3 takror |
| ERP | E03 | 10 | 10 | 9 | 1 | 0 | 0 | SQLite fixture |
| ERP | E03R | 10 | 10 | 10 | 0 | 0 | 0 | Bitta oqim |
| ERP | E04 | 6 | 6 | 6 | 0 | 0 | 0 |  |
| ERP | E05 | 23 | 23 | 23 | 0 | 0 | 0 |  |
| ERP | E06 | 61 | 61 | 61 | 0 | 0 | 0 |  |
| ERP | E07 | 27 | 27 | 27 | 0 | 0 | 0 |  |
| ERP | E08 | 12 | 12 | 12 | 0 | 0 | 0 |  |
| ERP | E09 | 35 | 35 | 35 | 0 | 0 | 0 |  |
| ERP | E10 | 26 | 26 | 26 | 0 | 0 | 0 |  |
| ERP | E11 | 5 | 5 | 5 | 0 | 0 | 0 |  |
| ERP | E12 | 14 | 14 | 14 | 0 | 0 | 0 |  |
| ERP | E13 | 14 | 14 | 14 | 0 | 0 | 0 |  |
| ERP | E14 | 1 | 1 | 1 | 0 | 0 | 0 |  |
| ERP | E15 | 35 | 35 | 35 | 0 | 0 | 0 |  |
| ERP | E16 | 4 | 4 | 4 | 0 | 0 | 0 |  |
| ERP | E17 | 33 | 33 | 33 | 0 | 0 | 0 |  |
| ERP | E18 | 7 | 7 | 7 | 0 | 0 | 0 |  |
| ERP | PG | 59 | 0 | 0 | 0 | 0 | 59 | Faqat ro‘yxat |
| V2 | V1 | 244 | 244 | 244 | 0 | 0 | 0 |  |
| V2 | V2 | 176 | 176 | 176 | 0 | 0 | 0 |  |
| V2 | V3 | 348 | 348 | 348 | 0 | 0 | 0 |  |
| V2 | V4 | 81 | 81 | 81 | 0 | 0 | 0 |  |
| V2 | V5 | 97 | 97 | 97 | 0 | 0 | 0 | Qo‘shimcha widget |

Takrorlarni bir marta hisoblash uchun repo, bajariladigan to‘plam va test nomi ishlatildi. ERP yakuniy 682 o‘tdi, 1 yiqildi, 1 ignored, 59 ta PostgreSQL testi faqat ro‘yxatga olindi. V2 946 ta o‘tdi. E03R va E02R auditga ikki marta kiritilmadi.

- [F3 va boshlang‘ich cheklovlar](existing-failures/README.md). Birinchi xato logi saqlandi. E03R bir oqimda oldingi 10 ta sinovdan o‘tdi.
- Avvalgi V1–V4 hisobida 852 qayd qilingan. Hozir 99 faylda 849 yakunlangan test mavjud. V1 da eski `expanded` logda `paddon checkout weighs and labels each unit (scan: true)` satri uch marta ortiq ko‘ringan. Parallel reporter bir vaqtda bajarilgan test nomini qayta ko‘rsatishi mumkin. Farqning sababini yakka nomdan aniqlab bo‘lmaydi. Joriy hisobda har bir JSON `testDone` bir marta olindi. `loading`, `setUpAll`, `tearDownAll` va yashirin yozuvlar chiqarildi.
- SQLite buyruqlariga `MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory:` va `MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory:` berildi. E03R avval tuzilgan ayni `--lib` binarida ishladi, jadvalda qayta yaratadigan Cargo buyrug‘i berilgan.
- Bazadagi hech bir foydalanuvchi ma’lumoti ishlatilmadi. Alohida PG manzili berilmagani uchun `--list` hisobga olinadi, ijro sifatida emas. Yangi HTTP testlar so‘rovni jarayon ichida routerga beradi. Eski ayrim testlar vaqtinchalik loopback transport ishlatadi.

## Uzilgan urinishlar

Bazaviy o‘lchovdan keyin 2026-12-15 kuni Mac qayta ishga tushdi. Dastlabki R01 kompilyatsiyasi, Cargo lock kutgan asl Rust tanlovi, V2 qayta sinovi va V01–06 takroriy nazoratining tugallanmagan loglarida yakuniy natija yo‘q. Ular hisobga qo‘shilmadi. Mutatsiya faqat SSDdagi alohida nusxada edi. O‘sha fayl avval asl manba bilan baytma-bayt tenglashtirildi. Takroriy Cargo build uchun bitta ishchi tanlandi.

## Qo‘shimcha boshlang‘ich tanlov

`E19` bilan birinchi E01 tanlovidagi, yangi regressiyalar qo‘shilishidan avval tuzilgan binar ishlatildi. `--list` 2 094 ta testni ko‘rsatdi, yangi `cross_role::resume` testi bu binarda yo‘q edi. 6/6 test o‘tdi. AppState konfiguratsiyasi, Flexo Lak marshruti, avvalgi va joriy xodim, qolip QR hamda ishlab chiqarish API chegarasini tekshiradi. E19 asosiy 682 ga qo‘shimcha. AppState testida mavjud sinov konfiguratsiyasidagi yaroqsiz manzil faqat qaysi ombor tanlanishini tekshiradi. Bu SQL ijrosi hisoblanmaydi.

Tarixiy mappingda ko‘rsatilgan yordamchi funksiya haqiqiy testni chaqiruvchi sifatida sanalmadi. `audit_source` da asl funksiya va qator, `test_function` da chaqiradigan test, `executed_test` da ijro nomi turadi. Qo‘shimcha 36 ta PG testi asosiy 59 ta ro‘yxatidan tashqarida topildi. Ulardan 26 tasi asl lib binaridagi ro‘yxat bilan, 10 tasi manbadan tasdiqlandi. 2 ta alohida live socket testi tanlangan baseline tashqarisida. Ular `REFERENCED` sifatida alohida qayd etildi.
