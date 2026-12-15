# 10. Qayerda uzilsa nima qoladi

[4 136 nuqta](../failure-matrix.csv) · [29 aniq holat](scenarios.csv) · [diagrammalar](../diagrams/README.md) · [sinov kartalari](../missing-tests/README.md)

Bu sinov dizayni. Baza va xizmatga xato berilmadi. `FAIL` bir amal va shartli nuqta, `FAULT` bir nechta nuqtani bog‘lovchi konkret misol, `GAP` esa bajarilishi kerak bo‘lgan tekshiruv. Birgalikda qo‘shib defektlar deb hisoblamang.

| Nuqta | Ma’nosi |
|---|---|
| INPUT, ACCESS, STATE | Faqat birinchi mutatsiyadan oldingi rad. Mavjud validatorni manbadan tanlang. Kodda bo‘lmagan alohida tekshiruvni faraz qilmang. Masalan R117 GET validatsiyadan keyin yozishi mumkin. |
| POOL, READ | Tegishli SELECT, lock yoki control nuqtalaridan bittadan uzing. O‘qishlar `sql_ids` da guruhlangan. Alohida pool transactionni qaytarmaydi. Post-read bo‘lsa RELOAD natijasini oling. |
| BEGIN, DML | 228 marta ko‘rsatilgan ochiq TX boshlanishi, 1 749 ta amal, unit va o‘zgartiruvchi SQL uchligi. 1 695 noyob amal va SQL juftligi. Bir helper bir necha unitdan chaqirilishi [alohida tekshirildi](../transactions/shared-sql.csv). SQL ID tartib raqami emas. |
| ABORT, UNKNOWN | Birinchisida DB bekor qilganini bilamiz. Ikkinchisida yakuniy javob yo‘q. `40001` yoki `40P01` ni xuddi commit javobi yo‘qolgandek talqin qilmang. |
| JSON, SESSION | PGdan tashqarida. RAM va disk, session store va cache holatini alohida tekshiring. |
| RELOAD, EFFECT, RESPONSE, CLIENT | Tasdiqlangan yozuvdan keyingi xato. Xabar, chop, UI va oldingi bosqichlarni alohida o‘lchang. 219 chaqiruvli hamda 6 API-only yo‘lga client nuqtasi berildi, qolgan 7 da tasdiqlangan V2 yo‘li yo‘q. |

**Sinovdan oldin.** `operation_id`, `unit_id`, `sql_ids` ni [amallar](../operation-inventory.csv), [saqlash](../transactions/units.csv) va [aniq SQL](../operations/sql.csv) ga ulang. Shartli yo‘llar to‘plamidan bir yaroqli fixture tanlang. Hamma helperlar birga chaqirilmaydi. Tegishli SQL haqiqatan bajarilishiga alohida success trace bilan guvoh bo‘ling. Mos kelmasa N/A, yetib borganligi isbotlanmasa UNKNOWN. Reja tekshiruvi boshqa statementdan oldin yoki keyin turishi mumkin. [Asosiy yozuv ketma-ketligi](../transactions/critical.md) va Rust satri ustun.

**Sinovda.** Avval commit bo‘lgan eski holatni mustaqil o‘qing. Bittadan faultni tegishli await yoki SQLga bog‘lang. Qat’iy SQL xatosi, shartli UPDATE 0, erta qaytish, task drop va javob yo‘qolishini alohida tuting. Tranzaksiya yakunlanganidan keyin yangi connectiondan qoldiq, raw payload, summa, assignment, lifecycle, tarix, receipt va eventlarni solishtiring. `?` tarqalganda va xato yutilganda natija farqini tekshiring. Oldingi `nextval` oralig‘i, tashqi qurilma va mustaqil commit qaytmaydi.

**Tiklash.** Avval aynan saqlangan input va eski kalit bilan tekshiring. Keyin alohida fixtureda yangi kalit va o‘zgargan payloadni sinang. Timeout birinchi ish tugaganini anglatmaydi. Noma’lum natijani takror chop yoki qayta sarf bilan aniqlamang. [Tiklash mezonlari](../recovery/actions.csv) qo‘lda tekshiruvni ham o‘z ichiga oladi. Realdagi foydalanuvchi, qurilma, bot, push yoki faylni ishlatmang.
