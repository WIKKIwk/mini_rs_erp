# Tasdiqsiz amaldan keyin

[Amallar kesimi](actions.csv) · [Mobil oqimlar](paths.md) · [Noaniq javob shartlari](../lost-responses/scenarios.csv). `PHASES` tekshirilgan mobil yo‘l, `SERVER_REPLAY` faqat serverdagi takror va tekshiriladigan obyekt. Qayta ochish va qo‘lda tekshirish bo‘yicha ko‘rsatmalar tavsiya. Barcha amallar uchun tayyor UI, receipt endpointi yoki avtomatik kompensatsiya bor degani emas.

1. Operatorning bitta niyatini saqlang. Joriy server, role, actor, apparat, order, sessiya, vaqt, fizik QR, mavjud request/receipt va revni solishtiring. Token yoki maxfiy ma’lumotni hisobotga kiritmang.
2. So‘rov aniq yuborilmagan bo‘lsa lokal preflight va yorliqni ham tekshiring. Serverga yetishi mumkin bo‘lsa **tasdiqsiz** holatda saqlang. Yangi intake, chiqim yoki yopishni avtomatik boshlamang.
3. Avval mavjud ruxsat bilan statusni qayta o‘qing. Eski snapshotdan ajrating. Server yozuvni kech tugatishi mumkin. Birinchi o‘qishda yo‘q bo‘lsa yakuniy deb qabul qilmang. R117 GET reconciliation yozadi, uni umumiy zararsiz tekshiruvga tenglashtirmang.
4. Receipt va tana teng bo‘lsa saqlangan natijadan foydalaning, keyin joriy holatni ham o‘qing. Receipt faqat oldingi buyruq dalili. Stale yoki duplicate rad javobi oldingi commitga mos kelishi mumkin. Yangi kalit boshqa niyat sanalishi mumkin.
5. Server bilan fizik son mos kelmasa yoki bir nechta mumkin bo‘lgan natija bo‘lsa tegishli mas’ulga obyekt IDsi va farqni bering. Qoldiqni ko‘r-ko‘rona tahrirlash, o‘chirish yoki qayta submit ikkilangan harakatga olib kelishi mumkin. Session rollbacki, materialni qaytarish va reprint alohida biznes amallari, DB rollback emas.
6. Boshqa telefonni yangi mijoz deb hisoblang. [SharedPreferences](https://pub.dev/packages/shared_preferences) diskkacha yetib borish kafolatini bermaydi. Qurilmada pending yo‘qligi serverda receipt yo‘qligini bildirmaydi. Qayta kirishda ham actor, session va permissionlarni tekshiring.

| Misol | Avval tekshiriladigan dalil | Qaysi qadam xavfli |
|---|---|---|
| QR bilan Start | Joriy session va claim, apparat, skan rejasi | Yetishmagan rejani tiklash uchun yangi Start |
| Sarf yoki split | Oldingi command va lot harakati, ota va bola | Pendingni o‘chirib boshqa ID bilan sarflash |
| Material qaytishi | Aniq return token, claim va yangi egasi | Yangi egadan eski niyat uchun bo‘shatish |
| Chiqim va chop | Saqlangan frame, QR, qog‘oz, printer holati | Bitta qog‘oz yetishmasa chiqimni boshidan boshlash |
| RPS | Har bir EPCga receipt, stock, event va batch | Confirm yo‘qolganda keyingi prepare bilan yangi yorliq |
| Qolip va paddon | Kod, joriy joy, ochiq checkout va label | Qisman qabul bo‘lgan guruhni butunlay qayta berish |
| Order va navbat | Asl key, order raqami, target, versiya va joriy ro‘yxat | Ko‘chirish xatosiga boshqa order ochish |
