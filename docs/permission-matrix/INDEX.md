# Permission Matrix · indeks

[Hisobot](README.md) · [Barcha amallar](end-to-end/README.md) · [Standart matritsa](permission-matrix.csv) · [PM dalillari](inconsistencies/README.md)

Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.

## Qanday topiladi

1. **Rolga huquq berish.** [Paketlar](roles/README.md) dan rolni, [katalog](permission-inventory.csv) dan kodni tanlang. [CAP → X](permissions/by-action.csv) orqali kirish yo‘llarini tekshiring. Login sharti, system role va custom grant alohida.
2. **Amalni tahrirlash.** [Ekran](mobile/screens.csv) yoki [HTTP usul va yo‘l](backend/endpoints.csv) orqali X raqamini toping. Masalan, [X126](end-to-end/07.md#x126) uchun `X126-A` standart rol–amal juftligi. [Custom misol](decision-tables/mismatches.csv) uchun unga maska ham qo‘shiladi. Bitta POST ichidagi buyruqlar, turli ekranlar va muqobil HTTP usullari bir nechta X ga tegishli bo‘lishi mumkin.
3. **Natijani o‘qish.** [Formula va rol harflari](permissions/aliases.md) doirasida `Route`, `Button`, `Mobile`, `Middleware` va `ERP grant` ni alohida kuzating. [Obyekt](decision-tables/objects.md) va holat sharti keyingi bosqichdir. `—` amal uchun shu o‘lchov yo‘qligini bildirishi mumkin.
4. **Dalilni tekshirish.** Har moduldagi X havolasi shu amal, UI manbasi, API, handler va testga boradi. [Test kaliti](test-coverage/README.md) bir yoki bir nechta dalilga ulanadi. [PM](inconsistencies/README.md) yagona topilma, `OBJ` tanlangan holat, `GWT-X126-C` shaklidagi *test ID* esa faqat [yetishmayotgan ssenariylar](missing-scenarios/scenarios.csv) faylida Custom test turini bildiradi. Boshqa jadvallarda oxirgi harf rol.

## Modul bo‘yicha

| Modul | X yo‘llar | Endpoint | Standart | Mos | Nomuvofiq | Ataylab | Noma’lum |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [02 · Rol va ruxsatni boshqarish](end-to-end/02.md) | 9 | 6 | 108 | 98 | 0 | 4 | 6 |
| [03 · Xodimlar, jamoalar va uskuna biriktirish](end-to-end/03.md) | 25 | 23 | 300 | 284 | 0 | 0 | 16 |
| [04 · Mashinalar, guruhlar va ishlab chiqarish sozlamalari](end-to-end/04.md) | 35 | 29 | 424 | 315 | 0 | 3 | 106 |
| [05 · Production Map, hisob va buyurtma](end-to-end/05.md) | 34 | 28 | 442 | 397 | 1 | 0 | 44 |
| [06 · Navbat, joy almashtirish, nazorat va yakunlash so‘rovlari](end-to-end/06.md) | 32 | 17 | 421 | 354 | 0 | 1 | 66 |
| [07 · Start, Pause, Resume, Merge, Finish va muzlatish](end-to-end/07.md) | 15 | 2 | 180 | 160 | 0 | 0 | 20 |
| [08 · Cancel Start, Temporary Pause, Re-pause, Reopen, Reclose va WIP qaytarish](end-to-end/08.md) | 10 | 8 | 120 | 118 | 0 | 0 | 2 |
| [09 · WIP, opening WIP, QR, kunlik tarix va output](end-to-end/09.md) | 31 | 16 | 391 | 310 | 0 | 0 | 81 |
| [10 · Bosma preflight, qolip, astatka va qatlam jurnali](end-to-end/10.md) | 24 | 13 | 289 | 237 | 0 | 1 | 51 |
| [11 · Material yetkazish, bevosita sarflash va biriktirish so‘rovlari](end-to-end/11.md) | 13 | 9 | 157 | 147 | 0 | 0 | 10 |
| [12 · Xomashyo qoidalari, buyurtmaga biriktirish, stock va qayta chop etish](end-to-end/12.md) | 26 | 21 | 340 | 313 | 0 | 3 | 24 |
| [13 · Paddon, rulonlar, chop, qulf va omborga topshirish](end-to-end/13.md) | 30 | 24 | 370 | 297 | 0 | 1 | 72 |
| [14 · Ta’minot topshiriqlari, metalayzer va xomashyo kesish](end-to-end/14.md) | 18 | 10 | 216 | 208 | 0 | 8 | 0 |
| [15 · Xomashyo paddoni va rulon izohlari](end-to-end/15.md) | 10 | 8 | 120 | 120 | 0 | 0 | 0 |
| [16 · Ishlab chiqarish omborlari, harakat va transferlar](end-to-end/16.md) | 40 | 23 | 520 | 397 | 0 | 2 | 121 |
| [17 · Tayyorlov jamoasi, apparat va mas’uliyat](end-to-end/17.md) | 27 | 19 | 324 | 275 | 1 | 0 | 48 |
| [18 · Tayyorlov output jurnali va skaner eslatmasi](end-to-end/18.md) | 14 | 11 | 169 | 150 | 0 | 7 | 12 |
| [19 · Tayyorlov buyurtmalari, bichim va jonli navbat](end-to-end/19.md) | 28 | 19 | 336 | 324 | 1 | 0 | 11 |
| [20 · Formula, retsept, seriyo va ulushlar](end-to-end/20.md) | 23 | 21 | 276 | 264 | 0 | 0 | 12 |
| [21 · Tayyorlov xomashyosi, kirim, bekor qilish va sarf](end-to-end/21.md) | 14 | 13 | 168 | 144 | 0 | 0 | 24 |
| [22 · Qaytarilgan bo‘yoq va Bo‘yoqchi](end-to-end/22.md) | 8 | 7 | 96 | 63 | 1 | 0 | 32 |
| [23 · GScale, RPS, tara va yorliq](end-to-end/23.md) | 13 | 12 | 169 | 143 | 0 | 0 | 26 |
| [24 · Rezka repack, split va umumiy stock QR](end-to-end/24.md) | 5 | 5 | 61 | 51 | 0 | 0 | 10 |
| [25 · Chiqindi, astatka, tara va qabul](end-to-end/25.md) | 18 | 15 | 216 | 198 | 2 | 15 | 1 |
| [26 · Qolip katalogi, order, spetsifikatsiya va axborot](end-to-end/26.md) | 15 | 13 | 182 | 147 | 0 | 0 | 35 |
| [27 · Qolip to‘plamlari, mahsulot transferi va qayta ishlash](end-to-end/27.md) | 12 | 10 | 144 | 130 | 0 | 0 | 14 |
| [28 · Qolip paddoni, arxiv va tekshiruv](end-to-end/28.md) | 23 | 14 | 276 | 244 | 0 | 0 | 32 |
| [29 · Qolip bloklari, uya QR, ko‘chirish va ishchiga berish](end-to-end/29.md) | 20 | 17 | 241 | 213 | 1 | 0 | 27 |
| [30 · Ishlab chiqarish xodimini yaratish, guruh berish va rol oynasi](end-to-end/30.md) | 19 | 16 | 231 | 210 | 0 | 0 | 21 |
| [31 · Ishlab chiqarish katalogi, mahsulot guruhi va Combo](end-to-end/31.md) | 22 | 17 | 288 | 280 | 0 | 1 | 7 |
| [32 · Umumiy sozlamalar va orderlarni tiklash chegarasi](end-to-end/32.md) | 4 | 3 | 48 | 48 | 0 | 0 | 0 |
| [33 · Login va profil orqali grantlarni yetkazish](end-to-end/33.md) | 2 | 2 | 28 | 28 | 0 | 0 | 0 |

Endpointlar bir necha modulda qayta ishlatiladi. Jami **429** takrorsiz usul–manzil va **7 651** rol–amal juftligi.

## Rol bo‘yicha

| Belgi | Principal | Standart | Mos | Nomuvofiq | Ataylab | Noma’lum | Custom N maska |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | aparatchi | 619 | 543 | 0 | 5 | 71 | 1 282 |
| R | rezka_master | 619 | 541 | 1 | 0 | 77 | 128 |
| T | tayyorlov_masteri | 619 | 530 | 0 | 5 | 84 | 6 |
| I | tayyorlov_ishchisi | 619 | 578 | 2 | 4 | 35 | 2 |
| B | brigader | 619 | 507 | 2 | 7 | 103 | 104 |
| D | admin | 619 | 440 | 0 | 8 | 171 | 833 |
| M | material_taminotchi | 619 | 540 | 0 | 1 | 78 | 808 |
| H | homashyo_rezkachi | 619 | 568 | 0 | 6 | 45 | 0 |
| Z | metalayzer | 619 | 571 | 0 | 3 | 45 | 0 |
| W | chiqindi_qabulchi | 619 | 572 | 0 | 1 | 46 | 0 |
| Q | qolipchi | 619 | 541 | 0 | 1 | 77 | 0 |
| Y | boyoqchi | 619 | 573 | 1 | 0 | 45 | 3 |
| S | sales_manager | 116 | 82 | 1 | 4 | 29 | 8 |
| L | werka | 107 | 81 | 0 | 1 | 25 | 5 |

Standart ustunlari bitta tizim paketiga tegishli. Custom N ustunida mahalliy maskalar soni. Bitta rolga tegishli natijalarda ham bir xil samarali paket takrorlanishi mumkin.

## Test bo‘shliqlari

Quyidagi sonlar aniq test dalili topilmagan yoki alohida amal uchun yetarlicha tasdiqlanmagan holatlardir. Oiladagi bitta test barcha amallarni qoplamaydi.

| Mezon | Oilada ERP | Oilada Flutter | Oilada kamida bittasi | Amalda ERP | Amalda Flutter | Amalda kamida bittasi |
| --- | --- | --- | --- | --- | --- | --- |
| Ijobiy | 8 | 7 | 11 | 437 | 440 | 458 |
| Rad | 15 | 46 | 51 | 566 | 603 | 606 |
| Chegara | 15 | 24 | 32 | 558 | 583 | 592 |
| Rol | 20 | 50 | 55 | 470 | 564 | 567 |
| Custom | 91 | 95 | 97 | 612 | 617 | 617 |
| Qo‘shni regressiya | 7 | 17 | 18 | 19 | 61 | 63 |

## Fayllar

| Fayl | Mazmuni |
| --- | --- |
| [permission-matrix.csv](permission-matrix.csv) | To‘liq 25 ustun. Scenario ID bilan qidiring. |
| [permission-inventory.csv](permission-inventory.csv) | CAP-01–52, enum, katalog, paket, handler va Dart ishlatish joylari. |
| [roles/README.md](roles/README.md) | Principal, default, tizim paketi, login, maxsus scope. |
| [permissions/README.md](permissions/README.md) | Katalogdagi default guruhlar va ruxsatlar. |
| [permissions/aliases.md](permissions/aliases.md) | Rol belgilari, AND, OR, inkor va formulalar. |
| [permissions/by-action.csv](permissions/by-action.csv) | Bitta CAP dan barcha ta’sirlanishi mumkin bo‘lgan X amallariga. |
| [backend/README.md](backend/README.md) | Autentifikatsiya, rol middleware, admin istisnosi, DB va assignment. |
| [backend/endpoints.csv](backend/endpoints.csv) | Usul va manzil, B/R/S/I yo‘l filtri, variantlar va handler. |
| [backend/out-of-scope.csv](backend/out-of-scope.csv) | Kiritilmagan router yozuvlari va sababi. |
| [mobile/README.md](mobile/README.md) | Login JSON, SessionProfile, menyu va navigatsiya. |
| [mobile/routes.csv](mobile/routes.csv) | 139 ta nomlangan manzil, rol istisnolari, AppRouter. |
| [mobile/navigation.csv](mobile/navigation.csv) | Matritsadagi 83 route uchun AppRoutes ishlatilgan satrlar. |
| [mobile/screens.csv](mobile/screens.csv) | Ekran sinfi, ta’rifi, route, X raqamlari. |
| [mobile/call-sites.csv](mobile/call-sites.csv) | UI va API manbalari. Qo‘shimcha chaqiruvlar nomzodlari. |
| [mobile/unconfirmed.csv](mobile/unconfirmed.csv) | 34 ta mobil yo‘li noma’lum amal. |
| [end-to-end/README.md](end-to-end/README.md) | Inson o‘qishi uchun Markdown matritsasi. Har modul va X sarlavhasi bog‘langan. |
| [end-to-end/actions.csv](end-to-end/actions.csv) | Bir X uchun bitta qator. UI, API, guard, business, DB va test. |
| [decision-tables/README.md](decision-tables/README.md) | Mahalliy to‘plam tanlovi, raqamlar va maska o‘quvchi Python misoli. |
| [decision-tables/standard.csv](decision-tables/standard.csv) | Standart rol va amal uchun beshta filtr. |
| [decision-tables/aparatchi.csv](decision-tables/aparatchi.csv) | System paket va assignment mavjud emasligi taqqoslanadi. |
| [decision-tables/intent.md](decision-tables/intent.md) | Standart paketdagi 46 ta maqsadli farq. |
| [decision-tables/combinations.csv](decision-tables/combinations.csv) | Lokal maskalarning to‘liq trace va status satri. |
| [decision-tables/counts.csv](decision-tables/counts.csv) | Har bir juftlikda k, 2^k, to‘siqlar va natijalar. |
| [decision-tables/unique-effective.csv](decision-tables/unique-effective.csv) | Takroriy samarali grantlarni chiqargandagi natija. |
| [decision-tables/examples.csv](decision-tables/examples.csv) | Har bir tanlangan qaror yo‘nalishi uchun ixcham misol. |
| [decision-tables/mismatches.csv](decision-tables/mismatches.csv) | 85 rol–amal juftligi uchun 3 179 custom N va minimal misoldan bittasi. |
| [decision-tables/global-controls.csv](decision-tables/global-controls.csv) | 52 alohida kod va barcha kodlar bilan qo‘shimcha tekshiruv. |
| [decision-tables/route-profiles.csv](decision-tables/route-profiles.csv) | Parser va route uchun 912 bevosita sintetik kirish. |
| [decision-tables/queue-state.csv](decision-tables/queue-state.csv) | Live policy va Dart allowed_actions a’zoligi. |
| [decision-tables/assignment.csv](decision-tables/assignment.csv) | Apparat va biriktirilgan ID juftliklari. |
| [decision-tables/objects.md](decision-tables/objects.md) | Egalik, holat, boshqa actor va fallback dalillari. |
| [decision-tables/objects.csv](decision-tables/objects.csv) | 98 ta tanlab tekshirilgan chegara, fayl, funksiya va test. |
| [decision-tables/actors.csv](decision-tables/actors.csv) | 280 juft actor, mahalliy filtr va flag qarori. |
| [decision-tables/fallbacks.csv](decision-tables/fallbacks.csv) | Paddonda sakkizta sintetik lock va ruxsat maydoni holati. |
| [test-coverage/README.md](test-coverage/README.md) | Test o‘lchovlari va ishlatilgan Rust test tanalari. |
| [test-coverage/rules.csv](test-coverage/rules.csv) | Har bir X uchun 12 ta test katagi. |
| [test-coverage/families.csv](test-coverage/families.csv) | 102 qoida oilasi bo‘yicha yig‘ma jadval. |
| [test-coverage/tests.csv](test-coverage/tests.csv) | Bitta test joyi, nomi, commit va oilalari. |
| [test-coverage/literal-candidates.csv](test-coverage/literal-candidates.csv) | Yo‘l yoki yordamchi nomi bo‘yicha izlash natijalari. Mustaqil qoplama dalili sifatida olinmadi. |
| [missing-scenarios/README.md](missing-scenarios/README.md) | 53 ta PM uchun Given / When / Then. |
| [missing-scenarios/scenarios.csv](missing-scenarios/scenarios.csv) | 2 903 ta amal–o‘lchov uchun aniq tekshiruv tavsifi. |
| [inconsistencies/README.md](inconsistencies/README.md) | PM-001–053, A–M, ustuvorlik, dalil va ishonch. |
| [inconsistencies/findings.csv](inconsistencies/findings.csv) | Barcha topilmalarni saralash uchun CSV. |
| [open-questions/README.md](open-questions/README.md) | Zidlikdan mustaqil hal qilinadigan siyosat savollari. |
| [PROGRESS.md](PROGRESS.md) | Inventar, 32 modul va umumiy tekshiruv. |

ERP manbalari `/Volumes/Samsung990P/Accord_project/mini_rs_erp`, Dart manbalari `/Volumes/Samsung990P/Accord_project/accord_mobile_v2` ildiziga nisbatan. `src/`, `crates/` va `tests/` ERP ga, `lib/` va `test/` V2 ga tegishli. Satrlarda ko‘rsatilgan manzilni yuqoridagi commitda o‘qing. Modulning umumiy manbalari har bir X yozuvidagi aniq kirish nuqtasini to‘ldiradi.
