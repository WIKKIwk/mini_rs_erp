# Mobile V2 va Mini RS ERP · Permission Matrix

**2026-12-15** · [Indeks](INDEX.md) · [Matritsa CSV](permission-matrix.csv) · [Modullar](end-to-end/README.md) · [53 ta topilma](inconsistencies/README.md) · [Tekshiruv jurnali](PROGRESS.md)

**Standart paketlarda 7 651 ta rol–amal qatoridan 7 tasida V2 so‘rovga yo‘l beradi va ERP ruxsat filtri uni rad etadi.** Shulardan to‘rttasi brigader, tayyorlov ishchisi va rezka master ishiga bevosita ta’sir qiladigan P1 holatlardir. Barcha paketlar va qo‘shimcha tekshiruvlarni olganda kodda 17 ta tasdiqlangan nuqson bor. Hech bir raqam foydalanuvchilar yoki kuzatilgan hodisalar sonini anglatmaydi.

Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`. Audit shu ikki commitga bog‘langan. Keyin parallel qo‘shilgan yoki tahrirlangan testlar hisobga kiritilmagan.

## Qamrov

| O‘lchov | Natija | Dalil |
| --- | --- | --- |
| Faol ishlab chiqarish rollari | **12** bevosita, **2** faqat umumiy jarayonlarda. Modelda 16 principal va 15 system paket | [Rollar](roles/README.md) |
| Permission | **52** katalog kodi, **44** ta kod mahalliy shartlarda | [Katalog CSV](permission-inventory.csv) · [Formula](permissions/aliases.md) |
| ERP | **429** HTTP usul–yo‘l juftligi, **331** manzil. 402 tasida V2 oqimi tasdiqlandi | [Endpointlar](backend/endpoints.csv) |
| Mobile V2 | **85** ekran sinfi, **83** nomlangan route konteksti, **585** faol amal yo‘li. 385 foydalanuvchi amali va 200 avtomatik so‘rov | [Ekranlar](mobile/screens.csv) · [Navigatsiya](mobile/README.md) |
| Ikki tizim birga | **619** ta amal yo‘li, 32 modul. Shundan 34 tasiga faol V2 chaqirig‘i tasdiqlanmadi | [X reyestri](end-to-end/actions.csv) |
| Kombinatsiyalar | **1 990 551** lokal maska, 7 651 bo‘sh paket, 738 017 login rad, **1 244 883** ta taqqoslanadigan holat | [Qaror jadvallari](decision-tables/README.md) |

Bevosita rollar — aparatchi, rezka master, tayyorlov masteri, tayyorlov ishchisi, brigader, admin, material ta’minotchi, homashyo rezkachi, metalayzer, chiqindi qabulchi, qolipchi va bo‘yoqchi. Har biri uchun 619 yo‘l tekshirildi. Sales Managerda faqat 116 ta, omborchi (`werka`) da 107 ta umumiy yo‘l qo‘shildi. Customer va supplier parser va katalog nazoratida. Faollik ishlaydigan kod yo‘li bilan belgilandi. Haqiqiy akkauntlar sanalmadi.

## Ikki tizimning qarorlari

| Hisob birligi | Jami | Mos | Nomuvofiq | Ataylab farq | Noma’lum |
| --- | --- | --- | --- | --- | --- |
| Standart rol va amal | 7 651 | 6 667 | 7 | 46 | 931 |
| Custom · takrorsiz samarali rol, amal va grant | 745 332 | 480 590 | 2 975 | 69 071 | 192 696 |
| Custom · login shartidan o‘tgan har bir maska | 1 244 883 | 925 499 | 3 179 | 87 645 | 228 560 |

Uch qatorni bir-biriga qo‘shmang. Standartda **1 219** juftlikda ikki filtr ochiq va **5 448** juftlikda ikkalasi yopiq. Aparatchi uchun aniq biriktirilgan system paket va mos uskuna asos qilib olindi. [Paket biriktirilmaganda](decision-tables/aparatchi.csv) navbat huquqlari o‘rniga boshqa defaultlar ishlaydi.

Custom to‘plamlar raqami har bir rol va amalning o‘ziga tegishli kodlar doirasida hisoblangan. Bir nechta paket bitta samarali ruxsatga tushishi mumkin. Shuning uchun ish ko‘lamini **745 332** ta takrorsiz qarordan, muayyan grantning ta’sirini [maska bo‘yicha](decision-tables/counts.csv) tekshiring. 3 179 ta shartli tafovut 85 ta rol–amal juftligi, 55 xil X yo‘liga tegishli.

**Mos** degani tekshirilgan ruxsat filtrlari bir xil qaror berdi. **Nomuvofiq** uchun bir xil kontekstda so‘rov va rad shartlari ko‘rsatilgan. **Ataylab farq** [rolga xos cheklov yoki boshqa UI yo‘li](decision-tables/intent.md) bilan asoslangan. **Noma’lum** — navigatsiya, oldingi javob, obyektga yetib borish yoki biznes talabi yetarlicha aniq emas. Standartdagi 931 noma’lum holatdan 420 tasida faol UI tasdiqlanmadi, 440 tasida server ochiq, UI yopiq, 70 tasida avvalgi shartlar aniqlanmagan, bittasida ticket oldinroq rad etiladi.

## Standartdagi yetti tafovut

| Daraja | Topilma | Ssenariy | Rol | Kuzatilgan shart |
| --- | --- | --- | --- | --- |
| P1 | [PM-026](inconsistencies/README.md#pm-026) | [X347-B](end-to-end/17.md#x347) | brigader | Master kartasi uchun mas’ul materiallarni olishda haqiqiy admin kodi talab qilinadi. |
| P1 | [PM-025](inconsistencies/README.md#pm-025) | [X378-I](end-to-end/19.md#x378) | tayyorlov_ishchisi | Bichim jonli obunasi uchun zarur ticket POST yopiq. Oddiy GET ishlaydi. |
| P1 | [PM-029](inconsistencies/README.md#pm-029) | [X453-I](end-to-end/25.md#x453) | tayyorlov_ishchisi | Kunlik chiqindi GET middleware da to‘xtaydi. Flutter testi ma’lumot, ERP testi 403 kutadi. |
| P1 | [PM-032](inconsistencies/README.md#pm-032) | [X456-R](end-to-end/25.md#x456) | rezka_master | Faol Cut uchun chiqindi qutisi ochiladi, rezka ro‘yxati GET ni to‘sadi. |
| P2 | [PM-004](inconsistencies/README.md#pm-004) | [X090-S](end-to-end/05.md#x090) | sales_manager | Orderda hujjat raqami uchun GET sales ro‘yxatidan o‘tmaydi. |
| P2 | [PM-034](inconsistencies/README.md#pm-034) | [X534-B](end-to-end/29.md#x534) | brigader | Orderda qolip QR ko‘rinadi. Brigader uchun qayta chop etish POST yopiq. |
| P3 | [PM-043](inconsistencies/README.md#pm-043) | [X577-Y](end-to-end/22.md#x577) | boyoqchi | Apparat nomlari so‘rovi rad etiladi. Qaytimlar ro‘yxati alohida ishlaydi. |

## Birinchi navbatda

1. **Ishchi va brigader oqimlari.** Yuqoridagi to‘rtta P1 da bir xil rol, uskuna va ma’lumot bilan widget yoki API testi hamda middleware dan o‘tadigan HTTP testini juftlang. [PM-029](inconsistencies/README.md#pm-029) da ikki mavjud test qarama-qarshi natijalarni kutadi. Qaysi qaror kerakligi [ochiq savollarda](open-questions/README.md).
2. **Paketni saqlash va berish.** [PM-001](inconsistencies/README.md#pm-001) da `tayyorlov_masteri` ID si bilan custom paket qabul qilinadi, qayta o‘qilganda tizim paketi uni yashiradi. [PM-002](inconsistencies/README.md#pm-002) va [PM-003](inconsistencies/README.md#pm-003) da rol o‘qish, sahifa uchun qo‘shimcha manbalarni yuklash va yozish shartlari mos kelmaydi.
3. **Faqat o‘qish berilgan operator.** [PM-008](inconsistencies/README.md#pm-008) va [PM-019](inconsistencies/README.md#pm-019) da navbatni o‘qish, Start va yangi paddon yaratishni bir xil assigned apparatda solishtiring. [X126-A misoli](decision-tables/README.md#maskani-ochish) ikki grantni aniq ajratadi.
4. **Ish jarayoniga bog‘liq xavflar.** [PM-011](inconsistencies/README.md#pm-011), [PM-037](inconsistencies/README.md#pm-037), [PM-045](inconsistencies/README.md#pm-045) — ehtimoliy muammolar. [PM-017](inconsistencies/README.md#pm-017), [PM-018](inconsistencies/README.md#pm-018), [PM-021](inconsistencies/README.md#pm-021), [PM-031](inconsistencies/README.md#pm-031) uchun WIP, biriktirish, qabul va ombor doirasini mahsulot qoidasi bilan aniqlash kerak. Kengroq endpoint ruxsati haqiqiy begona ma’lumot o‘qilganini isbotlamaydi.

**53 ta PM yozuvi** ichida 17 ta tasdiqlangan kod yoki test zidligi, 20 ta ehtimoliy muammo, 13 ta ochiq biznes talabi va 3 ta UI yoki holat cheklovi bor. Shu guruhlardan mos ravishda 9, 3, 4, 0 tasi P1. [A–M tahlil](inconsistencies/README.md) hamda [topilmalar CSV](inconsistencies/findings.csv) fayl, funksiya, tekshirilgan commit, test, dalil va ishonchni beradi. Har bir PM bir nechta qatorga tegishli bo‘lishi mumkin. Masalan, PM-001 kodlar to‘plamini saqlashga oid va ikki filtr natijasini solishtirishdan tashqarida aniqlangan.

## Testlar va cheklovlar

- [102 ta qoida oilasi](test-coverage/README.md) bo‘yicha 433 ERP va 425 Flutter test joyi bog‘landi. Rustda 45 tasi ignore bilan belgilangan. Kamida bir tomonda bevosita dalil yetishmagan oilalar — ijobiy 11, salbiy 51, chegara 32, rol 55, custom 97, yaqin regressiya 18. [Har bir amal](test-coverage/rules.csv) uchun olti o‘lchov ikki tizimda alohida ko‘rsatilgan. [Given / When / Then](missing-scenarios/scenarios.csv) da 2 903 ta amal–o‘lchov spetsifikatsiyasi, [topilmalar uchun](missing-scenarios/README.md) 53 ta maqsadli holat bor.
- Mavjud Rust testlaridan 23 tanasi izolyatsiyada o‘tdi. Flutter testlari manbadan solishtirildi. Dart va Rustdan ajratilgan qaror funksiyalari uchun sintetik kirishlar ishlatildi. [1 152 queue holati, 36 ID juftligi](decision-tables/README.md), [280 ta actor va javob sharti, 8 fallback, 98 ta obyekt misoli](decision-tables/objects.md) lokal maskalar yig‘indisiga kirmaydi.
- Qo‘lda ajratilgan UI va handler formulalari, oldingi javoblar hamda mos obyekt farazlari bor. Lokal to‘plamlar to‘liq, butun 52 kodning global ko‘paytmasi va barcha DB holatlari bilan kombinatsiyalar tekshirilmadi. [34 ta UI yo‘li noma’lum amal](mobile/unconfirmed.csv) alohida belgilandi. Real server, ilova, akkaunt, printer, DB va to‘liq test to‘plamlari ishlatilmadi. Offline, token yangilash, eskirgan sessiyalar, handoff va to‘liq holat ketma-ketligi ushbu audit doirasidan tashqarida.
- `Expected business decision` manba va testga tayangan kutilma. Mustaqil biznes talabi topilmasa qaror ochiq qoldirildi. Ishonch bevosita kod sharti va testlar uchun yuqori, ko‘p bosqichli UI yo‘li uchun o‘rta. PM yozuvida alohida baho ustuvor.

## Yangi ruxsat qo‘shishda

[Indeks](INDEX.md) orqali CAP kodini tanlang. [Ta’sirlanadigan amallar](permissions/by-action.csv) va [rol paketlari](roles/README.md) dan X satriga o‘ting. GET va yozish, menyu va callback, scope va handlerni alohida solishtiring. So‘ng [minimal maska](decision-tables/examples.csv), [egalik va stage](decision-tables/objects.md) va [yaqin regressiya](test-coverage/rules.csv) bilan tekshiring. Yangi ruxsat talabini faqat ekran ochilishidan chiqarib bo‘lmaydi.
