# Regression tekshiruvining borishi

## To‘xtash nuqtasi · 2026-12-15

04-modulning ikki Rust sinovi va ularga tegishli 12 ta bog‘lanish tekshirildi. Bu oraliq natija. Faol jarayon, navbatdagi avtomatik test va push yo‘q. Production kodi, migratsiyalar va asl matritsa o‘zgartirilmadi.

| Modul | Saralandi | Bevosita o‘tdi | Qisman | Ijro yo‘q |
|---|---:|---:|---:|---:|
| 01 · Resume va Re-pause | 74 | 68 | 0 | 6 |
| 02 · Start, Cancel Start, Pause | 23 | 18 | 5 | 0 |
| 03 · Vaqtincha yechish | 40 | 40 | 0 | 0 |
| 04 · Finish, Reopen, Reclose va qaror | 30 | 8 | 13 | 9 |
| Jami | 167 | 134 | 18 | 15 |

- 938 dan 167 ta talab uchun dalil qayta ko‘rildi. Qolgan 771 ta holatdan 491 tasi P0, 280 tasi P1. Asl 1278 UNKNOWN ochiq qoldi. [Qamrov](coverage/metrics.csv) P0 da 241 → 375 / 1615, P1 da 97 → 97 / 938, umumiy 338 → 472 / 2553.
- 30 ta yangi Rust testidan 20 tasi o‘tdi, 10 ta PostgreSQL sinovi faqat kompilyatsiya va ro‘yxatdan o‘tdi. V2 da 54/54 test o‘tdi. 04-modulda 15 ta API va 5 ta widget testi. Oxirgi widget tanlovida 6 eski nazorat bilan 11/11. V2 da `completion_test.dart` ichidagi `if` bloki tuzatildi. Flutter tahlili xatosiz o‘tdi. Mavjud F3 alohida, 200 o‘rniga 403. Yangi production xatosi tasdiqlanmadi.
- [Mutatsiyalar](coverage/mutation-scores.csv) 44 ta to‘liq tekshirilgan holatda avval 11/44, yangi 44/44. Qo‘shimcha 33 ta aniqlandi. [R01](mutation-testing/R01.md) da Rezka master → Aparatchi olib tashlanganda 267 eski test o‘tdi, 7 yangi testdan 5 tasi yiqildi. Tiklangach 274/274.
- 18 ta mutatsiya yakuniy ballga kirmaydi. T01…T09 ning dastlabki kompilyatsiyasi va V22 ijrosi to‘xtatildi. V21 da eski va yangi testlar yiqildi, ammo tiklangach qayta ijro bo‘lmagani uchun hisoblanmadi. V21 va V22 uchun nusxadagi fayllar asl kod bilan teng. C01…C07 faqat reja. T10 hamda S01…S07 yakunlangan, tiklangan nazorat 37 + 7. [Ilk urinishlar](mutation-testing/attempts.csv) alohida saqlandi.
- CR-RECLOSE-004 sinovida yordamchi apparatchi uchun ochiq turgan tafsilot oynasini menyu deb, bevosita Navigator.pop orqali yopib yuborgan. Alohida takrorda ham faol bo‘lmagan notice elementi xatosi chiqdi. Test har ikki roldagi haqiqiy navigatsiyani va ekrandagi yopish tugmasini ishlatgach o‘tdi. Istisno tekshiruvi saqlandi.

### 04-modul natijasi va qolgan tekshiruvlar

- [Ikkita Rust testi](modules/finish.md#rust-sinovlari) o‘tdi. 8 ta CR-APPROVE holati bevosita, 4 ta CR-RECLOSE holati xizmat qatlamida tekshirildi. [FINISH-R buyrug‘i](coverage/test-commands.csv) va [ssenariy bog‘lanishlari](scenario-test-map.csv) yangilandi. Eski `04-unverified.patch`ni qo‘llamang.
- [PostgreSQL](blocked/README.md) sinovlari uchun ajratilgan server manzili yo‘q. [Reclose sinovi](../../tests/work_reactivation/cross_role.rs#L210) birinchi Resume boshqa xodimdan kelishini kutadi. Xotiradagi sinovda yangi chiqimsiz bu qadam rad etildi. PostgreSQL tekshiruvida ham dastlabki holatni alohida tekshirish lozim.
- [18 ta mutatsiya](mutation-testing/README.md) va [05–14 modullar](PRIORITY.md) qoldi. Avvalgi jurnallar va generatorlar SSD dagi `Accord_project/.tools/flutter-tmp/accord-crr.P0KV7kLQ` vaqtinchalik papkasida. Eski generatorlar FINISH-R natijalarini o‘chirib yuborishi mumkin. Manba sifatida commitdagi CSV fayllardan foydalan.

**Lokal commitlar** · ERP `3f3fbdfd`, `ac1689cb`, `2ac24c8f`, `057f3ea9`, `a388df3a`, `8f1db449`, `de378ab5`. V2 `d7e8ed9b`, `b6cedae6`, `5487c38b`, `f68a768d`, `66941947`.

## Avvalgi bosqichlar jurnali

Boshlanish nuqtasi 2026-12-15. ERP `f0ac7cb3`, V2 `23d34043`. Dastlabki auditga nisbatan src, lib yoki testlar o‘zgarmagan. CodeGraph refresh ikkala repo uchun OK. Muhim qarorlar haqiqiy funksiya va testlardan tekshirildi.

| Bosqich | Natija |
|---|---|
| Inventar | 2563 ID ichida 10 ta qo‘llanmaydi. 2553 ta tegishli. 1278 UNKNOWN alohida saqlandi. |
| Tanlov | 1275 ta oldindan ma’lum deb belgilangan talab ichidan 337 tasida test bor. Qolgan 938 ta ID qayta saralanadi. P0 da 322 + 336, P1 da 100 + 180. |
| Dastlabki tanlov | ERP E01 va Mobile V1 qayta bajarildi. CR-DETAIL-003 eski 403/200 ziddiyati E02 va E02R da takrorlandi. |
| Chegara | Ajratilgan PostgreSQL manzili tasdiqlanmadi. Ishchi 5432 ishlatilmadi. PG testlarida kompilyatsiya va ijro alohida hisoblanadi. |

## 01 · Resume va Re-pause

- 74 ta bo‘shliq qayta ko‘rildi. CR-RESUME-002…018 hamda CR-REPAUSE-002…006, 009…024, 027…050, 052…063. Dastlabki qamrovdagi ijobiy va qo‘shni holatlar ham qayta ishlatildi.
- 7 ta Rust domen, service va HTTP testi mustaqil nusxada bitta va uchta oqimda o‘tdi. Yangi 10 ta Flutter API va 8 ta widget testi o‘tdi. Yangi 2 ta PG testi kompilyatsiyadan o‘tdi, ishga tushirilmadi.
- 68 ta bo‘shliqda bevosita natija bor. CR-REPAUSE-045…050 bo‘yicha ayni kvitansiya takrori faqat PG testida, NOT_EXECUTED. [Modul](modules/resume-re-pause.md)
- ERP `3f3fbdfd`, V2 `d7e8ed9b`. Asl checkoutda 7/7 Rust va 18/18 V2. V2 tahlili toza. [R01](mutation-testing/R01.md) da oldingi 267 ta test o‘tkazib yuborgan teskari yo‘l xatosini yangi 7 ta testdan 5 tasi aniqladi. Tiklanganda 274/274. Mobil tanlovda avvalgi 5/8 va yangi 8/8.
- R02…R16 uchun asl, o‘chirilgan parametrli nazorat va tiklangan manbada 267 + 7 test o‘tdi. Eski tanlov 0/15, yangi tanlov 15/15 aniqladi. R03 da ssenariy nomi chiqmagan [birinchi urinish](mutation-testing/attempts.csv) alohida INVALID. Kuchaytirilgan assert CR-REPAUSE-005 va davom ettirgan master refini chiqardi.

## 02 · Start, Cancel Start va Pause

- 23 ta bo‘shliq saralandi. [Modul](modules/start-pause.md) va [IDlar](scenarios/validation.csv). ERP `2ac24c8f`, `057f3ea9`. V2 `b6cedae6`. Birinchi modulning xabarlarini aniqlashtirish `ac1689cb`.
- CR-START-016 service testi va 9 ta V2 testi o‘tdi. Uchta yangi Cancel Start SQL testi kompilyatsiyadan o‘tdi. Besh Cancel Start holatining to‘liq ijrosi alohida PostgreSQL kutadi.
- V09…V12 da eski tanlov 1/4, yangi 4/4. S01…S07 ning dastlabki tanlovida 5/7 aniqlandi. S02 va S03 uchun [test kuchaytirildi](modules/start-pause.md#biriktirish-boyicha-qayta-sinov).

## 03 · Vaqtincha yechish

- 40 ta bo‘shliq saralandi. [Qabul mezonlari](modules/temporary-pause.md). Olti juftlikda real kadrli 3 ta Rust service testi va qo‘shni 2 ta nazorat o‘tdi. PostgreSQL kvitansiya sinovi faqat kompilyatsiya qilindi. V2 da 7/7 yangi menyu testi o‘tdi.
- ERP `a388df3a`, V2 `5487c38b`. 137 ta saralangan holat ichida 126 ta bevosita ijro, beshta qisman qamrov va oltita bajarilmagan PG holati. V13…V15 uchun 12 ta avvalgi va 7 ta yangi nazorat tiklangach o‘tdi. Avvalgi tanlov 1/3, yangi tanlov 3/3.

## 04 · Tugatish

- [30 ta qabul mezoni](modules/finish.md) bo‘yicha vakolat, oldingi sessiya, uchinchi xodim va tugagan qaror holatlari ajratildi. ERP `8f1db449` da 4 ta PG testi ro‘yxatdan o‘tdi. V2 API da 15/15, V16…V20 da eski 3/5 va yangi 5/5. Asl va tiklangan tanlovda 35 + 15 ta test o‘tdi.
