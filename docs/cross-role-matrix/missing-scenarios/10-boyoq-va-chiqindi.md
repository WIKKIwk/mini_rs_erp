# Boyoq va chiqindi bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-PAINT-002

[CR-PAINT-002](../operations/10-boyoq-va-chiqindi.md#cr-paint-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → boyoqchi#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. Faqat mos rasm va bo‘sh items.

**When** aparatchi#1 so‘rovni yuboradi va boyoqchi#1 qabul qiluvchilar ro‘yxatida natijani o‘qiydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — waiting_for_boyoqchi_input. To‘liq qiymatlardan Mix, spirt va sof bo‘yoq hisoblanadi. Faqat rasm bo‘lsa waiting_for_boyoqchi_input. Asl sender saqlanadi. B yetishmagan miqdorlarni kiritadi yoki yakuniy hisobni ko‘radi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINT-003

[CR-PAINT-003](../operations/10-boyoq-va-chiqindi.md#cr-paint-003) · P0 · PARTIALLY_COVERED · brigader#1 → boyoqchi#1 · [Q47](../open-questions/README.md#q47)

**Given** brigader#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. Bevosita create capability va valid request.

**When** brigader#1 so‘rovni yuboradi va boyoqchi#1 qabul qiluvchilar ro‘yxatida natijani o‘qiydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Queue sig‘imi bu alohida endpoint orqali tekshirilmaydi. To‘liq qiymatlardan Mix, spirt va sof bo‘yoq hisoblanadi. Faqat rasm bo‘lsa waiting_for_boyoqchi_input. Asl sender saqlanadi. B yetishmagan miqdorlarni kiritadi yoki yakuniy hisobni ko‘radi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PAINT-004

[CR-PAINT-004](../operations/10-boyoq-va-chiqindi.md#cr-paint-004) · P0 · PARTIALLY_COVERED · admin#1 → boyoqchi#1 · [Q47](../open-questions/README.md#q47)

**Given** admin#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. Bevosita create capability va valid request.

**When** admin#1 so‘rovni yuboradi va boyoqchi#1 qabul qiluvchilar ro‘yxatida natijani o‘qiydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Queue sig‘imi bu alohida endpoint orqali tekshirilmaydi. To‘liq qiymatlardan Mix, spirt va sof bo‘yoq hisoblanadi. Faqat rasm bo‘lsa waiting_for_boyoqchi_input. Asl sender saqlanadi. B yetishmagan miqdorlarni kiritadi yoki yakuniy hisobni ko‘radi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PAINT-005

[CR-PAINT-005](../operations/10-boyoq-va-chiqindi.md#cr-paint-005) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. A yaratgan qaytim. Faqat B ga ajratilgan inbox.

**When** aparatchi#1 B ning inbox ini ochadi.

**Then** Yuboruvchi A ning read vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINT-006

[CR-PAINT-006](../operations/10-boyoq-va-chiqindi.md#cr-paint-006) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. A yaratgan qaytim. Faqat B ga ajratilgan inbox.

**When** aparatchi#2 B ning inbox ini ochadi.

**Then** Yuboruvchi A ning read vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINT-008

[CR-PAINT-008](../operations/10-boyoq-va-chiqindi.md#cr-paint-008) · P0 · NOT_COVERED · boyoqchi#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** boyoqchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. B create qilmoqchi yoki R shu endpointga kiradi.

**When** boyoqchi#1 mustaqil qaytim yaratadi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Standart role yoki marshrut taqiqi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** B1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINT-009

[CR-PAINT-009](../operations/10-boyoq-va-chiqindi.md#cr-paint-009) · P0 · NOT_COVERED · rezka_master#1 → boyoqchi#1 · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. B create qilmoqchi yoki R shu endpointga kiradi.

**When** rezka_master#1 mustaqil qaytim yaratadi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Standart role yoki marshrut taqiqi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINT-010

[CR-PAINT-010](../operations/10-boyoq-va-chiqindi.md#cr-paint-010) · P0 · NOT_COVERED · aparatchi#1 → boyoqchi#1 · [Q23](../open-questions/README.md#q23)

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. To‘g‘ri formatdagi order va canonical apparat, A bu mashinaga tayinlanmagan. Bevosita create yo‘li.

**When** aparatchi#1 so‘rovni yuboradi va boyoqchi#1 qabul qiluvchilar ro‘yxatida natijani o‘qiydi.

**Then** Biznes qarori ochiq (Q23). Tekshiriladigan kod natijasi — create da sender va qiymatlar tekshiriladi. Ushbu yo‘lda mashina assignmenti qayta olinmaydi. To‘liq qiymatlardan Mix, spirt va sof bo‘yoq hisoblanadi. Faqat rasm bo‘lsa waiting_for_boyoqchi_input. Asl sender saqlanadi. B yetishmagan miqdorlarni kiritadi yoki yakuniy hisobni ko‘radi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PAINTDONE-004

[CR-PAINTDONE-004](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-004) · P0 · NOT_COVERED · boyoqchi#1 → boyoqchi#2 · [Q23](../open-questions/README.md#q23)

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. B1 tugatgan, B2 eskirgan kartada boshqa qiymatlar bilan yuboradi.

**When** boyoqchi#2 hisobni complete qiladi.

**Then** Biznes qarori ochiq (Q23). Tekshiriladigan kod natijasi — UPDATE 0 qator, ayni completed qaytadi. B1 hisoblari o‘zgarmaydi. B2 o‘z natijasi qabul qilingan deb xato tushunmasligini tekshirish. B ro‘yxatni yangilaydi, o‘z qoralamasini tozalaydi. Ikkinchi javobda birinchi hisobni tekshirish.

**Amal ijrochisi** B2 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal B2.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTDONE-005

[CR-PAINTDONE-005](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-005) · P0 · NOT_COVERED · aparatchi#1 → boyoqchi#1 → boyoqchi#2 · [Q23](../open-questions/README.md#q23)

**Given** aparatchi#1 qatnashgan qaytimda B javobi kutiladi. B1 tugatgan, B2 eskirgan kartada boshqa qiymatlar bilan yuboradi.

**When** boyoqchi#2 hisobni complete qiladi.

**Then** Biznes qarori ochiq (Q23). Tekshiriladigan kod natijasi — UPDATE 0 qator, ayni completed qaytadi. B1 hisoblari o‘zgarmaydi. B2 o‘z natijasi qabul qilingan deb xato tushunmasligini tekshirish. B ro‘yxatni yangilaydi, o‘z qoralamasini tozalaydi. Ikkinchi javobda birinchi hisobni tekshirish.

**Amal ijrochisi** B2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal B2.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTDONE-006

[CR-PAINTDONE-006](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-006) · P0 · NOT_COVERED · aparatchi#1 → boyoqchi#1 → aparatchi#1

**Given** aparatchi#1 qatnashgan qaytimda B javobi kutiladi. B inboxidagi yozuv.

**When** aparatchi#1 hisobni complete qiladi.

**Then** Submitter roliga javobni yakunlash huquqi avtomatik berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTDONE-007

[CR-PAINTDONE-007](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-007) · P0 · PARTIALLY_COVERED · boyoqchi#1 → aparatchi#1

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. B inboxidagi yozuv.

**When** aparatchi#1 hisobni complete qiladi.

**Then** Submitter roliga javobni yakunlash huquqi avtomatik berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTDONE-008

[CR-PAINTDONE-008](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-008) · P0 · PARTIALLY_COVERED · boyoqchi#1 → brigader#1

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. B inboxidagi yozuv.

**When** brigader#1 hisobni complete qiladi.

**Then** Submitter roliga javobni yakunlash huquqi avtomatik berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTDONE-009

[CR-PAINTDONE-009](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-009) · P0 · PARTIALLY_COVERED · boyoqchi#1 → admin#1

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. B inboxidagi yozuv.

**When** admin#1 hisobni complete qiladi.

**Then** Submitter roliga javobni yakunlash huquqi avtomatik berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTDONE-010

[CR-PAINTDONE-010](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-010) · P0 · NOT_COVERED · boyoqchi#1 → boyoqchi#2 · [Q23](../open-questions/README.md#q23)

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. Ikkala B kutayotgan kartani parallel saqlaydi.

**When** boyoqchi#2 hisobni complete qiladi.

**Then** Biznes qarori ochiq (Q23). Tekshiriladigan kod natijasi — UPDATE faqat waiting holatiga ega qatorni oladi. Bitta calculation saqlanishi va ikkala foydalanuvchiga bir xil yakuniy yozuv qaytishi tekshirilsin. Yakunlagan B ref ushbu UPDATE da yozilmaydi. B ro‘yxatni yangilaydi, o‘z qoralamasini tozalaydi. Ikkinchi javobda birinchi hisobni tekshirish.

**Amal ijrochisi** B2 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal B2.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-002

[CR-BIN-002](../operations/10-boyoq-va-chiqindi.md#cr-bin-002) · P0 · NOT_COVERED · chiqindi_qabulchi#1 → chiqindi_qabulchi#2 · [Q25](../open-questions/README.md#q25)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Bo‘sh quti, ikkala C ham faol.

**When** chiqindi_qabulchi#2 quti nomi yoki apparatlarini yangilaydi.

**Then** Biznes qarori ochiq (Q25). Tekshiriladigan kod natijasi — Configure da dastlabki yaratuvchiga tenglik yo‘q. Yangi qoidalar kelgusi cycle uchun amal qiladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** C2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-008

[CR-BIN-008](../operations/10-boyoq-va-chiqindi.md#cr-bin-008) · P0 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → tayyorlov_masteri#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Profil va qutiga shu apparat berilgan.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Route testida store gacha yetadi. 503 saqlash muvaffaqiyati sifatida olinmadi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-009

[CR-BIN-009](../operations/10-boyoq-va-chiqindi.md#cr-bin-009) · P0 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Profil va qutiga shu apparat berilgan.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Route testida store gacha yetadi. 503 saqlash muvaffaqiyati sifatida olinmadi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-010

[CR-BIN-010](../operations/10-boyoq-va-chiqindi.md#cr-bin-010) · P0 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Profil va qutiga shu apparat berilgan.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Route testida store gacha yetadi. 503 saqlash muvaffaqiyati sifatida olinmadi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-011

[CR-BIN-011](../operations/10-boyoq-va-chiqindi.md#cr-bin-011) · P0 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → tayyorlov_masteri#1

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Boshqa, berilmagan apparat.

**When** tayyorlov_masteri#1 begona apparatdagi active qutini o‘qiydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-012

[CR-BIN-012](../operations/10-boyoq-va-chiqindi.md#cr-bin-012) · P0 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → homashyo_rezkachi#1

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Boshqa, berilmagan apparat.

**When** homashyo_rezkachi#1 begona apparatdagi active qutini o‘qiydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-013

[CR-BIN-013](../operations/10-boyoq-va-chiqindi.md#cr-bin-013) · P0 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → metalayzer#1

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Boshqa, berilmagan apparat.

**When** metalayzer#1 begona apparatdagi active qutini o‘qiydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-014

[CR-BIN-014](../operations/10-boyoq-va-chiqindi.md#cr-bin-014) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-015

[CR-BIN-015](../operations/10-boyoq-va-chiqindi.md#cr-bin-015) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-016

[CR-BIN-016](../operations/10-boyoq-va-chiqindi.md#cr-bin-016) · P0 · PARTIALLY_COVERED · aparatchi#1 → tayyorlov_masteri#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-017

[CR-BIN-017](../operations/10-boyoq-va-chiqindi.md#cr-bin-017) · P0 · PARTIALLY_COVERED · aparatchi#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-018

[CR-BIN-018](../operations/10-boyoq-va-chiqindi.md#cr-bin-018) · P0 · PARTIALLY_COVERED · aparatchi#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-019

[CR-BIN-019](../operations/10-boyoq-va-chiqindi.md#cr-bin-019) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-020

[CR-BIN-020](../operations/10-boyoq-va-chiqindi.md#cr-bin-020) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-021

[CR-BIN-021](../operations/10-boyoq-va-chiqindi.md#cr-bin-021) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-022

[CR-BIN-022](../operations/10-boyoq-va-chiqindi.md#cr-bin-022) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-023

[CR-BIN-023](../operations/10-boyoq-va-chiqindi.md#cr-bin-023) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-024

[CR-BIN-024](../operations/10-boyoq-va-chiqindi.md#cr-bin-024) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-025

[CR-BIN-025](../operations/10-boyoq-va-chiqindi.md#cr-bin-025) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → tayyorlov_masteri#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-026

[CR-BIN-026](../operations/10-boyoq-va-chiqindi.md#cr-bin-026) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#1

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-027

[CR-BIN-027](../operations/10-boyoq-va-chiqindi.md#cr-bin-027) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#2 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-028

[CR-BIN-028](../operations/10-boyoq-va-chiqindi.md#cr-bin-028) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-029

[CR-BIN-029](../operations/10-boyoq-va-chiqindi.md#cr-bin-029) · P0 · PARTIALLY_COVERED · metalayzer#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-030

[CR-BIN-030](../operations/10-boyoq-va-chiqindi.md#cr-bin-030) · P0 · PARTIALLY_COVERED · metalayzer#1 → tayyorlov_masteri#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-031

[CR-BIN-031](../operations/10-boyoq-va-chiqindi.md#cr-bin-031) · P0 · PARTIALLY_COVERED · metalayzer#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-032

[CR-BIN-032](../operations/10-boyoq-va-chiqindi.md#cr-bin-032) · P0 · PARTIALLY_COVERED · metalayzer#1 → metalayzer#1

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-033

[CR-BIN-033](../operations/10-boyoq-va-chiqindi.md#cr-bin-033) · P0 · PARTIALLY_COVERED · metalayzer#1 → metalayzer#2 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BIN-034

[CR-BIN-034](../operations/10-boyoq-va-chiqindi.md#cr-bin-034) · P0 · NOT_COVERED · chiqindi_qabulchi#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Faol Cut va assigned apparat. V2 workerMode da quti tugmasi ochiladi.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R ning /waste/bins/active va assign yo‘llari mobile allowlist da yo‘q. Handler R ni tanisa ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-035

[CR-BIN-035](../operations/10-boyoq-va-chiqindi.md#cr-bin-035) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 tegishli qutini sozlagan yoki apparatda ochgan. Faol Cut va assigned apparat. V2 workerMode da quti tugmasi ochiladi.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R ning /waste/bins/active va assign yo‘llari mobile allowlist da yo‘q. Handler R ni tanisa ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-036

[CR-BIN-036](../operations/10-boyoq-va-chiqindi.md#cr-bin-036) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 tegishli qutini sozlagan yoki apparatda ochgan. Faol Cut va assigned apparat. V2 workerMode da quti tugmasi ochiladi.

**When** rezka_master#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R ning /waste/bins/active va assign yo‘llari mobile allowlist da yo‘q. Handler R ni tanisa ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-037

[CR-BIN-037](../operations/10-boyoq-va-chiqindi.md#cr-bin-037) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Faol Cut va assigned apparat. V2 workerMode da quti tugmasi ochiladi.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R ning /waste/bins/active va assign yo‘llari mobile allowlist da yo‘q. Handler R ni tanisa ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-038

[CR-BIN-038](../operations/10-boyoq-va-chiqindi.md#cr-bin-038) · P0 · NOT_COVERED · chiqindi_qabulchi#1 → tayyorlov_ishchisi#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Qutini operator sifatida assign qilish so‘raldi.

**When** tayyorlov_ishchisi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Inspeksiya yoki bichim rolidan operatorda yozish kelib chiqmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-039

[CR-BIN-039](../operations/10-boyoq-va-chiqindi.md#cr-bin-039) · P0 · NOT_COVERED · chiqindi_qabulchi#1 → brigader#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Qutini operator sifatida assign qilish so‘raldi.

**When** brigader#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Inspeksiya yoki bichim rolidan operatorda yozish kelib chiqmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-040

[CR-BIN-040](../operations/10-boyoq-va-chiqindi.md#cr-bin-040) · P0 · NOT_COVERED · chiqindi_qabulchi#1 → admin#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Qutini operator sifatida assign qilish so‘raldi.

**When** admin#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Inspeksiya yoki bichim rolidan operatorda yozish kelib chiqmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-041

[CR-BIN-041](../operations/10-boyoq-va-chiqindi.md#cr-bin-041) · P0 · NOT_COVERED · tayyorlov_masteri#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-042

[CR-BIN-042](../operations/10-boyoq-va-chiqindi.md#cr-bin-042) · P0 · NOT_COVERED · homashyo_rezkachi#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BIN-043

[CR-BIN-043](../operations/10-boyoq-va-chiqindi.md#cr-bin-043) · P0 · NOT_COVERED · metalayzer#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-005

[CR-WENTRY-005](../operations/10-boyoq-va-chiqindi.md#cr-wentry-005) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Ikkalasi ochiq qutiga o‘z yozuvini kiritgan.

**When** aparatchi#2 siklning umumiy massasini tekshiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — 3.25 + 1.75 = 5 kg. Har bir sabab va actor alohida. Ikki yozuv bitta expected ga kiradi. Kunlik ajratish ref bilan. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A2.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-006

[CR-WENTRY-006](../operations/10-boyoq-va-chiqindi.md#cr-wentry-006) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Cut da boshqa operator avvalgi hisobotdagi request_id bilan yana action jo‘natdi.

**When** aparatchi#2 shu report qiymatini yana yuboradi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Entry kalitida actor ham bor. Yuqoridagi session va idempotency tekshiruvi muhim. Eski session bo‘lsa action rad etilishi, yangi qonuniy progress bo‘lsa aynan bitta yangi entry yaratilishi tekshirilsin. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A2.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WENTRY-007

[CR-WENTRY-007](../operations/10-boyoq-va-chiqindi.md#cr-wentry-007) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Cut da boshqa operator avvalgi hisobotdagi request_id bilan yana action jo‘natdi.

**When** rezka_master#1 shu report qiymatini yana yuboradi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Entry kalitida actor ham bor. Yuqoridagi session va idempotency tekshiruvi muhim. Eski session bo‘lsa action rad etilishi, yangi qonuniy progress bo‘lsa aynan bitta yangi entry yaratilishi tekshirilsin. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WENTRY-008

[CR-WENTRY-008](../operations/10-boyoq-va-chiqindi.md#cr-wentry-008) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. Cut da boshqa operator avvalgi hisobotdagi request_id bilan yana action jo‘natdi.

**When** aparatchi#1 shu report qiymatini yana yuboradi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Entry kalitida actor ham bor. Yuqoridagi session va idempotency tekshiruvi muhim. Eski session bo‘lsa action rad etilishi, yangi qonuniy progress bo‘lsa aynan bitta yangi entry yaratilishi tekshirilsin. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WENTRY-009

[CR-WENTRY-009](../operations/10-boyoq-va-chiqindi.md#cr-wentry-009) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. Cut da boshqa operator avvalgi hisobotdagi request_id bilan yana action jo‘natdi.

**When** rezka_master#2 shu report qiymatini yana yuboradi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Entry kalitida actor ham bor. Yuqoridagi session va idempotency tekshiruvi muhim. Eski session bo‘lsa action rad etilishi, yangi qonuniy progress bo‘lsa aynan bitta yangi entry yaratilishi tekshirilsin. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R2.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WENTRY-010

[CR-WENTRY-010](../operations/10-boyoq-va-chiqindi.md#cr-wentry-010) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Operator scope mos. O‘ziga tegishli pending yozuv mavjudligi ham talab qilinadi.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Bu rollar uchun production manbadan entry paydo bo‘lishi alohida isbotlanmagan. Faqat tanlangan mos entry bir marta cycle ga yoziladi. Kutilgan kg va pending ro‘yxat yangilanadi. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WENTRY-011

[CR-WENTRY-011](../operations/10-boyoq-va-chiqindi.md#cr-wentry-011) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#1

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Operator scope mos. O‘ziga tegishli pending yozuv mavjudligi ham talab qilinadi.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Bu rollar uchun production manbadan entry paydo bo‘lishi alohida isbotlanmagan. Faqat tanlangan mos entry bir marta cycle ga yoziladi. Kutilgan kg va pending ro‘yxat yangilanadi. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** H1 · **Avval** oldingi yozuv yoki obyekt H1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal H1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WENTRY-012

[CR-WENTRY-012](../operations/10-boyoq-va-chiqindi.md#cr-wentry-012) · P0 · PARTIALLY_COVERED · metalayzer#1 → metalayzer#1

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Operator scope mos. O‘ziga tegishli pending yozuv mavjudligi ham talab qilinadi.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Bu rollar uchun production manbadan entry paydo bo‘lishi alohida isbotlanmagan. Faqat tanlangan mos entry bir marta cycle ga yoziladi. Kutilgan kg va pending ro‘yxat yangilanadi. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WENTRY-013

[CR-WENTRY-013](../operations/10-boyoq-va-chiqindi.md#cr-wentry-013) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R ning entry si. R uchun route yopiq, A uchun owner boshqa.

**When** rezka_master#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Reconcile to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-014

[CR-WENTRY-014](../operations/10-boyoq-va-chiqindi.md#cr-wentry-014) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R ning entry si. R uchun route yopiq, A uchun owner boshqa.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Reconcile to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** yozuv muallifi R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-015

[CR-WENTRY-015](../operations/10-boyoq-va-chiqindi.md#cr-wentry-015) · P0 · NOT_COVERED · aparatchi#1 → tayyorlov_masteri#1

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun aparatchi#1 ga tegishli valid pending yozuv mavjud. tayyorlov_masteri#1 tegishli operator, ammo boshqa role/ref.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** yozuv muallifi A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-016

[CR-WENTRY-016](../operations/10-boyoq-va-chiqindi.md#cr-wentry-016) · P0 · NOT_COVERED · aparatchi#1 → homashyo_rezkachi#1

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun aparatchi#1 ga tegishli valid pending yozuv mavjud. homashyo_rezkachi#1 tegishli operator, ammo boshqa role/ref.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** yozuv muallifi A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-017

[CR-WENTRY-017](../operations/10-boyoq-va-chiqindi.md#cr-wentry-017) · P0 · NOT_COVERED · aparatchi#1 → metalayzer#1

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun aparatchi#1 ga tegishli valid pending yozuv mavjud. metalayzer#1 tegishli operator, ammo boshqa role/ref.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** yozuv muallifi A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-018

[CR-WENTRY-018](../operations/10-boyoq-va-chiqindi.md#cr-wentry-018) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun tayyorlov_masteri#1 ga tegishli valid pending yozuv mavjud. aparatchi#1 tegishli operator, ammo boshqa role/ref.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-019

[CR-WENTRY-019](../operations/10-boyoq-va-chiqindi.md#cr-wentry-019) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun tayyorlov_masteri#1 ga tegishli valid pending yozuv mavjud. tayyorlov_masteri#2 tegishli operator, ammo boshqa role/ref.

**When** tayyorlov_masteri#2 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-020

[CR-WENTRY-020](../operations/10-boyoq-va-chiqindi.md#cr-wentry-020) · P0 · NOT_COVERED · tayyorlov_masteri#1 → homashyo_rezkachi#1

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun tayyorlov_masteri#1 ga tegishli valid pending yozuv mavjud. homashyo_rezkachi#1 tegishli operator, ammo boshqa role/ref.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-021

[CR-WENTRY-021](../operations/10-boyoq-va-chiqindi.md#cr-wentry-021) · P0 · NOT_COVERED · tayyorlov_masteri#1 → metalayzer#1

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun tayyorlov_masteri#1 ga tegishli valid pending yozuv mavjud. metalayzer#1 tegishli operator, ammo boshqa role/ref.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-022

[CR-WENTRY-022](../operations/10-boyoq-va-chiqindi.md#cr-wentry-022) · P0 · NOT_COVERED · homashyo_rezkachi#1 → aparatchi#1

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun homashyo_rezkachi#1 ga tegishli valid pending yozuv mavjud. aparatchi#1 tegishli operator, ammo boshqa role/ref.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-023

[CR-WENTRY-023](../operations/10-boyoq-va-chiqindi.md#cr-wentry-023) · P0 · NOT_COVERED · homashyo_rezkachi#1 → tayyorlov_masteri#1

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun homashyo_rezkachi#1 ga tegishli valid pending yozuv mavjud. tayyorlov_masteri#1 tegishli operator, ammo boshqa role/ref.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-024

[CR-WENTRY-024](../operations/10-boyoq-va-chiqindi.md#cr-wentry-024) · P0 · NOT_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#2

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun homashyo_rezkachi#1 ga tegishli valid pending yozuv mavjud. homashyo_rezkachi#2 tegishli operator, ammo boshqa role/ref.

**When** homashyo_rezkachi#2 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H2 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-025

[CR-WENTRY-025](../operations/10-boyoq-va-chiqindi.md#cr-wentry-025) · P0 · NOT_COVERED · homashyo_rezkachi#1 → metalayzer#1

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun homashyo_rezkachi#1 ga tegishli valid pending yozuv mavjud. metalayzer#1 tegishli operator, ammo boshqa role/ref.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-026

[CR-WENTRY-026](../operations/10-boyoq-va-chiqindi.md#cr-wentry-026) · P0 · NOT_COVERED · metalayzer#1 → aparatchi#1

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun metalayzer#1 ga tegishli valid pending yozuv mavjud. aparatchi#1 tegishli operator, ammo boshqa role/ref.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-027

[CR-WENTRY-027](../operations/10-boyoq-va-chiqindi.md#cr-wentry-027) · P0 · NOT_COVERED · metalayzer#1 → tayyorlov_masteri#1

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun metalayzer#1 ga tegishli valid pending yozuv mavjud. tayyorlov_masteri#1 tegishli operator, ammo boshqa role/ref.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-028

[CR-WENTRY-028](../operations/10-boyoq-va-chiqindi.md#cr-wentry-028) · P0 · NOT_COVERED · metalayzer#1 → homashyo_rezkachi#1

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun metalayzer#1 ga tegishli valid pending yozuv mavjud. homashyo_rezkachi#1 tegishli operator, ammo boshqa role/ref.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-029

[CR-WENTRY-029](../operations/10-boyoq-va-chiqindi.md#cr-wentry-029) · P0 · NOT_COVERED · metalayzer#1 → metalayzer#2

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun metalayzer#1 ga tegishli valid pending yozuv mavjud. metalayzer#2 tegishli operator, ammo boshqa role/ref.

**When** metalayzer#2 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M2 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-030

[CR-WENTRY-030](../operations/10-boyoq-va-chiqindi.md#cr-wentry-030) · P0 · NOT_COVERED · rezka_master#1 → tayyorlov_masteri#1

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R reportidan qolgan, hali qutiga ulanmagan yozuv.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Keyingi ijrochi assignment bilan avvalgi owner talabini chetlab o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** yozuv muallifi R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-031

[CR-WENTRY-031](../operations/10-boyoq-va-chiqindi.md#cr-wentry-031) · P0 · NOT_COVERED · rezka_master#1 → homashyo_rezkachi#1

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R reportidan qolgan, hali qutiga ulanmagan yozuv.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Keyingi ijrochi assignment bilan avvalgi owner talabini chetlab o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** yozuv muallifi R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-032

[CR-WENTRY-032](../operations/10-boyoq-va-chiqindi.md#cr-wentry-032) · P0 · NOT_COVERED · rezka_master#1 → metalayzer#1

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R reportidan qolgan, hali qutiga ulanmagan yozuv.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Keyingi ijrochi assignment bilan avvalgi owner talabini chetlab o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** yozuv muallifi R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-033

[CR-WENTRY-033](../operations/10-boyoq-va-chiqindi.md#cr-wentry-033) · P0 · NOT_COVERED · tayyorlov_masteri#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Master o‘z faol Cut uskunasida pending yozuvni ko‘rmoqchi.

**When** rezka_master#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li operator handleriga yetib bormaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-034

[CR-WENTRY-034](../operations/10-boyoq-va-chiqindi.md#cr-wentry-034) · P0 · NOT_COVERED · homashyo_rezkachi#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Master o‘z faol Cut uskunasida pending yozuvni ko‘rmoqchi.

**When** rezka_master#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li operator handleriga yetib bormaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WENTRY-035

[CR-WENTRY-035](../operations/10-boyoq-va-chiqindi.md#cr-wentry-035) · P0 · NOT_COVERED · metalayzer#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Master o‘z faol Cut uskunasida pending yozuvni ko‘rmoqchi.

**When** rezka_master#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li operator handleriga yetib bormaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINSWAP-004

[CR-BINSWAP-004](../operations/10-boyoq-va-chiqindi.md#cr-binswap-004) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Replacement ushbu apparatga ruxsatsiz.

**When** aparatchi#2 submit bilan replacement kodini yuboradi.

**Then** Eski ochiq quti saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINSWAP-005

[CR-BINSWAP-005](../operations/10-boyoq-va-chiqindi.md#cr-binswap-005) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#1 submit bilan replacement kodini yuboradi.

**Then** Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-006

[CR-BINSWAP-006](../operations/10-boyoq-va-chiqindi.md#cr-binswap-006) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#2 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-007

[CR-BINSWAP-007](../operations/10-boyoq-va-chiqindi.md#cr-binswap-007) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-008

[CR-BINSWAP-008](../operations/10-boyoq-va-chiqindi.md#cr-binswap-008) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-009

[CR-BINSWAP-009](../operations/10-boyoq-va-chiqindi.md#cr-binswap-009) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → tayyorlov_masteri#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-010

[CR-BINSWAP-010](../operations/10-boyoq-va-chiqindi.md#cr-binswap-010) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#1

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#1 submit bilan replacement kodini yuboradi.

**Then** Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-011

[CR-BINSWAP-011](../operations/10-boyoq-va-chiqindi.md#cr-binswap-011) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#2 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#2 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-012

[CR-BINSWAP-012](../operations/10-boyoq-va-chiqindi.md#cr-binswap-012) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-013

[CR-BINSWAP-013](../operations/10-boyoq-va-chiqindi.md#cr-binswap-013) · P0 · PARTIALLY_COVERED · metalayzer#1 → tayyorlov_masteri#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-014

[CR-BINSWAP-014](../operations/10-boyoq-va-chiqindi.md#cr-binswap-014) · P0 · PARTIALLY_COVERED · metalayzer#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-015

[CR-BINSWAP-015](../operations/10-boyoq-va-chiqindi.md#cr-binswap-015) · P0 · PARTIALLY_COVERED · metalayzer#1 → metalayzer#1

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#1 submit bilan replacement kodini yuboradi.

**Then** Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-016

[CR-BINSWAP-016](../operations/10-boyoq-va-chiqindi.md#cr-binswap-016) · P0 · PARTIALLY_COVERED · metalayzer#1 → metalayzer#2 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#2 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-017

[CR-BINSWAP-017](../operations/10-boyoq-va-chiqindi.md#cr-binswap-017) · P0 · PARTIALLY_COVERED · aparatchi#1 → tayyorlov_masteri#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-018

[CR-BINSWAP-018](../operations/10-boyoq-va-chiqindi.md#cr-binswap-018) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-019

[CR-BINSWAP-019](../operations/10-boyoq-va-chiqindi.md#cr-binswap-019) · P0 · PARTIALLY_COVERED · aparatchi#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-020

[CR-BINSWAP-020](../operations/10-boyoq-va-chiqindi.md#cr-binswap-020) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-021

[CR-BINSWAP-021](../operations/10-boyoq-va-chiqindi.md#cr-binswap-021) · P0 · PARTIALLY_COVERED · aparatchi#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-022

[CR-BINSWAP-022](../operations/10-boyoq-va-chiqindi.md#cr-binswap-022) · P0 · PARTIALLY_COVERED · metalayzer#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINSWAP-023

[CR-BINSWAP-023](../operations/10-boyoq-va-chiqindi.md#cr-binswap-023) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 ochgan quti va sikl ma’lum. R apparatda, qutini topshirishga urindi.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Router /waste yo‘lini o‘tkazmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINSWAP-024

[CR-BINSWAP-024](../operations/10-boyoq-va-chiqindi.md#cr-binswap-024) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 ochgan quti va sikl ma’lum. R apparatda, qutini topshirishga urindi.

**When** rezka_master#2 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Router /waste yo‘lini o‘tkazmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINSWAP-025

[CR-BINSWAP-025](../operations/10-boyoq-va-chiqindi.md#cr-binswap-025) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. R apparatda, qutini topshirishga urindi.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Router /waste yo‘lini o‘tkazmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINSWAP-026

[CR-BINSWAP-026](../operations/10-boyoq-va-chiqindi.md#cr-binswap-026) · P0 · NOT_COVERED · chiqindi_qabulchi#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 ochgan quti va sikl ma’lum. C operator bo‘lib submit qilmoqda yoki C qabul qilgan siklga A boshqa replacement bermoqchi.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Qabul va submit turli yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINSWAP-027

[CR-BINSWAP-027](../operations/10-boyoq-va-chiqindi.md#cr-binswap-027) · P0 · NOT_COVERED · aparatchi#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. C operator bo‘lib submit qilmoqda yoki C qabul qilgan siklga A boshqa replacement bermoqchi.

**When** chiqindi_qabulchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Qabul va submit turli yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINSWAP-028

[CR-BINSWAP-028](../operations/10-boyoq-va-chiqindi.md#cr-binswap-028) · P0 · NOT_COVERED · tayyorlov_masteri#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINSWAP-029

[CR-BINSWAP-029](../operations/10-boyoq-va-chiqindi.md#cr-binswap-029) · P0 · NOT_COVERED · homashyo_rezkachi#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINSWAP-030

[CR-BINSWAP-030](../operations/10-boyoq-va-chiqindi.md#cr-binswap-030) · P0 · NOT_COVERED · metalayzer#1 → rezka_master#1 · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WEIGH-005

[CR-WEIGH-005](../operations/10-boyoq-va-chiqindi.md#cr-weigh-005) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WEIGH-006

[CR-WEIGH-006](../operations/10-boyoq-va-chiqindi.md#cr-weigh-006) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WEIGH-007

[CR-WEIGH-007](../operations/10-boyoq-va-chiqindi.md#cr-weigh-007) · P0 · PARTIALLY_COVERED · metalayzer#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WEIGH-008

[CR-WEIGH-008](../operations/10-boyoq-va-chiqindi.md#cr-weigh-008) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt H1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WEIGH-009

[CR-WEIGH-009](../operations/10-boyoq-va-chiqindi.md#cr-weigh-009) · P0 · PARTIALLY_COVERED · rezka_master#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-WEIGH-011

[CR-WEIGH-011](../operations/10-boyoq-va-chiqindi.md#cr-weigh-011) · P0 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → chiqindi_qabulchi#2

**Given** chiqindi_qabulchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Oldin C1 qabul qilgan. Qolgan maydonlar aynan teng.

**When** chiqindi_qabulchi#2 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** received_by_ref boshqa. Conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C2 · **Avval** oldingi yozuv yoki obyekt C1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WEIGH-012

[CR-WEIGH-012](../operations/10-boyoq-va-chiqindi.md#cr-weigh-012) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Operator yoki admin qabul qilmoqda.

**When** aparatchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** C ning o‘rnini bosmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WEIGH-013

[CR-WEIGH-013](../operations/10-boyoq-va-chiqindi.md#cr-weigh-013) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Operator yoki admin qabul qilmoqda.

**When** admin#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** C ning o‘rnini bosmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WEIGH-014

[CR-WEIGH-014](../operations/10-boyoq-va-chiqindi.md#cr-weigh-014) · P0 · NOT_COVERED · aparatchi#1 → chiqindi_qabulchi#1 → aparatchi#1

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. C olgan eski quti. A qaytadan receive qilmoqchi.

**When** aparatchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Aktiv sikl yoki berilgan apparat qabul vakolati bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WEIGH-015

[CR-WEIGH-015](../operations/10-boyoq-va-chiqindi.md#cr-weigh-015) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. A keyingi og‘irlikni qabul qilmoqchi.

**When** aparatchi#2 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Quti operatori qabulchi C rolini almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-WEIGH-016

[CR-WEIGH-016](../operations/10-boyoq-va-chiqindi.md#cr-weigh-016) · P0 · NOT_COVERED · chiqindi_qabulchi#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. A keyingi og‘irlikni qabul qilmoqchi.

**When** aparatchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Quti operatori qabulchi C rolini almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt C1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTIMG-004

[CR-PAINTIMG-004](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-004) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 rasm yuklagan va lokal qoralama ochgan. Boshqa ref da B read huquqi yo‘q.

**When** aparatchi#2 rasmni so‘raydi.

**Then** Rasm ham, lokal draft scope ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTIMG-005

[CR-PAINTIMG-005](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-005) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q12](../open-questions/README.md#q12)

**Given** aparatchi#1 rasm yuklagan va lokal qoralama ochgan. Laboratoriya sharti, boshqa rolga tegishli ref matni aynan teng.

**When** brigader#1 rasmni so‘raydi.

**Then** Biznes qarori ochiq (Q12). Tekshiriladigan kod natijasi — Rasm tekshiruvi ref bo‘yicha. Rasm o‘qiladi, stock mutatsiyasi yo‘q. Worker draft kaliti actorRef, orderId va apparat. B draft kaliti actorRef va requestId. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTIMG-006

[CR-PAINTIMG-006](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-006) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q12](../open-questions/README.md#q12)

**Given** aparatchi#1 rasm yuklagan va lokal qoralama ochgan. Laboratoriya sharti, boshqa rolga tegishli ref matni aynan teng.

**When** admin#1 rasmni so‘raydi.

**Then** Biznes qarori ochiq (Q12). Tekshiriladigan kod natijasi — Rasm tekshiruvi ref bo‘yicha. Rasm o‘qiladi, stock mutatsiyasi yo‘q. Worker draft kaliti actorRef, orderId va apparat. B draft kaliti actorRef va requestId. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-PAINTIMG-007

[CR-PAINTIMG-007](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-007) · P1 · PARTIALLY_COVERED · boyoqchi#1 → boyoqchi#2 · [Q47](../open-questions/README.md#q47)

**Given** boyoqchi#1 rasm yuklagan va lokal qoralama ochgan. Bir qurilmada B profili qayta ochildi.

**When** boyoqchi#2 rasmni va saqlangan qoralamani qayta ochadi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Lokal qoralama actorRef va requestId mos bo‘lsa tiklanadi. Rasm o‘qiladi, stock mutatsiyasi yo‘q. Worker draft kaliti actorRef, orderId va apparat. B draft kaliti actorRef va requestId. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** B2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PAINTIMG-008

[CR-PAINTIMG-008](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-008) · P1 · PARTIALLY_COVERED · boyoqchi#1 → boyoqchi#1

**Given** boyoqchi#1 rasm yuklagan va lokal qoralama ochgan. Bir qurilmada B profili qayta ochildi.

**When** boyoqchi#1 rasmni va saqlangan qoralamani qayta ochadi.

**Then** Lokal qoralama actorRef va requestId mos bo‘lsa tiklanadi. Rasm o‘qiladi, stock mutatsiyasi yo‘q. Worker draft kaliti actorRef, orderId va apparat. B draft kaliti actorRef va requestId. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** B1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PAINTIMG-009

[CR-PAINTIMG-009](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-009) · P1 · NOT_COVERED · boyoqchi#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** boyoqchi#1 rasm yuklagan va lokal qoralama ochgan. B1 ga berilgan qaytimning asl rasmini A1 yuklagan.

**When** A1 o‘zi yuklagan rasmni qayta so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ko‘rish qaytimni yakunlash huquqi bermaydi. Rasm saqlangan va owner mos bo‘lsa ko‘rinadi. Boshqa operator uchun shu IDning o‘zi yetmaydi. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DAILYWASTE-001

[CR-DAILYWASTE-001](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-001) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. A ning musbat entry lari.

**When** aparatchi#1 kunlik chiqindi sahifasini ochadi.

**Then** Birlik kg. Shaxsiy sana kesimi qaytadi. O‘qish quti va stockni o‘zgartirmaydi. Sanani almashtirib ayni profilni tekshirish. Bichim ishlarining alohida cutting/daily sahifasi ham bor.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-002

[CR-DAILYWASTE-002](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-002) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. A2 ayni apparatda.

**When** aparatchi#2 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — A2 ga faqat o‘z entry lari. Umumiy quti jami bu hisobotdan farq qiladi. Shaxsiy sana kesimi qaytadi. O‘qish quti va stockni o‘zgartirmaydi. Sanani almashtirib ayni profilni tekshirish. Bichim ishlarining alohida cutting/daily sahifasi ham bor.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-003

[CR-DAILYWASTE-003](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-003) · P1 · CONFLICT · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1 · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Astatka mavjud. V2 route va widget testida metrdagi natija kutilgan. ERP testi aynan 403 kutadi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — V2 mock 200 va m. ERPda GET /waste/daily buyruq I allowlist idan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-004

[CR-DAILYWASTE-004](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-004) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I2 bir jamoada.

**When** tayyorlov_ishchisi#2 kunlik chiqindi sahifasini ochadi.

**Then** Endpoint to‘silgan. Store darajasida ham I1 ning astatkasi boshqa workerga ko‘chmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-006

[CR-DAILYWASTE-006](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-006) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Operator qutisi yoki receiver ekrani umumiy worker daily vakolati bermaydi.

**When** rezka_master#1 kunlik chiqindi sahifasini ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-007

[CR-DAILYWASTE-007](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-007) · P1 · NOT_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#1

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Operator qutisi yoki receiver ekrani umumiy worker daily vakolati bermaydi.

**When** homashyo_rezkachi#1 kunlik chiqindi sahifasini ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-008

[CR-DAILYWASTE-008](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-008) · P1 · NOT_COVERED · metalayzer#1 → metalayzer#1

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Operator qutisi yoki receiver ekrani umumiy worker daily vakolati bermaydi.

**When** metalayzer#1 kunlik chiqindi sahifasini ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-009

[CR-DAILYWASTE-009](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-009) · P1 · NOT_COVERED · chiqindi_qabulchi#1 → chiqindi_qabulchi#1

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Operator qutisi yoki receiver ekrani umumiy worker daily vakolati bermaydi.

**When** chiqindi_qabulchi#1 kunlik chiqindi sahifasini ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-010

[CR-DAILYWASTE-010](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-010) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Xuddi shu rolning boshqa xodimi bor.

**When** rezka_master#2 kunlik chiqindi sahifasini ochadi.

**Then** Kunlik shaxsiy yo‘lga ikkinchi operatorning ref qiymati huquq bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-011

[CR-DAILYWASTE-011](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-011) · P1 · NOT_COVERED · homashyo_rezkachi#1 → homashyo_rezkachi#2

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Xuddi shu rolning boshqa xodimi bor.

**When** homashyo_rezkachi#2 kunlik chiqindi sahifasini ochadi.

**Then** Kunlik shaxsiy yo‘lga ikkinchi operatorning ref qiymati huquq bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-012

[CR-DAILYWASTE-012](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-012) · P1 · NOT_COVERED · metalayzer#1 → metalayzer#2

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Xuddi shu rolning boshqa xodimi bor.

**When** metalayzer#2 kunlik chiqindi sahifasini ochadi.

**Then** Kunlik shaxsiy yo‘lga ikkinchi operatorning ref qiymati huquq bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-013

[CR-DAILYWASTE-013](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-013) · P1 · NOT_COVERED · chiqindi_qabulchi#1 → chiqindi_qabulchi#2

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Xuddi shu rolning boshqa xodimi bor.

**When** chiqindi_qabulchi#2 kunlik chiqindi sahifasini ochadi.

**Then** Kunlik shaxsiy yo‘lga ikkinchi operatorning ref qiymati huquq bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-014

[CR-DAILYWASTE-014](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-014) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan rezka_master#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-015

[CR-DAILYWASTE-015](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-015) · P1 · NOT_COVERED · homashyo_rezkachi#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan homashyo_rezkachi#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-016

[CR-DAILYWASTE-016](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-016) · P1 · NOT_COVERED · metalayzer#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan metalayzer#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-017

[CR-DAILYWASTE-017](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-017) · P1 · NOT_COVERED · chiqindi_qabulchi#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan chiqindi_qabulchi#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-018

[CR-DAILYWASTE-018](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-018) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan tayyorlov_ishchisi#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-019

[CR-DAILYWASTE-019](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-019) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali aparatchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-020

[CR-DAILYWASTE-020](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-020) · P1 · NOT_COVERED · aparatchi#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali aparatchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-021

[CR-DAILYWASTE-021](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-021) · P1 · NOT_COVERED · aparatchi#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali aparatchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-022

[CR-DAILYWASTE-022](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-022) · P1 · NOT_COVERED · aparatchi#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali aparatchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-023

[CR-DAILYWASTE-023](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-023) · P1 · NOT_COVERED · rezka_master#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali rezka_master#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-024

[CR-DAILYWASTE-024](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-024) · P1 · NOT_COVERED · rezka_master#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali rezka_master#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-025

[CR-DAILYWASTE-025](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-025) · P1 · NOT_COVERED · rezka_master#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali rezka_master#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-026

[CR-DAILYWASTE-026](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-026) · P1 · NOT_COVERED · homashyo_rezkachi#1 → rezka_master#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali homashyo_rezkachi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-027

[CR-DAILYWASTE-027](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-027) · P1 · NOT_COVERED · homashyo_rezkachi#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali homashyo_rezkachi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-028

[CR-DAILYWASTE-028](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-028) · P1 · NOT_COVERED · homashyo_rezkachi#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali homashyo_rezkachi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-029

[CR-DAILYWASTE-029](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-029) · P1 · NOT_COVERED · metalayzer#1 → rezka_master#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali metalayzer#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-030

[CR-DAILYWASTE-030](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-030) · P1 · NOT_COVERED · metalayzer#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali metalayzer#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-031

[CR-DAILYWASTE-031](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-031) · P1 · NOT_COVERED · metalayzer#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali metalayzer#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-032

[CR-DAILYWASTE-032](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-032) · P1 · NOT_COVERED · chiqindi_qabulchi#1 → rezka_master#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali chiqindi_qabulchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-033

[CR-DAILYWASTE-033](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-033) · P1 · NOT_COVERED · chiqindi_qabulchi#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali chiqindi_qabulchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-034

[CR-DAILYWASTE-034](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-034) · P1 · NOT_COVERED · chiqindi_qabulchi#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali chiqindi_qabulchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-035

[CR-DAILYWASTE-035](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-035) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → rezka_master#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali tayyorlov_ishchisi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-036

[CR-DAILYWASTE-036](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-036) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → homashyo_rezkachi#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali tayyorlov_ishchisi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-037

[CR-DAILYWASTE-037](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-037) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → metalayzer#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali tayyorlov_ishchisi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-038

[CR-DAILYWASTE-038](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-038) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → chiqindi_qabulchi#1 · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali tayyorlov_ishchisi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-039

[CR-DAILYWASTE-039](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-039) · P1 · NOT_COVERED · aparatchi#1 → tayyorlov_ishchisi#1 · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-040

[CR-DAILYWASTE-040](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-040) · P1 · NOT_COVERED · rezka_master#1 → tayyorlov_ishchisi#1 · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-041

[CR-DAILYWASTE-041](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-041) · P1 · NOT_COVERED · homashyo_rezkachi#1 → tayyorlov_ishchisi#1 · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-042

[CR-DAILYWASTE-042](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-042) · P1 · NOT_COVERED · metalayzer#1 → tayyorlov_ishchisi#1 · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-DAILYWASTE-043

[CR-DAILYWASTE-043](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-043) · P1 · NOT_COVERED · chiqindi_qabulchi#1 → tayyorlov_ishchisi#1 · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINRESET-003

[CR-BINRESET-003](../operations/10-boyoq-va-chiqindi.md#cr-binreset-003) · P1 · NOT_COVERED · chiqindi_qabulchi#1 → chiqindi_qabulchi#2 · [Q25](../open-questions/README.md#q25)

**Given** chiqindi_qabulchi#1 qabul qilgan quti. Ikkalasi shu omborga biriktirilgan.

**When** chiqindi_qabulchi#2 Reset qiladi.

**Then** Biznes qarori ochiq (Q25). Tekshiriladigan kod natijasi — Avvalgi receiver_ref tengligi talab qilinmaydi. reset_by va vaqt saqlanadi. Quti bo‘shaydi, olingan kg va receipt tarixi saqlanadi. Boshqa operator shu kod bilan yangi cycle ochishi mumkin.

**Amal ijrochisi** C2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINRESET-004

[CR-BINRESET-004](../operations/10-boyoq-va-chiqindi.md#cr-binreset-004) · P1 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → chiqindi_qabulchi#2 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 qabul qilgan quti. Eski manzilsiz, reset qilinmagan receipt.

**When** chiqindi_qabulchi#2 destination beradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C2 ruxsatli chiqindi omborini tanlashi kerak. Bitta manzil va credit, bir xil destination takrori dublikat bermaydi. Boshqa manzilga o‘tish conflict. Boshqa operator shu kod bilan yangi cycle ochishi mumkin.

**Amal ijrochisi** C2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINRESET-005

[CR-BINRESET-005](../operations/10-boyoq-va-chiqindi.md#cr-binreset-005) · P1 · PARTIALLY_COVERED · aparatchi#1 → chiqindi_qabulchi#1 → aparatchi#2 · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 qabul qilgan quti. C qabul qildi, reset va access mos.

**When** aparatchi#2 eski QR ni yangi ishga assign qiladi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Oldingi sikl qayta ochilmaydi. Yangi cycle identifikatori. Oldingi kg tarixda qoladi. Boshqa operator shu kod bilan yangi cycle ochishi mumkin.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINRESET-006

[CR-BINRESET-006](../operations/10-boyoq-va-chiqindi.md#cr-binreset-006) · P1 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → chiqindi_qabulchi#2 → aparatchi#1 · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 qabul qilgan quti. C qabul qildi, reset va access mos.

**When** aparatchi#1 eski QR ni yangi ishga assign qiladi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Oldingi sikl qayta ochilmaydi. Yangi cycle identifikatori. Oldingi kg tarixda qoladi. Boshqa operator shu kod bilan yangi cycle ochishi mumkin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-BINRESET-007

[CR-BINRESET-007](../operations/10-boyoq-va-chiqindi.md#cr-binreset-007) · P1 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → aparatchi#1

**Given** chiqindi_qabulchi#1 qabul qilgan quti. A yoki D eski qutini bo‘shatmoqda.

**When** aparatchi#1 Reset qiladi.

**Then** Native receiver kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

### CR-BINRESET-008

[CR-BINRESET-008](../operations/10-boyoq-va-chiqindi.md#cr-binreset-008) · P1 · PARTIALLY_COVERED · chiqindi_qabulchi#1 → admin#1

**Given** chiqindi_qabulchi#1 qabul qilgan quti. A yoki D eski qutini bo‘shatmoqda.

**When** admin#1 Reset qiladi.

**Then** Native receiver kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.
