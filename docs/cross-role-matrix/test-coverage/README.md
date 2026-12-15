# Test qamrovi

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

[Bajarilgan tanlovlar](runs.md) · [Aniq assertlar](assertions.csv) · [Amal va yo‘nalish kesimi](../role-pairs/coverage.csv) · [Yetishmayotgan sinovlar](../missing-scenarios/README.md)

## Sanash birligi

| Birlik | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum |
|---|---|---|---|---|---|---|
| Noyob yo‘nalish, 12 rol | 128 | 1 | 107 | 18 | 2 | 0 |
| Noyob yo‘nalish, S/W bilan | 155 | 2 | 126 | 25 | 2 | 0 |
| Amal va yo‘nalish, 12 rol | 1661 | 87 | 821 | 750 | 2 | 1 |
| Amal va yo‘nalish, S/W bilan | 1765 | 95 | 867 | 800 | 2 | 1 |
| Tegishli CR ssenariy | 2553 | 338 | 953 | 1259 | 2 | 1 |

| Birlik | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum |
|---|---|---|---|---|---|---|
| Amal × to‘liq yo‘l, 12 rol | 1891 | 124 | 804 | 960 | 2 | 1 |
| Amal × to‘liq yo‘l, S/W bilan | 2009 | 132 | 858 | 1016 | 2 | 1 |
| Shundan ikki qadam | 1650 | 116 | 774 | 757 | 2 | 1 |
| Shundan uch qadam | 356 | 14 | 84 | 258 | 0 | 0 |
| Shundan to‘rt qadam | 3 | 2 | 0 | 1 | 0 | 0 |

[To‘liq yo‘l hisobi](../role-pairs/paths.csv) butun ssenariydagi profil tartibini bir marta sanaydi. Masalan, A1 → R1 → A1 bilan A1 → R1 → A2 ikki xil yo‘l. Boshqa shart bilan takrorlangan ayni rollar bitta yo‘l bo‘lib qoladi. Har rolning birinchi ko‘ringan refi shu yo‘l ichida 1 deb belgilanadi. Shuning uchun T1 → P2 va T1 → P1 bitta rol yo‘li, lekin ombori farqli ikki ssenariy. Avvalgi jadvaldagi amal × yo‘nalish esa zanjirlarni qo‘shni juftliklarga bo‘ladi.

Bir rol ichida aynan bir shaxs va boshqa shaxs ikkita yo‘nalish. Uch qadamli zanjirning har qo‘shni o‘tishi tegishli yo‘nalishlarga qo‘shiladi, lekin IDning o‘zi bir marta sanaladi. Guruhda kamida bir CONFLICT bo‘lsa shu ustunga tushadi. Barcha tegishli IDlarda to‘liq assert bo‘lsa COVERED. Ayrim holatlar yoki faqat bir qismi sinalgan bo‘lsa PARTIALLY_COVERED. Bevosita dalil yo‘q bo‘lsa NOT_COVERED. Faqat aniqlanmagan hukm qolsa UNKNOWN. Qamrov shu auditda ajratilgan holatlarga nisbatan hisoblangan.

- **COVERED** · Aynan shu profil, holat va hal qiluvchi natija uchun assert bor. PostgreSQL talab qilgan test ham o‘qilgan assert bo‘yicha shu yerda bo‘lishi mumkin. Bajarilganini actual_verified ko‘rsatadi. To‘liq V2 → real server → real PostgreSQL sinovi degani emas.
- **PARTIALLY_COVERED** · Shu guard, hisob, status yoki oldingi bosqichga test bor. Boshqa texnologiya, boshqa actor, faqat maket yoki bitta qadam butun ssenariyni tasdiqlamaydi. Shuning uchun aniq kombinatsiyaning test natijasi ko‘pincha UNKNOWN.
- **NOT_COVERED** · Tekshirilgan testlarda aynan qarorni sinaydigan mos assert topilmadi. Yaqin testdan foydalanish uchun havola qoldirilgan.
- **CONFLICT** · Bitta aniq qarorda test bilan kuzatuv yoki ikki qatlamdagi test talabi mos kelmaydi. F3 va F6. Qolgan topilmalar testlar orasidagi ziddiyat bo‘lishi shart emas.
- **UNKNOWN** · Faol port va fixture farqi yoki mezon aniqlanmagan. Qo‘llanmaydigan 10 ID bu jadvaldan chiqarildi.

Kengaytirilgan ssenariylar bo‘yicha to‘liq qamrov 13,2%. Aniq qatlamda qayta bajarilgan 191 ssenariy. Boshqa 2362 tasiga actual_verified=UNKNOWN qoldirildi. Sinov o‘qilgan va bajarilgan qiymatlar alohida.

## Amalda qayta tekshirildi

2009 ta to‘liq yo‘lning 119 tasida kamida bitta aniq test qarori kuzatildi. Shulardan 76 tasida barcha ajratilgan shartlar, 43 tasida ayrim shartlar bajarildi. 1890 ta yo‘lda aynan o‘sha kombinatsiya amalda kuzatilmadi. [To‘liq yo‘llar](../role-pairs/paths.csv) dagi rerun ustuni bajarilgan IDlar soni.

## Ssenariylar kesimida

| Kesim | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| O‘sha xodim | 506 | 185 | 174 | 145 | 2 | 0 | 113 |
| Boshqa xodim, shu rol | 416 | 41 | 184 | 190 | 0 | 1 | 18 |
| Boshqa rol | 1245 | 88 | 515 | 642 | 0 | 0 | 50 |
| Uch yoki undan ko‘p qadam | 386 | 24 | 80 | 282 | 0 | 0 | 10 |
| Jami | 2553 | 338 | 953 | 1259 | 2 | 1 | 191 |

| Kesim | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| P0 | 1615 | 241 | 565 | 808 | 1 | 0 | 129 |
| P1 | 938 | 97 | 388 | 451 | 1 | 1 | 62 |

| Kesim | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Sessiya](../operations/01-sessiya.md) | 302 | 44 | 33 | 225 | 0 | 0 | 12 |
| [Bosqich](../operations/02-bosqich.md) | 139 | 10 | 12 | 116 | 1 | 0 | 11 |
| [Reja](../operations/03-reja.md) | 167 | 8 | 34 | 125 | 0 | 0 | 8 |
| [Wip](../operations/04-wip.md) | 196 | 17 | 21 | 158 | 0 | 0 | 17 |
| [Tayyorlov va bichim](../operations/05-tayyorlov-va-bichim.md) | 102 | 37 | 28 | 37 | 0 | 0 | 0 |
| [Tayyorlov materiali](../operations/06-tayyorlov-materiali.md) | 90 | 21 | 28 | 41 | 0 | 0 | 0 |
| [Rulon kesish](../operations/07-rulon-kesish.md) | 53 | 16 | 27 | 9 | 0 | 1 | 1 |
| [Material topshirish](../operations/08-material-topshirish.md) | 186 | 27 | 89 | 70 | 0 | 0 | 19 |
| [Partiya va metallash](../operations/09-partiya-va-metallash.md) | 87 | 14 | 56 | 17 | 0 | 0 | 14 |
| [Boyoq va chiqindi](../operations/10-boyoq-va-chiqindi.md) | 204 | 29 | 74 | 100 | 1 | 0 | 8 |
| [Qolip](../operations/11-qolip.md) | 106 | 16 | 63 | 27 | 0 | 0 | 16 |
| [Paddon](../operations/12-paddon.md) | 313 | 38 | 203 | 72 | 0 | 0 | 24 |
| [Hisobot](../operations/13-hisobot.md) | 96 | 13 | 25 | 58 | 0 | 0 | 13 |
| [Inventar](../operations/14-inventar.md) | 315 | 30 | 146 | 139 | 0 | 0 | 30 |
| [Qarorlar](../operations/15-qarorlar.md) | 104 | 13 | 59 | 32 | 0 | 0 | 13 |
| [Jonli navbat](../operations/16-jonli-navbat.md) | 72 | 5 | 45 | 22 | 0 | 0 | 5 |
| [Oquv](../operations/17-oquv.md) | 21 | 0 | 10 | 11 | 0 | 0 | 0 |
| Jami | 2553 | 338 | 953 | 1259 | 2 | 1 | 191 |

## Mustaqil to‘rtta qiymat

| Qiymat | Biznes talabi | Hozirgi kod | Testdagi assert | Qayta bajarildi |
|---|---|---|---|---|
| ALLOWED | 234 | 435 | 190 | 110 |
| DENIED | 888 | 1127 | 143 | 78 |
| CONDITIONAL | 153 | 990 | 6 | 3 |
| NOT_APPLICABLE | 0 | 0 | 0 | 0 |
| UNKNOWN | 1278 | 1 | 2214 | 2362 |

## Tekshiruv chegarasi

Bajarilgan amallar fixture, HTTP router, core, test store yoki widget qatlamida. IDdagi Then bo‘limi navbatdagi sinov uchun maqsadni ham beradi. Har bir Then jumlasi real bazada kuzatilganini anglatmaydi. Qisman va ochiq holatlar uchun asl saqlangan obyekt bilan taqqoslash, UI ga qaytgan natija va ikkinchi actorning keyingi harakati sinov dizaynida qoldi.
