# Audit jurnali

2026-12-15 · Joriy nusxalar Mini RS ERP `a4c946315f2d6e396b963132516a84e81c87dc68` va V2 `23d3404308e5d666e50a5a6733ccb436229fb366`. Dastlabki tayanchlar ERP `7f4bea35` va V2 `ed74dd5c`. Oradagi o‘zgarishlar AGENTS.md va codegraph.json bilan cheklangan. Tahlildagi ishlab chiqarish fayllari va testlar o‘zgarmagan.

## Bosqichlar

| Ish | Holat | Qayta tekshirish manzili |
|---|---|---|
| Umumiy hamda ERP va V2 qoidalari, rol inventari | O‘qildi | [12 faol rol va chegaralar](roles/README.md) |
| Tarixiy tajriba | Ajratildi | [Cut va uch eski qo‘shimcha juftlik](decision-tables/resume-re-pause.md) |
| Koddagi chaqiruv va teskari bog‘lanish | Tekshirildi | [17 bo‘lim](INDEX.md) |
| Yo‘nalishlar va o‘rinbosarlar | Tuzildi | [Juftliklar](role-pairs/README.md) |
| Uch va undan ortiq qadam | Tuzildi | [Zanjirlar](multi-actor/README.md) |
| Test va amaldagi natija | Taqqoslandi | [Tanlovlar va haqiqiy xato](test-coverage/runs.md) |
| Ochiq qoidalar va ajratuvchi sinovlar | Yozildi | [Savollar](open-questions/README.md) · [Yetishmagan sinovlar](missing-scenarios/README.md) |

## Jarayonlar bo‘yicha hisob

| Bo‘lim | Amal | CR tegishli | Bajarilgan | Yangi test talabi | Biznes UNKNOWN | Kod UNKNOWN |
|---|---|---|---|---|---|---|
| [01-sessiya](operations/01-sessiya.md) | 14 | 302 | 12 | 258 | 78 | 0 |
| [02-bosqich](operations/02-bosqich.md) | 8 | 139 | 11 | 129 | 94 | 0 |
| [03-reja](operations/03-reja.md) | 9 | 167 | 8 | 159 | 102 | 0 |
| [04-wip](operations/04-wip.md) | 12 | 196 | 17 | 179 | 93 | 0 |
| [05-tayyorlov-va-bichim](operations/05-tayyorlov-va-bichim.md) | 9 | 102 | 0 | 65 | 32 | 0 |
| [06-tayyorlov-materiali](operations/06-tayyorlov-materiali.md) | 9 | 90 | 0 | 69 | 47 | 0 |
| [07-rulon-kesish](operations/07-rulon-kesish.md) | 5 | 53 | 1 | 37 | 9 | 1 |
| [08-material-topshirish](operations/08-material-topshirish.md) | 9 | 186 | 19 | 159 | 101 | 0 |
| [09-partiya-va-metallash](operations/09-partiya-va-metallash.md) | 4 | 87 | 14 | 73 | 20 | 0 |
| [10-boyoq-va-chiqindi](operations/10-boyoq-va-chiqindi.md) | 9 | 204 | 8 | 175 | 119 | 0 |
| [11-qolip](operations/11-qolip.md) | 6 | 106 | 16 | 90 | 32 | 0 |
| [12-paddon](operations/12-paddon.md) | 15 | 313 | 24 | 275 | 154 | 0 |
| [13-hisobot](operations/13-hisobot.md) | 6 | 96 | 13 | 83 | 67 | 0 |
| [14-inventar](operations/14-inventar.md) | 8 | 315 | 30 | 285 | 227 | 0 |
| [15-qarorlar](operations/15-qarorlar.md) | 6 | 104 | 13 | 91 | 41 | 0 |
| [16-jonli-navbat](operations/16-jonli-navbat.md) | 3 | 72 | 5 | 67 | 54 | 0 |
| [17-oquv](operations/17-oquv.md) | 2 | 21 | 0 | 21 | 8 | 0 |
| Jami | 134 | 2553 | 191 | 2215 | 1278 | 1 |

## Usul

1. Oldingi tajribaning NATIJALAR.md, qo‘shimcha testlari va alohida logi o‘qildi. Tarixiy patch tatbiq qilinmadi.
2. CodeGraph bilan ta’rif va chaqiruv joylari topilib, rg, haqiqiy Rust/Dart manbasi, router, persistence va test assertlari bilan solishtirildi. Indeks yangiligi tekshiruvining oxirida ERP 1490 va mobil 2131 fayl current, pending 0, ikkisi OK. CodeGraphdagi bo‘sh javob yo‘l mavjud emasligiga mustaqil dalil sifatida ishlatilmadi.
3. Mavjud Business Rules Catalog ayrim manzillarni topish uchun yordamchi bo‘ldi. Hisobot boshqa agent hujjati tahririga yoki tayyor bo‘lishiga bog‘lanmadi. Asosiy havolalar manba va testlarning o‘ziga.
4. Ishchi sessiyasi, boshqaruv, reja va WIPdan keyin tayyorlov, xomashyo, ta’minot, RPS, metallash, bo‘yoq, chiqindi, qolip, paddon, hisobot, inventar, sinxronlash va trening alohida tahlil qilindi. Bir xil va boshqa xodimlar, teskari o‘tishlar hamda rollararo topshirishlar qayta solishtirildi.
5. Regressiya tekshiruvlari mustaqil ERP va Flutter testlari bilan cheklandi. Joriy server yoki mobil sessiya ishga tushirilmadi. Mavjud test va production kodi tahrirlanmadi. Foydalanuvchi bazasi o‘qilmadi va o‘zgartirilmadi.

## Amalga oshirilmagan va ochiq qismlar

- 2362 ta tegishli ID uchun yakuniy aniq test natijasi yo‘q. Kodda aniq yakun topilmagan holat [CR-REPACK-002](operations/07-rulon-kesish.md#cr-repack-002). Amaldagi ilova tuzilishida eski Repack porti ulanmaydi, boshqa adminning client-print davom ettirishi tasdiqlanmadi.
- PostgreSQL integratsiyasi, parallel transactionlar, haqiqiy credential va warehouse holati, real telefon, printer, tarozi va boshidan oxirigacha jonli WebSocket zanjiri amalda sinalmadi. Fixture natijalari alohida.
- Ochiq talablar uchun 54 ta qaror guruhi bor. Audit qamrovidan tashqaridagi S/W mustaqil jarayonlari va supplier/customer funksiyalari uchun xulosa chiqarilmadi.

## Yaxlitlik

CSV qatorlarini kartalar bilan taqqoslashda 2563 ta noyob CR, ulardan 2553 ta tegishli, 10 ta qo‘llanmaydigan holat va 2215 ta alohida Given / When / Then loyihasi ajratiladi. 28140 ta RP katagidan 1765 tasi tegishli. Har bir ssenariy operatsiya manbasi, test yoki eng yaqin tekshiruv, talab asosi va keyingi amal bilan bog‘langan.

## Yakuniy nazorat

- Bir xil rolda yangi shaxs, dastlabki shaxsning qaytishi va uchinchi shaxs alohida guruhlandi. Profil raqamini o‘zgartirishning o‘zi boshqa yo‘l sifatida sanalmadi. Natija [to‘liq ketma-ketliklarda](role-pairs/paths.csv) 2009 ta amal va rol yo‘li.
- Barcha CR kartalari va CSV qatorlari mos. Barcha yetishmagan IDlarda Given, When va Then mavjud. Operatsiyalardagi URLlar ERP router bilan solishtirildi. Markdown ichki nishonlari, ERP va V2 fayllari hamda satrlar tekshirildi.
- Bajarilgan status 63 amal ichidagi 191 aniq holatga bog‘landi. Test nomi darajasida o‘tgan, ammo roli yoki holati boshqa bo‘lgan tekshiruvlar amaliy natijaga kiritilmadi.
