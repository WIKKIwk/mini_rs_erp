# Ishlab chiqarishda rollar o‘rtasidagi munosabatlar

2026-12-15 · Mini RS ERP va Accord Mobile V2 · audit va test dizayni

**12 ta faol rol, 17 ta yo‘nalishdagi 134 ta jarayon yoki mustaqil biznes amali, 2009 ta amal va to‘liq rol ketma-ketligi, 2553 ta tegishli ssenariy.** Sales Manager va Omborchi faqat ishlab chiqarish bilan tutash nuqtalarda qatnashgan.

**Eng muhim natija** · [Oddiy Resume va Re-pause](decision-tables/resume-re-pause.md) uchun oldingi operator bilan yangi operatorni ikkita alohida shaxs sifatida tekshirish kerak. Amaldagi Cut testida A1 → R1 ijobiy yo‘li bor. R → A xatosi hozir takrorlandi degan dalil yo‘q. Boshqa joyda, **R1 o‘zi qilgan WIP Startni qaytarmoqchi bo‘lganda**, domen master rolini taniydi, saqlash qatlami esa yangi checkpoint va input receipt yozmaydi. [F1 va F2](inconsistencies/README.md#f1).

## Uch xil hisob

- **2009 ta amal va to‘liq rol ketma-ketligi**. 1650 ta juftlik, 356 ta uch qadam va 3 ta to‘rt qadam. Turli shartlar bilan qayta uchragan ayni yo‘l bitta. [To‘liq yo‘llar](role-pairs/paths.csv) bo‘yicha 132 ta to‘liq, 858 ta qisman, 1016 ta qoplanmagan, 2 ta ziddiyat va 1 ta noma’lum.
- **1765 ta amal va qo‘shni rol juftligi**. Uzun yo‘lning ichidagi ikkita qo‘shni qadam ham hisoblanadi. Shu sabab faqat zanjirda uchragan 115 ta o‘tish bor. [Juftliklar](role-pairs/coverage.csv).
- **2553 ta amaliy shart**. Masalan bir xil A1 → R1 yo‘lida yangi token, eski token va boshqa uskuna turli CR yozuvlari. [To‘liq ssenariylar](matrix.csv).

## Natijalar

| Savol | Javob |
|---|---|
| 1. Faol rollar | 12 ta. 2 ta chegara profili, 2 ta mustaqil ishlab chiqarish amali topilmagan profil alohida. |
| 2. Jarayonlar | 134 ta qarorli amal, 17 bo‘lim va 25 ta jarayonlararo yo‘l. Bir endpoint bir nechta amalni qamrashi mumkin. |
| 3. Kombinatsiyalar | 128 ta faol yo‘nalish. S/W bilan 155 ta. Amal bo‘yicha to‘liq ketma-ketlik 2009 ta. Qo‘shni juftliklarni har bir amalda alohida sanaganda 1765 ta. |
| 4. Tekshiruv | 2009/2009 ta to‘liq yo‘l va 1765/1765 ta amal va qo‘shni juftlik manba va testlar asosida ko‘rib chiqildi. 2553 ta ssenariydan 2552 tasida kod qarori ajratildi, 1 tasi UNKNOWN. 119 ta yo‘lda kamida bitta holat, 76 ta yo‘lda barcha ajratilgan holatlar amalda tekshirildi. Jami 191 ta aniq qaror. |
| 5. To‘liq qamrov | 132 ta to‘liq yo‘l bo‘yicha hamma ajratilgan shartlar qoplangan. Qo‘shni juftliklar bo‘yicha 95 ta. Ssenariy bo‘yicha 338 ta COVERED. |
| 6. Yetishmagan qamrov | To‘liq yo‘llardan 1016 tasi qoplanmagan. 858 tasi qisman, 2 ta ziddiyat, 1 ta noma’lum. ID kesimida 1259 ta NOT_COVERED, 953 ta qisman, 2 ta CONFLICT, 1 ta UNKNOWN. |
| 7. Nomuvofiqlik | 7 ta hujjat, kod yoki testlararo tafovut. Bittasi testda takrorlandi. F4 va F5 qo‘shimcha vakolat farqi sifatida ajratildi. |
| 8. Xavf | R Start va WIP qaytimi, A/R o‘rinbosari va oldingi claim, D/G assignment, opening lookup, I daily/live, R chiqindi qutisi va W kirimidan oldingi muhr. |
| 9. Talablar | 54 savol guruhi. 1278 ta ID bo‘yicha biznes natijasi UNKNOWN. Avval Q1, Q3, Q4, Q6, Q8, Q9, Q11, Q19, Q24 va Q36. |
| 10. Sinov chegarasi | 2362 ta ID bo‘yicha aniq amaliy natija yo‘q. Jonli Flutter → server → PG oqimi, haqiqiy bazadagi poyga, jismoniy qurilma va real assignmentlar bajarilmadi. |

2563 ta CR yozuvi orasida dastlabki qadam hosil bo‘lmaydigan 10 ta NOT_APPLICABLE ham hujjatlandi. Ular 2553 ta tegishli ssenariyga qo‘shilmadi. 28140 ta RP katagi mumkin bo‘lgan yo‘nalishlar filtri. Undagi 26375 ta qo‘llanmaydigan katak yangi ssenariylar hisoblanmaydi. Raqamlar auditda ajratilgan shartlar sonini beradi. Kod bajarishi mumkin bo‘lgan barcha kirish qiymatlari kombinatsiyasi sanalmadi.

## Hujjatlar

| Bo‘lim | Ichida |
|---|---|
| [Amalni topish](INDEX.md) | Har bir amal, yo‘l va ssenariy soni |
| [Rol inventari](roles/README.md) | Kim nimani qabul qiladi va kimga beradi |
| [Asosiy jadval](matrix.csv) | Har bir IDning to‘rt mustaqil qiymati, actor, manbalar va dalil |
| [Juftliklar](role-pairs/README.md) | Aynan bir xodim, boshqa xodim va teskari yo‘nalish |
| [Qo‘llanish sababi](role-pairs/applicability.csv) | Amal × yo‘nalish, zanjir yoki aloqasizlik sababi |
| [Topshirishlar](handoffs/README.md) | Obyekt, holat va tranzaksiya chegaralari |
| [Ko‘p qadamli yo‘llar](multi-actor/README.md) | Avvalgi operator qaytishi va uchinchi shaxs |
| [Qarorlar](decision-tables/README.md) | Bir xil rol, boshqa shaxs va Cut jadvali |
| [Resume va Re-pause](decision-tables/resume-re-pause.md) | Oltita yo‘nalish va tarixiy tadqiqot |
| [Test qamrovi](test-coverage/README.md) | Hisoblash usuli, sohalar va assertionlar |
| [Bajarilgan testlar](test-coverage/runs.md) | Tanlovlar, takroriy xato va cheklovlar |
| [Sinov loyihalari](missing-scenarios/README.md) | Yetishmagan Given / When / Then |
| [Nomuvofiqliklar](inconsistencies/README.md) | F1–F9 uchun ikkala qatlamdagi dalillar |
| [Biznes qarorlari](open-questions/README.md) | Aniqlashtirishlar va ta’sirlangan IDlar |
| [Audit jurnali](PROGRESS.md) | Qamrab olingan va amalda sinalmagan qismlar |

## Bir o‘zgarishni qanday tekshirish kerak

1. [Indeks](INDEX.md) orqali amalni toping. Masalan REPAUSE ichida bitta Cut uchun olti identity yo‘lini va uchinchi xodimni oling. [Juftliklar](role-pairs/README.md) dan teskari yo‘nalishni ham tekshiring.
2. ID ostidagi Given va When ni o‘qing. Faqat profilni almashtirib, aynan shu role hamda boshqa ref bilan qaytaring. Keyingi sinovda bir xil ref va boshqa rol tomonini tekshiring. Bir xil shaxs roli o‘zgarganda serverning haqiqiy session va scope tekshiruvini ajrating.
3. Operatsiyaning bosh qismida Flutter sahifasi va state, API, router, ruxsat, domen, saqlash hamda tegishli testlar berilgan. Keyingi amal va qaysi holat qayta o‘qilishi har bir CR ostida. CSV dagi qisqa dalildan to‘liq manba ro‘yxatiga evidence orqali o‘tiladi.
4. [Test rejasi](missing-scenarios/README.md) dan shu ID ni oling. Biznes talabi UNKNOWN bo‘lsa, kuzatilayotgan kod qarorini alohida saqlang. Savolga javob olinmasdan yangi mahsulot talabi sifatida tasdiqlamang.

## Belgilar va o‘lchov

- A1 va A2 ikki boshqa aparatchi. R1 va R2 ikki boshqa master. R1 bilan A1 bir odam degan ma’no yo‘q. Raqamlar ssenariy ichidagi mahalliy belgi. Haqiqiy ref teng bo‘lgan maxsus misol Given ichida yoziladi.
- Birinchi profil yozuv manbasi yoki oldingi ijrochi, oxirgisi keyingi ishtirokchi. Tayinlash, xabar yoki boshqa shaxsga yozishda HTTP ijrochi birinchi yoki o‘rtadagi shaxs bo‘lishi mumkin. Shuning uchun decision_actor alohida. Parallel urinishda ikkisi ham bor.
- Smena o‘zgarishi uchun har bir operatsiyada majburiy yagona shift_id yoki brigada ID mavjud deb olinmadi. Queue uchun role/ref, apparatus, stage, worker_handoff va holat tekshiriladi. Tayyorlovda jamoa, amaldagi a’zolik va apparat, inventarda warehouse va custody muhim.
- WIP muallifi, sessiya operatori, fizik claim egasi, hozirgi amal ijrochisi va inventory custody bir-biridan mustaqil. PREVIEW, GET yoki notification yozish vakolati bermaydi.
- P0 bevosita ishlab chiqarish, material, qaytarish yoki qaror egasiga yuqori ta’sirli holat. P1 boshqa nazorat va ko‘rinish holatlari. Ustuvorlik audit tavsifi, mahsulotdagi permission emas.

## To‘rtta natijani o‘qish

| Qiymat | Ma’nosi |
|---|---|
| ALLOWED | Berilgan shartlarda shu aniq qadam yoki ko‘rinish ruxsatli. |
| DENIED | So‘ralgan qadam rad yoki so‘ralgan yozuv berilmaydi. Sabab HTTP 403, 404, 409, 400, xizmat ulanmagan 503 yoki domen sharti bo‘lishi mumkin. |
| CONDITIONAL | Kamida bitta muhim shartga bog‘liq. Yetarli va yetarli bo‘lmagan variantlarni alohida sinash kerak. |
| NOT_APPLICABLE | Ushbu yo‘l uchun oldingi qadam yo‘q yoxud qaror tomonlari tegishli emas. |
| UNKNOWN | Dalil yoki kelishilgan talab yetarli emas. |

**expected_business** talabi hujjat, bevosita assert, yoki aniq buzilgan vakolat va yaxlitlik shartidan olinadi. Yaqin sinov asos bo‘lgan joylar expected_basis da qayd etilgan. Bu alohida mahsulot tasdig‘i olinganini bildirmaydi. **current_code** hozirgi manba oqimini, **existing_test** aynan shu holatni ajratuvchi assertni, **actual_verified** faqat qayta bajarilgan aniq qatlam natijasini beradi. Qamrov beshta qiymat va jamlash qoidalari [bu yerda](test-coverage/README.md). Bitta muvaffaqiyatli fixture butun integratsiyani tasdiqlamaydi.

## Manbalar

ERP havolalari joriy repo ildiziga, Flutter havolalari yonidagi accord_mobile_v2 reposiga olib boradi. Ikkalasini Samsung SSD dagi asl katalog tuzilmasida oching. [Tarixiy natijalar](../../../outputs/mes-agent-study-20261215/NATIJALAR.md) joriy ijrodan ajratilgan. Tekshiruv kuni, commitlar, usul va chegaralar [audit jurnalida](PROGRESS.md).
