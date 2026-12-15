# Audit holati · 2026-12-15

[Auditor uchun kirish](README.md) · [Amallar indeksi](INDEX.md) · [Qamrov](TESTS.md) · [Yangilash](README.md#yangilash)

**29 modul, 284 qoida** · 201 VERIFIED · 70 IMPLEMENTED · 13 CONFLICT

- **Saqlangan** — rollar va huquqlar inventari, operatsiyalar, qaror jadvallari, holat o‘tishlari, kirish yo‘llari, SQL va test izlari, o‘zgarish oqibatlari, tafovutlar, savollar va avvalgi izlanishdagi 24 holat.
- **Holat** — rejalashtirilgan 29 modul bo‘yicha hujjatlashtirish va katalog ichki tekshiruvi yakunlandi. Auditda ochiq qolgan holatlar quyida berilgan.
- **Tekshirilayotgan modullar** — yo‘q.
- **Qolgan modullar** — tanlangan ishlab chiqarish doirasidagi rejalashtirilgan modullar saqlandi. Savdo va omborning mustaqil jarayonlari doiradan tashqarida.
- **Tayanch commitlar** — ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb`, V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.
- **Qo‘shimcha tekshiruv** — [ERP `ac1689cb`, V2 `d7e8ed9b`](README.md#qoshimcha-dalillar). [Rezka](cross-role.md#juftliklar) uchun 6 ta yo‘nalish xizmatda, V2 da 18 ta mijoz va ekran misoli o‘tdi.
- **Kirishlar** — 447 ta HTTP usuli va yo‘l jufti, 418 tasi uchun V2 chaqiruvchi yoki callback ko‘rildi. 8 tasida API dan yuqoridagi bog‘lanish, 21 tasida mijoz usuli topilmadi. [Ochiq yo‘llar](layers.md#mijoz-yolining-chegaralari).
- **Ijrochi va takror** — 284 kartaning iziga tayinlov, teskari yo‘l yoki parallel bajarish chegarasi yozildi.
- **Aloqalar** — [852 qoida havolasi](dependencies.md), 463 tasi modullararo. Har bir karta uchun [qo‘shimcha sinov](TESTS.md) va unga tegishli kod izi berilgan.

## Tugallangan modullar

Hujjatlangan operatsiyalar bo‘yicha sonlar. V, I va C tegishli ravishda VERIFIED, IMPLEMENTED va CONFLICT. “Tayanchsiz” ustuni I va C ni qayta jamlaydi. Har bir yozuvga o‘tilganda qaysi shart va qatlam sinalganini ko‘rish mumkin.

| Modul | Karta | V | I | C | Tayanchsiz | Bog‘lanishlar |
|---|---|---|---|---|---|---|
| [Rollar va ruxsatlar](rules/access.md) | 16 | 15 | 0 | 1 | 1 | [Iz](trace/access.md) · [Test](coverage/access.md) |
| [Uskuna va xodim](rules/machine.md) | 13 | 12 | 1 | 0 | 1 | [Iz](trace/machine.md) · [Test](coverage/machine.md) |
| [Navbat va reja](rules/queue.md) | 8 | 7 | 0 | 1 | 1 | [Iz](trace/queue.md) · [Test](coverage/queue.md) |
| [Ish sikli](rules/run.md) | 8 | 8 | 0 | 0 | 0 | [Iz](trace/run.md) · [Test](coverage/run.md) |
| [Pauza va ijrochi almashuvi](rules/pause.md) | 8 | 8 | 0 | 0 | 0 | [Iz](trace/pause.md) · [Test](coverage/pause.md) |
| [Start va skanni qaytarish](rules/cancel.md) | 6 | 0 | 5 | 1 | 6 | [Iz](trace/cancel.md) · [Test](coverage/cancel.md) |
| [Yopish va qayta ochish](rules/close.md) | 7 | 3 | 4 | 0 | 4 | [Iz](trace/close.md) · [Test](coverage/close.md) |
| [Xarita va buyurtma](rules/map.md) | 17 | 12 | 3 | 2 | 5 | [Iz](trace/map.md) · [Test](coverage/map.md) |
| [WIP va kelib chiqish](rules/wip.md) | 6 | 6 | 0 | 0 | 0 | [Iz](trace/wip.md) · [Test](coverage/wip.md) |
| [QR va chop etish](rules/qr.md) | 5 | 4 | 1 | 0 | 1 | [Iz](trace/qr.md) · [Test](coverage/qr.md) |
| [Rezka natijalari](rules/rezka.md) | 6 | 5 | 0 | 1 | 1 | [Iz](trace/rezka.md) · [Test](coverage/rezka.md) |
| [Material va sarf](rules/material.md) | 11 | 8 | 2 | 1 | 3 | [Iz](trace/material.md) · [Test](coverage/material.md) |
| [Miqdor va hisob](rules/calc.md) | 7 | 7 | 0 | 0 | 0 | [Iz](trace/calc.md) · [Test](coverage/calc.md) |
| [Tarix va jurnallar](rules/history.md) | 13 | 9 | 4 | 0 | 4 | [Iz](trace/history.md) · [Test](coverage/history.md) |
| [Tayyorlov ishlab chiqarishi](rules/prep.md) | 16 | 2 | 14 | 0 | 14 | [Iz](trace/prep.md) · [Test](coverage/prep.md) |
| [Tayyorlov kesimi](rules/cut.md) | 12 | 2 | 10 | 0 | 10 | [Iz](trace/cut.md) · [Test](coverage/cut.md) |
| [Retsept va reja](rules/formula.md) | 8 | 2 | 6 | 0 | 6 | [Iz](trace/formula.md) · [Test](coverage/formula.md) |
| [Xomashyoni bo‘lish](rules/split.md) | 7 | 4 | 2 | 1 | 3 | [Iz](trace/split.md) · [Test](coverage/split.md) |
| [Paddon va ombor chegarasi](rules/paddon.md) | 15 | 8 | 6 | 1 | 7 | [Iz](trace/paddon.md) · [Test](coverage/paddon.md) |
| [Qolip aylanishi](rules/qolip.md) | 14 | 13 | 1 | 0 | 1 | [Iz](trace/qolip.md) · [Test](coverage/qolip.md) |
| [Chiqindi](rules/waste.md) | 9 | 2 | 5 | 2 | 7 | [Iz](trace/waste.md) · [Test](coverage/waste.md) |
| [Metalayzer](rules/metal.md) | 3 | 3 | 0 | 0 | 0 | [Iz](trace/metal.md) · [Test](coverage/metal.md) |
| [Bo‘yoq qaytarish](rules/paint.md) | 5 | 5 | 0 | 0 | 0 | [Iz](trace/paint.md) · [Test](coverage/paint.md) |
| [Aloqa va sinxronlash](rules/sync.md) | 13 | 10 | 1 | 2 | 3 | [Iz](trace/sync.md) · [Test](coverage/sync.md) |
| [Tarozi, kirim va partiya](rules/batch.md) | 8 | 8 | 0 | 0 | 0 | [Iz](trace/batch.md) · [Test](coverage/batch.md) |
| [Xomashyo va inventar harakati](rules/stock.md) | 17 | 17 | 0 | 0 | 0 | [Iz](trace/stock.md) · [Test](coverage/stock.md) |
| [O‘quv buyurtmalari](rules/train.md) | 8 | 4 | 4 | 0 | 4 | [Iz](trace/train.md) · [Test](coverage/train.md) |
| [Hisob andozasi va birgalikdagi bosma](rules/plan.md) | 9 | 8 | 1 | 0 | 1 | [Iz](trace/plan.md) · [Test](coverage/plan.md) |
| [Mahsulot va guruh chegarasi](rules/catalog.md) | 9 | 9 | 0 | 0 | 0 | [Iz](trace/catalog.md) · [Test](coverage/catalog.md) |

## Yakuniy tekshiruv

| Nima solishtirildi | Natija |
|---|---|
| [Indeks](INDEX.md), qoida, iz va qamrov | 284 noyob ID va nom. Har birida bitta karta, bitta iz, bitta test bo‘limi va kamida bitta ochiq ssenariy. 29 modul bo‘yicha status va qamrov yig‘indilari mos. |
| [Rollar](roles.md), [V2 kirishlari](navigation.md), [HTTP](HTTP.md), [SQL](database.md) | Kartalarga 854 rol, 339 navigatsiya, 616 HTTP, 1102 jadval yoki ko‘rinish bog‘lanishi. Teskari indekslarda farq topilmadi. |
| [Manba](SOURCES.md) va [sinov nomlari](TEST-INDEX.md) | 447 usul va yo‘l jufti, router, handler, 174 ta SQL obyektining ta’rifi tekshirildi. 1286 ta test yoki yordamchi tekshiruv satri 1414 marta kartalarga bog‘langan. Natija va nomlari teskari indeksga mos. |
| [Tasdiqlangan xulq](TESTS.md) | 180 ta kartaning asosiy tayanchi ERP, 21 tasiniki V2. Qolgan 83 ta karta uchun alohida ochiq dalil yoki tafovut mavjud. |
| Havola va raqamlar | 222 hujjatdagi ichki bo‘limlar, fayl, satr diapazoni, bo‘sh satr va ko‘rsatilgan raqamlar solishtirildi. Jadval ustunlari, orqaga o‘tish, status va asosiy dalil mosligi tekshirildi. |

Tekshirish katalogning saqlangan nusxasiga tegishli. O‘sha satrga havola ochilishi domenning to‘g‘riligini yoki barcha shartlar amalda bajarilganini isbotlamaydi. [Dalil chegarasi](README.md#dalilni-talqin-qilish) va [qo‘shimcha sinovlarning versiyalari](README.md#qoshimcha-dalillar) hisobga olinadi.

## Tekshirilmagan hududlar

- [Amalda bajarilgan sinovlar](test-runs.md) — Rust 1336 o‘tdi, 3 takror yiqildi, 12 ignored. Besh targetdagi yettita joyda `FormulaLine.additive` yetishmaydi. Flutter 3291 misol o‘tdi. Bu ikki reponing barcha testlari natijasi emas.
- [Qamrov](TESTS.md#sinov-yetishmagan-joylar) — 3 ta kartada bevosita sinov topilmadi, 4 tasida faqat ijobiy misol. 276 ta qisman. [BR-REZKA-003](rules/rezka.md#br-rezka-003) sonli chegaralari to‘liq bo‘lsa ham yangilangan ekranga qaytish ochiq.
- [Qarama-qarshiliklar](inconsistencies.md) va [biznes savollari](open-questions.md) yopilmadi. Noma’lum talablar va oldingi versiyalar bilan moslik uchun alohida tasdiq zarur.
- Haqiqiy PostgreSQL integratsiyasi, ikki mijozning parallel yozuvlari, to‘liq ERP va V2 oqimi, jonli tarmoq, tashqi tizim, printer, tarozi va qurilma sinalmagan. Ishchi baza, server va sessiyalarga tegilmadi.

## Keyingi aniq qadam

Bu auditdagi hujjat ishlari tugadi. Keyingi tekshiruv uchun eng muhim farqlardan biri [C-12](inconsistencies.md#c-12). [Q-19](open-questions.md#q-19) bo‘yicha Rezka masteri boshlagan ish uchun kutilgan huquqni aniqlashtirish kerak. Alohida test bazasida bir xil Rezka apparati va ikki mustaqil order bilan [Cancel Start](coverage/cancel.md#br-cancel-001) hamda [Re-pause](cross-role.md#juftliklar) uchun nazorat nuqtasi, dastlabki WIP egasi, keyingi harakat va takroriy so‘rov yozuvlarini solishtirish ochiq qolgan.
