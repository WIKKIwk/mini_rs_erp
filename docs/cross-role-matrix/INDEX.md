# Jarayonlar indeksi

[O‘qish tartibi](README.md) · [CSV](matrix.csv) · [Juftliklar](role-pairs/README.md) · [To‘liq ketma-ketliklar](role-pairs/paths.csv) · [Nomuvofiqliklar](inconsistencies/README.md) · [Ochiq savollar](open-questions/README.md) · [Sinovlar](test-coverage/README.md) · [Qarorlar](decision-tables/README.md) · [Jarayonlararo topshirishlar](handoffs/README.md) · [Uch va undan ortiq qadam](multi-actor/README.md)

Hisobga sabab bilan ajratilgan 10 ta NOT_APPLICABLE ham kiradi. Tegishli ssenariylar jami 2553.

| Kod | Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|---|
| START | [Start va bandlik](operations/01-sessiya.md#start) | 26 | 1 | 1 | 24 | 0 | 0 | 1 |
| PAUSE | [O‘lchovli Pause va legacy DetachRoll](operations/01-sessiya.md#pause) | 8 | 1 | 3 | 4 | 0 | 0 | 1 |
| SHIFT | [Smena topshirish va jismoniy rulonni yechish](operations/01-sessiya.md#shift) | 9 | 0 | 2 | 7 | 0 | 0 | 0 |
| RESUME | [Oddiy Resume](operations/01-sessiya.md#resume) | 19 | 2 | 2 | 15 | 0 | 0 | 0 |
| REPAUSE | [Re-pause vakolati va tarix](operations/01-sessiya.md#repause) | 63 | 6 | 6 | 51 | 0 | 0 | 0 |
| TEMP | [Temporary Pause](operations/01-sessiya.md#temp) | 26 | 4 | 7 | 15 | 0 | 0 | 4 |
| TEMPRESUME | [Vaqtinchalik pauzadan qaytish](operations/01-sessiya.md#tempresume) | 36 | 1 | 6 | 29 | 0 | 0 | 1 |
| CANCEL | [Tegilmagan Startni bekor qilish](operations/01-sessiya.md#cancel) | 11 | 5 | 0 | 6 | 0 | 0 | 0 |
| SCANHISTORY | [Kirim skani va skan tarixini ko‘rish](operations/01-sessiya.md#scanhistory) | 12 | 1 | 2 | 9 | 0 | 0 | 0 |
| RETURN | [Skan qilingan bitta WIPni qaytarish va rollback](operations/01-sessiya.md#return) | 15 | 5 | 0 | 10 | 0 | 0 | 0 |
| REOPEN | [Finishdan keyin Preview va Reopen](operations/01-sessiya.md#reopen) | 13 | 6 | 4 | 3 | 0 | 0 | 0 |
| RECLOSE | [Ish boshlanmasdan Reclose](operations/01-sessiya.md#reclose) | 22 | 7 | 0 | 15 | 0 | 0 | 0 |
| PREFLIGHT | [Bosma rang sinovi va qayta ochish](operations/01-sessiya.md#preflight) | 17 | 2 | 0 | 15 | 0 | 0 | 2 |
| FINISH | [Complete va yakuniy hisobot](operations/01-sessiya.md#finish) | 25 | 3 | 0 | 22 | 0 | 0 | 3 |
| FREEZE | [Order yoki bosqichni muzlatish va xavfsiz to‘xtash](operations/02-bosqich.md#freeze) | 32 | 1 | 3 | 28 | 0 | 0 | 1 |
| UNFREEZE | [Muzlatishni bekor qilish va qayta navbatga qo‘yish](operations/02-bosqich.md#unfreeze) | 22 | 0 | 1 | 21 | 0 | 0 | 0 |
| EARLY | [Muddatidan oldin yopish](operations/02-bosqich.md#early) | 18 | 0 | 4 | 14 | 0 | 0 | 0 |
| APPROVE | [Nol chiqish bilan tugatish so‘rovi va qaror](operations/02-bosqich.md#approve) | 22 | 2 | 0 | 20 | 0 | 0 | 2 |
| COOP | [Parallel apparatlar va umumiy bosqich](operations/02-bosqich.md#coop) | 4 | 1 | 0 | 3 | 0 | 0 | 1 |
| TRANSFER | [Pauzadagi ishni mos apparatga ko‘chirish](operations/02-bosqich.md#transfer) | 17 | 0 | 2 | 15 | 0 | 0 | 0 |
| MACHINE | [Apparat biriktirish va olib tashlash](operations/02-bosqich.md#machine) | 14 | 4 | 0 | 10 | 0 | 0 | 4 |
| DETAIL | [Worker queue va boshqa apparat kartasi](operations/02-bosqich.md#detail) | 10 | 2 | 2 | 5 | 1 | 0 | 3 |
| ORDER | [Kutilayotgan orderni ochish va ishlab chiqarishga uzatish](operations/03-reja.md#order) | 21 | 1 | 0 | 20 | 0 | 0 | 1 |
| MAP | [Production Map saqlash va tahrir](operations/03-reja.md#map) | 24 | 1 | 6 | 17 | 0 | 0 | 1 |
| MOVE | [Pending Move va batch ko‘chirish](operations/03-reja.md#move) | 18 | 0 | 6 | 12 | 0 | 0 | 0 |
| QUEUE | [Navbatni tartiblash va siyosat](operations/03-reja.md#queue) | 27 | 2 | 13 | 12 | 0 | 0 | 2 |
| CAPACITY | [Quvvat, tanaffus va band vaqt](operations/03-reja.md#capacity) | 26 | 0 | 6 | 20 | 0 | 0 | 0 |
| REZSET | [Rezka yorlig‘i, tara rejimi va bosma tomoni](operations/03-reja.md#rezset) | 12 | 2 | 2 | 8 | 0 | 0 | 2 |
| REZFRAME | [Rezka kadrini o‘qish, yozish va qayta yuklash](operations/03-reja.md#rezframe) | 16 | 0 | 0 | 16 | 0 | 0 | 0 |
| ROLL | [Roll Complete va waste chegarasi](operations/03-reja.md#roll) | 8 | 0 | 1 | 7 | 0 | 0 | 0 |
| ASTATKA | [Rezka astatka va hisobot takrori](operations/03-reja.md#astatka) | 15 | 2 | 0 | 13 | 0 | 0 | 2 |
| BOOT | [QR orqali order kontekstini tayyorlash](operations/04-wip.md#boot) | 13 | 0 | 1 | 12 | 0 | 0 | 0 |
| WIP | [Bosqichlar orasida WIP va QR da’vosi](operations/04-wip.md#wip) | 22 | 3 | 3 | 16 | 0 | 0 | 3 |
| OPENING | [Opening WIP va birinchi qabul](operations/04-wip.md#opening) | 14 | 1 | 2 | 11 | 0 | 0 | 1 |
| VOID | [Opening WIP bekor qilish](operations/04-wip.md#void) | 19 | 1 | 6 | 12 | 0 | 0 | 1 |
| MERGE | [Ikki kirimni birlashtirish](operations/04-wip.md#merge) | 19 | 5 | 0 | 14 | 0 | 0 | 5 |
| SPLICEBACK | [Oxirgi ulanmani qaytarish va qayta o‘rnatish](operations/04-wip.md#spliceback) | 6 | 0 | 1 | 5 | 0 | 0 | 0 |
| REMAINDER | [Laminatsiya qoldig‘i, yangi QR va qayta skan](operations/04-wip.md#remainder) | 14 | 0 | 2 | 12 | 0 | 0 | 0 |
| PASSPORT | [QR pasporti va avlodlar tarixi](operations/04-wip.md#passport) | 20 | 0 | 0 | 20 | 0 | 0 | 0 |
| CORRECT | [O‘lchov tuzatish](operations/04-wip.md#correct) | 21 | 3 | 0 | 18 | 0 | 0 | 3 |
| REPRINT | [Boshqa xodimning WIP QRini qayta chop etish](operations/04-wip.md#reprint) | 13 | 0 | 0 | 13 | 0 | 0 | 0 |
| DAILY | [Kunlik ish, master jamoasi va oldingi smena tarixi](operations/04-wip.md#daily) | 11 | 4 | 0 | 7 | 0 | 0 | 4 |
| OUTPUT | [Ishlab chiqarish statistikasi va qatnashchilar](operations/04-wip.md#output) | 24 | 0 | 6 | 18 | 0 | 0 | 0 |
| TEAM | [A’zolik, kesim va master almashinuvi](operations/05-tayyorlov-va-bichim.md#team) | 20 | 3 | 7 | 10 | 0 | 0 | 0 |
| WORKER | [Ishchi profili va loginni kim boshqaradi](operations/05-tayyorlov-va-bichim.md#worker) | 6 | 2 | 1 | 3 | 0 | 0 | 0 |
| CUTPLAN | [Bichim va formula suratini jamoaga topshirish](operations/05-tayyorlov-va-bichim.md#cutplan) | 9 | 4 | 3 | 2 | 0 | 0 | 0 |
| CUTQUEUE | [Navbat joyi va apparat bandligi](operations/05-tayyorlov-va-bichim.md#cutqueue) | 8 | 2 | 4 | 2 | 0 | 0 | 0 |
| CUTSTART | [Bichimni olish](operations/05-tayyorlov-va-bichim.md#cutstart) | 11 | 6 | 0 | 5 | 0 | 0 | 0 |
| CUTPAUSE | [Bichim pauzasi, astatka va davom ettirish](operations/05-tayyorlov-va-bichim.md#cutpause) | 12 | 1 | 6 | 5 | 0 | 0 | 0 |
| CUTCTRL | [Bichimni muzlatish, erta yopish va bekor qilish](operations/05-tayyorlov-va-bichim.md#cutctrl) | 14 | 6 | 1 | 7 | 0 | 0 | 0 |
| CUTROLL | [Bichim rulonini kirim qilish va yopish](operations/05-tayyorlov-va-bichim.md#cutroll) | 15 | 12 | 2 | 1 | 0 | 0 | 0 |
| CUTLOG | [Ijrochi kuni va jamoa tarixi](operations/05-tayyorlov-va-bichim.md#cutlog) | 7 | 1 | 4 | 2 | 0 | 0 | 0 |
| RESP | [Material oilasi mas’uliyati va order ko‘rinishi](operations/06-tayyorlov-materiali.md#resp) | 11 | 0 | 5 | 6 | 0 | 0 | 0 |
| SERIYO | [Seriyo katalogi, ombor doirasi va xavfsiz o‘chirish](operations/06-tayyorlov-materiali.md#seriyo) | 7 | 2 | 3 | 2 | 0 | 0 | 0 |
| PRECEIPT | [Kirim, GScale va transferni qabul qilish](operations/06-tayyorlov-materiali.md#preceipt) | 12 | 4 | 1 | 7 | 0 | 0 | 0 |
| PCONSUME | [Orderga tayyorlov sarfi va FIFO](operations/06-tayyorlov-materiali.md#pconsume) | 14 | 4 | 3 | 7 | 0 | 0 | 0 |
| PREVERSE | [Tayyorlov kirimini orqaga qaytarish](operations/06-tayyorlov-materiali.md#preverse) | 11 | 1 | 1 | 9 | 0 | 0 | 0 |
| FORMULA | [Retsept, shnek, variant va buyurtma nusxasi](operations/06-tayyorlov-materiali.md#formula) | 10 | 4 | 3 | 3 | 0 | 0 | 0 |
| FPRINT | [Retseptni rulon va chop tarixiga bog‘lash](operations/06-tayyorlov-materiali.md#fprint) | 5 | 0 | 4 | 1 | 0 | 0 | 0 |
| PJOURNAL | [Tayyorlov jurnali, tarixiy vazn va partiya](operations/06-tayyorlov-materiali.md#pjournal) | 9 | 1 | 4 | 4 | 0 | 0 | 0 |
| NOTES | [Jurnal izohi, auditoriya va QR orqali ko‘rish](operations/06-tayyorlov-materiali.md#notes) | 11 | 5 | 4 | 2 | 0 | 0 | 0 |
| SPLIT | [Mustaqil xomashyo rulonini bo‘lish](operations/07-rulon-kesish.md#split) | 14 | 5 | 9 | 0 | 0 | 0 | 0 |
| GUIDED | [Katta kesimdan kichikka yo‘naltirilgan rulon](operations/07-rulon-kesish.md#guided) | 15 | 6 | 6 | 3 | 0 | 0 | 0 |
| DIFF | [Qirqim vaznidagi tafovut va sabab](operations/07-rulon-kesish.md#diff) | 9 | 2 | 6 | 1 | 0 | 0 | 0 |
| SPLITQR | [Bo‘lingan rulon yorlig‘ini tiklash](operations/07-rulon-kesish.md#splitqr) | 8 | 2 | 5 | 1 | 0 | 0 | 0 |
| REPACK | [Eski Rezka Repack va printer tasdig‘i](operations/07-rulon-kesish.md#repack) | 7 | 1 | 1 | 4 | 0 | 1 | 1 |
| TASKS | [Ta’minot va qolip vazifalarini ajratish](operations/08-material-topshirish.md#tasks) | 11 | 2 | 9 | 0 | 0 | 0 | 2 |
| ALERT | [Apparatdan yordam so‘rash va qayta yuborish](operations/08-material-topshirish.md#alert) | 10 | 3 | 6 | 1 | 0 | 0 | 3 |
| LINK | [Rulonni order va apparatga bog‘lash](operations/08-material-topshirish.md#link) | 40 | 4 | 32 | 4 | 0 | 0 | 4 |
| UNLINK | [Bog‘lanishni yechish va materialni bo‘shatish](operations/08-material-topshirish.md#unlink) | 33 | 0 | 2 | 31 | 0 | 0 | 0 |
| DELIVERY | [Apparatga fizik yetkazishni qayd etish](operations/08-material-topshirish.md#delivery) | 16 | 2 | 8 | 6 | 0 | 0 | 2 |
| INTAKE | [Start skani va ish davomida qo‘shimcha material](operations/08-material-topshirish.md#intake) | 26 | 7 | 8 | 11 | 0 | 0 | 7 |
| REQUEST | [Ishchi so‘rovi, ta’minotchi yoki rahbar qarori](operations/08-material-topshirish.md#request) | 22 | 5 | 9 | 8 | 0 | 0 | 1 |
| SELFUSE | [Ishchining mustaqil material tanlashi](operations/08-material-topshirish.md#selfuse) | 14 | 1 | 7 | 6 | 0 | 0 | 0 |
| LAYER | [Qatlam ruloni, hisoblagich va smena](operations/08-material-topshirish.md#layer) | 14 | 3 | 8 | 3 | 0 | 0 | 0 |
| BATCH | [GScale katalogi, RPS siklini ochish va yangilash](operations/09-partiya-va-metallash.md#batch) | 30 | 5 | 22 | 3 | 0 | 0 | 5 |
| PRINT | [Tarozidan chop, mijoz tasdig‘i va yopish](operations/09-partiya-va-metallash.md#print) | 31 | 1 | 24 | 6 | 0 | 0 | 1 |
| QRIN | [Partiyasiz QR kirimi va yangi stock](operations/09-partiya-va-metallash.md#qrin) | 11 | 4 | 2 | 5 | 0 | 0 | 4 |
| METAL | [Metallash, qayta skan va tarix](operations/09-partiya-va-metallash.md#metal) | 15 | 4 | 8 | 3 | 0 | 0 | 4 |
| PAINT | [Bosma qaytimini bo‘yoqchiga topshirish](operations/10-boyoq-va-chiqindi.md#paint) | 10 | 2 | 5 | 3 | 0 | 0 | 2 |
| PAINTDONE | [Qaytim hisobini yakunlash va dublikat](operations/10-boyoq-va-chiqindi.md#paintdone) | 10 | 3 | 3 | 4 | 0 | 0 | 3 |
| PAINTIMG | [Rasm va profilga bog‘liq qoralama](operations/10-boyoq-va-chiqindi.md#paintimg) | 9 | 3 | 2 | 4 | 0 | 0 | 3 |
| DAILYWASTE | [Kunlik chiqindi va bichim astatkasi](operations/10-boyoq-va-chiqindi.md#dailywaste) | 43 | 1 | 3 | 38 | 1 | 0 | 0 |
| BIN | [Qutini ro‘yxatga olish va umumiy sikl](operations/10-boyoq-va-chiqindi.md#bin) | 48 | 6 | 26 | 11 | 0 | 5 | 0 |
| WENTRY | [Ishlab chiqarish chiqindisi va pending yozuv](operations/10-boyoq-va-chiqindi.md#wentry) | 35 | 4 | 4 | 27 | 0 | 0 | 0 |
| BINSWAP | [Qutini topshirish, almashtirish va retry](operations/10-boyoq-va-chiqindi.md#binswap) | 35 | 3 | 19 | 8 | 0 | 5 | 0 |
| WEIGH | [Tortish, tara, tafovut va chiqindi ombori](operations/10-boyoq-va-chiqindi.md#weigh) | 16 | 5 | 7 | 4 | 0 | 0 | 0 |
| BINRESET | [Eski kirimga ombor berish va qutini bo‘shatish](operations/10-boyoq-va-chiqindi.md#binreset) | 8 | 2 | 5 | 1 | 0 | 0 | 0 |
| ISSUE | [Katak, QR va qolipni ishchiga berish](operations/11-qolip.md#issue) | 16 | 3 | 10 | 3 | 0 | 0 | 3 |
| TOOLSTART | [Bosma Start va avtomatik qolip tasdig‘i](operations/11-qolip.md#toolstart) | 22 | 6 | 13 | 3 | 0 | 0 | 6 |
| TOOLBACK | [Fizik qolipni qaytarish va Resume](operations/11-qolip.md#toolback) | 24 | 3 | 13 | 8 | 0 | 0 | 3 |
| TOOLSET | [Mahsulot, to‘plam va katalog bo‘yicha ko‘chirish](operations/11-qolip.md#toolset) | 16 | 0 | 15 | 1 | 0 | 0 | 0 |
| REWORK | [Qolipni qayta ishlash va metraj sikli](operations/11-qolip.md#rework) | 14 | 4 | 8 | 2 | 0 | 0 | 4 |
| TOOLSTORE | [Qolip paddoni, arxiv va ma’lumot](operations/11-qolip.md#toolstore) | 14 | 0 | 4 | 10 | 0 | 0 | 0 |
| PALLET | [Cut paddonini yaratish, ko‘rish va o‘chirish](operations/12-paddon.md#pallet) | 47 | 5 | 27 | 15 | 0 | 0 | 5 |
| PALPOLICY | [Paddon ko‘rinishi va erkin ko‘chirish](operations/12-paddon.md#palpolicy) | 16 | 3 | 8 | 5 | 0 | 0 | 3 |
| ACTIVEPAL | [Faol paddon va Roll Complete chiqishi](operations/12-paddon.md#activepal) | 24 | 5 | 12 | 7 | 0 | 0 | 5 |
| PALITEM | [WIPni qo‘shish va yechish](operations/12-paddon.md#palitem) | 31 | 0 | 31 | 0 | 0 | 0 | 0 |
| PALMOVE | [Paddonlar o‘rtasida atomar transfer](operations/12-paddon.md#palmove) | 32 | 1 | 28 | 3 | 0 | 0 | 1 |
| SEAL | [Paddon QR, qayta chop va fizik muhr](operations/12-paddon.md#seal) | 39 | 2 | 22 | 15 | 0 | 0 | 2 |
| PALNEXT | [Muhrlangan paddondan keyingi tanlov](operations/12-paddon.md#palnext) | 9 | 2 | 2 | 5 | 0 | 0 | 2 |
| UNSEAL | [Muhrni ochish va ko‘chirishga qaytish](operations/12-paddon.md#unseal) | 18 | 4 | 14 | 0 | 0 | 0 | 4 |
| PALKG | [Paddon brutto, netto, bobina va tuzatish](operations/12-paddon.md#palkg) | 18 | 0 | 18 | 0 | 0 | 0 | 0 |
| PALIN | [Yakuniy mahsulotni paddon bilan omborga topshirish](operations/12-paddon.md#palin) | 20 | 1 | 11 | 8 | 0 | 0 | 0 |
| SINGLEIN | [Bitta WIPni tayyor mahsulotga olish](operations/12-paddon.md#singlein) | 14 | 2 | 6 | 6 | 0 | 0 | 2 |
| RAWPAL | [Xomashyo paddoni va shaxsiy qoldiq](operations/12-paddon.md#rawpal) | 13 | 5 | 4 | 4 | 0 | 0 | 0 |
| PACK | [Tayyorlov va inventar rulonlarini yig‘ish](operations/12-paddon.md#pack) | 13 | 2 | 9 | 2 | 0 | 0 | 0 |
| UNPACK | [Xomashyoni to‘liq yoki qisman chiqarish](operations/12-paddon.md#unpack) | 11 | 2 | 7 | 2 | 0 | 0 | 0 |
| RAWLABEL | [Paddon chiqimi yorlig‘i va eski tasdiq](operations/12-paddon.md#rawlabel) | 8 | 4 | 4 | 0 | 0 | 0 | 0 |
| BOSREPORT | [Bosma astatka, qaytim va interval](operations/13-hisobot.md#bosreport) | 15 | 4 | 0 | 11 | 0 | 0 | 4 |
| LAMREPORT | [Laminatsiya, sovuq yelim va lak bo‘yicha oddiy hisobot](operations/13-hisobot.md#lamreport) | 8 | 2 | 0 | 6 | 0 | 0 | 2 |
| LAMSHIFT | [Qatlamlar bilan smenani topshirish va to‘liq yopish](operations/13-hisobot.md#lamshift) | 14 | 0 | 7 | 7 | 0 | 0 | 0 |
| LABELSET | [Laminatsiya qoldig‘i yorliq siyosati](operations/13-hisobot.md#labelset) | 9 | 2 | 7 | 0 | 0 | 0 | 2 |
| ARCHIVE | [Bajarilgan ish, to‘liq yopilgan order va qayta ko‘rish](operations/13-hisobot.md#archive) | 26 | 5 | 11 | 10 | 0 | 0 | 5 |
| IMAGE | [Ishlab chiqarish kartasidagi order fotosi](operations/13-hisobot.md#image) | 24 | 0 | 0 | 24 | 0 | 0 | 0 |
| WHASSIGN | [Ombor mas’uli, apparat scope va olib tashlash](operations/14-inventar.md#whassign) | 37 | 5 | 29 | 3 | 0 | 0 | 5 |
| PLACE | [Inventar, vaqtinchalik joy va omborga qaytarish](operations/14-inventar.md#place) | 48 | 5 | 24 | 19 | 0 | 0 | 5 |
| TRANSREQ | [Rulon yoki aktivni boshqa omborga so‘rash](operations/14-inventar.md#transreq) | 48 | 5 | 29 | 14 | 0 | 0 | 5 |
| TRANSIT | [Ikki tomonlama tasdiq, jo‘natish va qabul](operations/14-inventar.md#transit) | 60 | 10 | 11 | 39 | 0 | 0 | 10 |
| TRANSVOID | [Transferni rad etish, bekor qilish va takrorlash](operations/14-inventar.md#transvoid) | 56 | 1 | 22 | 33 | 0 | 0 | 1 |
| STOCK | [Xomashyo qoldig‘i, voqealar va orderga nomzod](operations/14-inventar.md#stock) | 17 | 0 | 12 | 5 | 0 | 0 | 0 |
| STOCKEDIT | [Mavjud xomashyoni tuzatish yoki yashirish](operations/14-inventar.md#stockedit) | 16 | 0 | 8 | 8 | 0 | 0 | 0 |
| STOCKPRINT | [Xomashyo yorlig‘ini qayta chiqarish va tasdiq](operations/14-inventar.md#stockprint) | 33 | 4 | 11 | 18 | 0 | 0 | 4 |
| ESTIMATE | [Order metraji, hisob va map simulyatsiyasi](operations/15-qarorlar.md#estimate) | 22 | 0 | 16 | 6 | 0 | 0 | 0 |
| EDITORDER | [Ochilgan order tahriri, material himoyasi va Flexo Lak](operations/15-qarorlar.md#editorder) | 25 | 6 | 19 | 0 | 0 | 0 | 6 |
| DOCNUM | [Hujjat raqami va bir vaqtdagi tahrir](operations/15-qarorlar.md#docnum) | 18 | 0 | 0 | 18 | 0 | 0 | 0 |
| MIX | [Kirim turini tanlash va qatlam aralashmasi](operations/15-qarorlar.md#mix) | 9 | 0 | 9 | 0 | 0 | 0 | 0 |
| METRIC | [Yakuniy hisobot, brutto, tara va yo‘qotish](operations/15-qarorlar.md#metric) | 16 | 5 | 5 | 6 | 0 | 0 | 5 |
| EVENT | [Bir xil queue hodisasi va kechikkan javob](operations/15-qarorlar.md#event) | 14 | 2 | 10 | 2 | 0 | 0 | 2 |
| WINDOW | [Ishchi navbati, qidiruv, oldingi smena va sahifa](operations/16-jonli-navbat.md#window) | 12 | 3 | 9 | 0 | 0 | 0 | 3 |
| LIVE | [Jonli ko‘rinish, sessiya va o‘zgargan doira](operations/16-jonli-navbat.md#live) | 34 | 2 | 25 | 7 | 0 | 0 | 2 |
| REPLAY | [Navbat revisionlarini tiklash](operations/16-jonli-navbat.md#replay) | 26 | 0 | 11 | 15 | 0 | 0 | 0 |
| TRAIN | [O‘quv rejimi, xarita va virtual kirim](operations/17-oquv.md#train) | 9 | 0 | 4 | 5 | 0 | 0 | 0 |
| TRRUN | [O‘quv ishini davom ettirish va reset](operations/17-oquv.md#trrun) | 12 | 0 | 6 | 6 | 0 | 0 | 0 |
|  | Barcha ID | 2563 | 338 | 953 | 1259 | 2 | 11 | 191 |
|  | Faqat tegishli | 2553 | 338 | 953 | 1259 | 2 | 1 | 191 |

## QA bo‘limlari

| Bo‘lim | Ssenariylar | Sinov dizayni |
|---|---|---|
| 01-sessiya | [Kartalar](operations/01-sessiya.md) | [Given / When / Then](missing-scenarios/01-sessiya.md) |
| 02-bosqich | [Kartalar](operations/02-bosqich.md) | [Given / When / Then](missing-scenarios/02-bosqich.md) |
| 03-reja | [Kartalar](operations/03-reja.md) | [Given / When / Then](missing-scenarios/03-reja.md) |
| 04-wip | [Kartalar](operations/04-wip.md) | [Given / When / Then](missing-scenarios/04-wip.md) |
| 05-tayyorlov-va-bichim | [Kartalar](operations/05-tayyorlov-va-bichim.md) | [Given / When / Then](missing-scenarios/05-tayyorlov-va-bichim.md) |
| 06-tayyorlov-materiali | [Kartalar](operations/06-tayyorlov-materiali.md) | [Given / When / Then](missing-scenarios/06-tayyorlov-materiali.md) |
| 07-rulon-kesish | [Kartalar](operations/07-rulon-kesish.md) | [Given / When / Then](missing-scenarios/07-rulon-kesish.md) |
| 08-material-topshirish | [Kartalar](operations/08-material-topshirish.md) | [Given / When / Then](missing-scenarios/08-material-topshirish.md) |
| 09-partiya-va-metallash | [Kartalar](operations/09-partiya-va-metallash.md) | [Given / When / Then](missing-scenarios/09-partiya-va-metallash.md) |
| 10-boyoq-va-chiqindi | [Kartalar](operations/10-boyoq-va-chiqindi.md) | [Given / When / Then](missing-scenarios/10-boyoq-va-chiqindi.md) |
| 11-qolip | [Kartalar](operations/11-qolip.md) | [Given / When / Then](missing-scenarios/11-qolip.md) |
| 12-paddon | [Kartalar](operations/12-paddon.md) | [Given / When / Then](missing-scenarios/12-paddon.md) |
| 13-hisobot | [Kartalar](operations/13-hisobot.md) | [Given / When / Then](missing-scenarios/13-hisobot.md) |
| 14-inventar | [Kartalar](operations/14-inventar.md) | [Given / When / Then](missing-scenarios/14-inventar.md) |
| 15-qarorlar | [Kartalar](operations/15-qarorlar.md) | [Given / When / Then](missing-scenarios/15-qarorlar.md) |
| 16-jonli-navbat | [Kartalar](operations/16-jonli-navbat.md) | [Given / When / Then](missing-scenarios/16-jonli-navbat.md) |
| 17-oquv | [Kartalar](operations/17-oquv.md) | [Given / When / Then](missing-scenarios/17-oquv.md) |
