# Qarorlar bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-EDITORDER-003

[CR-EDITORDER-003](../operations/15-qarorlar.md#cr-editorder-003) · P0 · PARTIALLY_COVERED · admin#1 → aparatchi#1

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Xuddi shu URL bilan A tahrir qilmoqchi.

**When** aparatchi#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-004

[CR-EDITORDER-004](../operations/15-qarorlar.md#cr-editorder-004) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1

**Given** material_taminotchi#1 tayyorlagan ishlab chiqarish orderi mavjud. GET dan keyin material ulanib birinchi qatlam himoyalangan.

**When** admin#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Server UI dagi restriction ni qayta hisoblaydi. 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-007

[CR-EDITORDER-007](../operations/15-qarorlar.md#cr-editorder-007) · P0 · PARTIALLY_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Xuddi shu URL bilan A tahrir qilmoqchi.

**When** aparatchi#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-008

[CR-EDITORDER-008](../operations/15-qarorlar.md#cr-editorder-008) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1

**Given** material_taminotchi#1 tayyorlagan ishlab chiqarish orderi mavjud. GET dan keyin material ulanib birinchi qatlam himoyalangan.

**When** brigader#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Server UI dagi restriction ni qayta hisoblaydi. 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-011

[CR-EDITORDER-011](../operations/15-qarorlar.md#cr-editorder-011) · P0 · PARTIALLY_COVERED · sales_manager#1 → aparatchi#1

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Xuddi shu URL bilan A tahrir qilmoqchi.

**When** aparatchi#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-012

[CR-EDITORDER-012](../operations/15-qarorlar.md#cr-editorder-012) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → sales_manager#1

**Given** material_taminotchi#1 tayyorlagan ishlab chiqarish orderi mavjud. GET dan keyin material ulanib birinchi qatlam himoyalangan.

**When** sales_manager#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Server UI dagi restriction ni qayta hisoblaydi. 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-013

[CR-EDITORDER-013](../operations/15-qarorlar.md#cr-editorder-013) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** brigader#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-014

[CR-EDITORDER-014](../operations/15-qarorlar.md#cr-editorder-014) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** admin#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-015

[CR-EDITORDER-015](../operations/15-qarorlar.md#cr-editorder-015) · P0 · PARTIALLY_COVERED · admin#1 → admin#2

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** admin#2 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-016

[CR-EDITORDER-016](../operations/15-qarorlar.md#cr-editorder-016) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#2

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** brigader#2 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-017

[CR-EDITORDER-017](../operations/15-qarorlar.md#cr-editorder-017) · P0 · PARTIALLY_COVERED · sales_manager#1 → brigader#1

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** brigader#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-018

[CR-EDITORDER-018](../operations/15-qarorlar.md#cr-editorder-018) · P0 · PARTIALLY_COVERED · sales_manager#1 → admin#1

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** admin#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-019

[CR-EDITORDER-019](../operations/15-qarorlar.md#cr-editorder-019) · P0 · PARTIALLY_COVERED · admin#1 → sales_manager#1

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** sales_manager#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-020

[CR-EDITORDER-020](../operations/15-qarorlar.md#cr-editorder-020) · P0 · PARTIALLY_COVERED · brigader#1 → sales_manager#1

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** sales_manager#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EDITORDER-021

[CR-EDITORDER-021](../operations/15-qarorlar.md#cr-editorder-021) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** admin#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EDITORDER-022

[CR-EDITORDER-022](../operations/15-qarorlar.md#cr-editorder-022) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** brigader#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EDITORDER-023

[CR-EDITORDER-023](../operations/15-qarorlar.md#cr-editorder-023) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** brigader#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EDITORDER-024

[CR-EDITORDER-024](../operations/15-qarorlar.md#cr-editorder-024) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** admin#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-EDITORDER-025

[CR-EDITORDER-025](../operations/15-qarorlar.md#cr-editorder-025) · P0 · PARTIALLY_COVERED · sales_manager#1 → admin#1 · [Q52](../open-questions/README.md#q52)

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** admin#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METRIC-006

[CR-METRIC-006](../operations/15-qarorlar.md#cr-metric-006) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Ishchi almashtirildi, o‘lchov yozayotgan shaxs boshqa. R faqat Cut.

**When** aparatchi#2 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Amaldagi ijrochi, real chiqargan shaxs, o‘lchov va waste kimga yozilishini tekshirish. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METRIC-007

[CR-METRIC-007](../operations/15-qarorlar.md#cr-metric-007) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Ishchi almashtirildi, o‘lchov yozayotgan shaxs boshqa. R faqat Cut.

**When** rezka_master#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Amaldagi ijrochi, real chiqargan shaxs, o‘lchov va waste kimga yozilishini tekshirish. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METRIC-008

[CR-METRIC-008](../operations/15-qarorlar.md#cr-metric-008) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Ishchi almashtirildi, o‘lchov yozayotgan shaxs boshqa. R faqat Cut.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Amaldagi ijrochi, real chiqargan shaxs, o‘lchov va waste kimga yozilishini tekshirish. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METRIC-009

[CR-METRIC-009](../operations/15-qarorlar.md#cr-metric-009) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Ishchi almashtirildi, o‘lchov yozayotgan shaxs boshqa. R faqat Cut.

**When** rezka_master#2 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Amaldagi ijrochi, real chiqargan shaxs, o‘lchov va waste kimga yozilishini tekshirish. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R2, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METRIC-010

[CR-METRIC-010](../operations/15-qarorlar.md#cr-metric-010) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Rezka, frame va bobina rejimi almashgan.

**When** rezka_master#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Har bir batch o‘z paytidagi flag bilan. Jami brutto faqat bir xil batch_id ni bir marta sanaydi. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METRIC-011

[CR-METRIC-011](../operations/15-qarorlar.md#cr-metric-011) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1 · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Rezka, frame va bobina rejimi almashgan.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Har bir batch o‘z paytidagi flag bilan. Jami brutto faqat bir xil batch_id ni bir marta sanaydi. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METRIC-012

[CR-METRIC-012](../operations/15-qarorlar.md#cr-metric-012) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1 · [Q52](../open-questions/README.md#q52)

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Rezka, frame va bobina rejimi almashgan.

**When** rezka_master#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Har bir batch o‘z paytidagi flag bilan. Jami brutto faqat bir xil batch_id ni bir marta sanaydi. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METRIC-013

[CR-METRIC-013](../operations/15-qarorlar.md#cr-metric-013) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Bobina o‘lchangan brutto dan katta. O‘lchovlar haqiqiy saqlash aniqligida solishtirilgan.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Yaroqsiz og‘irlik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-METRIC-014

[CR-METRIC-014](../operations/15-qarorlar.md#cr-metric-014) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Bobina o‘lchangan brutto dan katta. O‘lchovlar haqiqiy saqlash aniqligida solishtirilgan.

**When** rezka_master#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Yaroqsiz og‘irlik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-METRIC-015

[CR-METRIC-015](../operations/15-qarorlar.md#cr-metric-015) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Bobina o‘lchangan brutto dan katta. O‘lchovlar haqiqiy saqlash aniqligida solishtirilgan.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Yaroqsiz og‘irlik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-METRIC-016

[CR-METRIC-016](../operations/15-qarorlar.md#cr-metric-016) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Bobina o‘lchangan brutto dan katta. O‘lchovlar haqiqiy saqlash aniqligida solishtirilgan.

**When** rezka_master#2 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Yaroqsiz og‘irlik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-001

[CR-EVENT-001](../operations/15-qarorlar.md#cr-event-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** aparatchi#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-002

[CR-EVENT-002](../operations/15-qarorlar.md#cr-event-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** aparatchi#2 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-003

[CR-EVENT-003](../operations/15-qarorlar.md#cr-event-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** rezka_master#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-004

[CR-EVENT-004](../operations/15-qarorlar.md#cr-event-004) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** aparatchi#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-005

[CR-EVENT-005](../operations/15-qarorlar.md#cr-event-005) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** rezka_master#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-006

[CR-EVENT-006](../operations/15-qarorlar.md#cr-event-006) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** rezka_master#2 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-007

[CR-EVENT-007](../operations/15-qarorlar.md#cr-event-007) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Bir xil event_id, butun saqlash identik, PG ichki chaqirig‘i.

**When** aparatchi#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Qayta yozish sodir bo‘lmaydi. Aynan bir saqlash bo‘lsa replay. Qo‘shimcha reservation, log va output yo‘q. Oddiy ikkinchi HTTP Start alohida rad bo‘lishi mumkin. Rev va state qayta olinadi. Birinchi commitdan keyingi response xatosi yangi yozishga asos emas.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-008

[CR-EVENT-008](../operations/15-qarorlar.md#cr-event-008) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q52](../open-questions/README.md#q52)

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Bir xil event_id, butun saqlash identik, PG ichki chaqirig‘i.

**When** rezka_master#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Qayta yozish sodir bo‘lmaydi. Aynan bir saqlash bo‘lsa replay. Qo‘shimcha reservation, log va output yo‘q. Oddiy ikkinchi HTTP Start alohida rad bo‘lishi mumkin. Rev va state qayta olinadi. Birinchi commitdan keyingi response xatosi yangi yozishga asos emas.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-011

[CR-EVENT-011](../operations/15-qarorlar.md#cr-event-011) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Oldingi commit dan keyin yangi ijrochi eski ekrandan Start qilmoqda.

**When** aparatchi#2 HTTP orqali Start yuboradi.

**Then** Eskirgan ekran bandlikni bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-012

[CR-EVENT-012](../operations/15-qarorlar.md#cr-event-012) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Oldingi commit dan keyin yangi ijrochi eski ekrandan Start qilmoqda.

**When** rezka_master#1 HTTP orqali Start yuboradi.

**Then** Eskirgan ekran bandlikni bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-013

[CR-EVENT-013](../operations/15-qarorlar.md#cr-event-013) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Oldingi commit dan keyin yangi ijrochi eski ekrandan Start qilmoqda.

**When** aparatchi#1 HTTP orqali Start yuboradi.

**Then** Eskirgan ekran bandlikni bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-EVENT-014

[CR-EVENT-014](../operations/15-qarorlar.md#cr-event-014) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Oldingi commit dan keyin yangi ijrochi eski ekrandan Start qilmoqda.

**When** rezka_master#2 HTTP orqali Start yuboradi.

**Then** Eskirgan ekran bandlikni bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-001

[CR-ESTIMATE-001](../operations/15-qarorlar.md#cr-estimate-001) · P1 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** admin#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-002

[CR-ESTIMATE-002](../operations/15-qarorlar.md#cr-estimate-002) · P1 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** admin#2 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-003

[CR-ESTIMATE-003](../operations/15-qarorlar.md#cr-estimate-003) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** brigader#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-004

[CR-ESTIMATE-004](../operations/15-qarorlar.md#cr-estimate-004) · P1 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** admin#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-005

[CR-ESTIMATE-005](../operations/15-qarorlar.md#cr-estimate-005) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** brigader#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-006

[CR-ESTIMATE-006](../operations/15-qarorlar.md#cr-estimate-006) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** brigader#2 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-007

[CR-ESTIMATE-007](../operations/15-qarorlar.md#cr-estimate-007) · P1 · PARTIALLY_COVERED · sales_manager#1 → admin#1 · [Q52](../open-questions/README.md#q52)

**Given** sales_manager#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** admin#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-008

[CR-ESTIMATE-008](../operations/15-qarorlar.md#cr-estimate-008) · P1 · PARTIALLY_COVERED · sales_manager#1 → brigader#1 · [Q52](../open-questions/README.md#q52)

**Given** sales_manager#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** brigader#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-009

[CR-ESTIMATE-009](../operations/15-qarorlar.md#cr-estimate-009) · P1 · PARTIALLY_COVERED · admin#1 → sales_manager#1 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** sales_manager#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-010

[CR-ESTIMATE-010](../operations/15-qarorlar.md#cr-estimate-010) · P1 · PARTIALLY_COVERED · brigader#1 → sales_manager#1 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** sales_manager#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ESTIMATE-011

[CR-ESTIMATE-011](../operations/15-qarorlar.md#cr-estimate-011) · P1 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** admin#1 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-012

[CR-ESTIMATE-012](../operations/15-qarorlar.md#cr-estimate-012) · P1 · PARTIALLY_COVERED · admin#1 → admin#2

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** admin#2 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-013

[CR-ESTIMATE-013](../operations/15-qarorlar.md#cr-estimate-013) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** brigader#1 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-014

[CR-ESTIMATE-014](../operations/15-qarorlar.md#cr-estimate-014) · P1 · PARTIALLY_COVERED · brigader#1 → admin#1

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** admin#1 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-015

[CR-ESTIMATE-015](../operations/15-qarorlar.md#cr-estimate-015) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** brigader#1 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-016

[CR-ESTIMATE-016](../operations/15-qarorlar.md#cr-estimate-016) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** brigader#2 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-017

[CR-ESTIMATE-017](../operations/15-qarorlar.md#cr-estimate-017) · P1 · NOT_COVERED · admin#1 → aparatchi#1

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** aparatchi#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-018

[CR-ESTIMATE-018](../operations/15-qarorlar.md#cr-estimate-018) · P1 · NOT_COVERED · admin#1 → rezka_master#1

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** rezka_master#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-019

[CR-ESTIMATE-019](../operations/15-qarorlar.md#cr-estimate-019) · P1 · NOT_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** aparatchi#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-020

[CR-ESTIMATE-020](../operations/15-qarorlar.md#cr-estimate-020) · P1 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** rezka_master#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-021

[CR-ESTIMATE-021](../operations/15-qarorlar.md#cr-estimate-021) · P1 · NOT_COVERED · admin#1 → sales_manager#1

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** sales_manager#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-ESTIMATE-022

[CR-ESTIMATE-022](../operations/15-qarorlar.md#cr-estimate-022) · P1 · NOT_COVERED · brigader#1 → sales_manager#1

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** sales_manager#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-001

[CR-DOCNUM-001](../operations/15-qarorlar.md#cr-docnum-001) · P1 · NOT_COVERED · admin#1 → admin#1 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** admin#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DOCNUM-002

[CR-DOCNUM-002](../operations/15-qarorlar.md#cr-docnum-002) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** admin#2 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DOCNUM-003

[CR-DOCNUM-003](../operations/15-qarorlar.md#cr-docnum-003) · P1 · NOT_COVERED · admin#1 → brigader#1 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** brigader#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DOCNUM-004

[CR-DOCNUM-004](../operations/15-qarorlar.md#cr-docnum-004) · P1 · NOT_COVERED · brigader#1 → admin#1 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** admin#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DOCNUM-005

[CR-DOCNUM-005](../operations/15-qarorlar.md#cr-docnum-005) · P1 · NOT_COVERED · brigader#1 → brigader#1 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** brigader#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DOCNUM-006

[CR-DOCNUM-006](../operations/15-qarorlar.md#cr-docnum-006) · P1 · NOT_COVERED · brigader#1 → brigader#2 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** brigader#2 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DOCNUM-007

[CR-DOCNUM-007](../operations/15-qarorlar.md#cr-docnum-007) · P1 · NOT_COVERED · admin#1 → admin#1

**Given** admin#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** admin#1 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-008

[CR-DOCNUM-008](../operations/15-qarorlar.md#cr-docnum-008) · P1 · NOT_COVERED · admin#1 → admin#2

**Given** admin#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** admin#2 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-009

[CR-DOCNUM-009](../operations/15-qarorlar.md#cr-docnum-009) · P1 · NOT_COVERED · admin#1 → brigader#1

**Given** admin#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** brigader#1 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-010

[CR-DOCNUM-010](../operations/15-qarorlar.md#cr-docnum-010) · P1 · NOT_COVERED · brigader#1 → admin#1

**Given** brigader#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** admin#1 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-011

[CR-DOCNUM-011](../operations/15-qarorlar.md#cr-docnum-011) · P1 · NOT_COVERED · brigader#1 → brigader#1

**Given** brigader#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** brigader#1 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-012

[CR-DOCNUM-012](../operations/15-qarorlar.md#cr-docnum-012) · P1 · NOT_COVERED · brigader#1 → brigader#2

**Given** brigader#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** brigader#2 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-013

[CR-DOCNUM-013](../operations/15-qarorlar.md#cr-docnum-013) · P1 · NOT_COVERED · admin#1 → aparatchi#1 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** aparatchi#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-014

[CR-DOCNUM-014](../operations/15-qarorlar.md#cr-docnum-014) · P1 · NOT_COVERED · admin#1 → rezka_master#1 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** rezka_master#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-015

[CR-DOCNUM-015](../operations/15-qarorlar.md#cr-docnum-015) · P1 · NOT_COVERED · admin#1 → sales_manager#1 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** sales_manager#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-016

[CR-DOCNUM-016](../operations/15-qarorlar.md#cr-docnum-016) · P1 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** aparatchi#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-017

[CR-DOCNUM-017](../operations/15-qarorlar.md#cr-docnum-017) · P1 · NOT_COVERED · brigader#1 → rezka_master#1 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** rezka_master#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-DOCNUM-018

[CR-DOCNUM-018](../operations/15-qarorlar.md#cr-docnum-018) · P1 · NOT_COVERED · brigader#1 → sales_manager#1 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** sales_manager#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id.

### CR-MIX-001

[CR-MIX-001](../operations/15-qarorlar.md#cr-mix-001) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q52](../open-questions/README.md#q52)

**Given** material_taminotchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MIX-002

[CR-MIX-002](../operations/15-qarorlar.md#cr-mix-002) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q52](../open-questions/README.md#q52)

**Given** tayyorlov_masteri#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MIX-003

[CR-MIX-003](../operations/15-qarorlar.md#cr-mix-003) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MIX-004

[CR-MIX-004](../operations/15-qarorlar.md#cr-mix-004) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#2 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MIX-005

[CR-MIX-005](../operations/15-qarorlar.md#cr-mix-005) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1 · [Q52](../open-questions/README.md#q52)

**Given** admin#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MIX-006

[CR-MIX-006](../operations/15-qarorlar.md#cr-mix-006) · P1 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MIX-007

[CR-MIX-007](../operations/15-qarorlar.md#cr-mix-007) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 → aparatchi#2 · [Q52](../open-questions/README.md#q52)

**Given** material_taminotchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Material o‘zgardi, eski va yangi o‘lchovlar mustaqil.

**When** aparatchi#2 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bitta specification aralashma hisoblanmaydi. Mavjud bo‘lmagan GSM ni nolga almashtirmaslik. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MIX-008

[CR-MIX-008](../operations/15-qarorlar.md#cr-mix-008) · P1 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 → aparatchi#1 · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Material o‘zgardi, eski va yangi o‘lchovlar mustaqil.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bitta specification aralashma hisoblanmaydi. Mavjud bo‘lmagan GSM ni nolga almashtirmaslik. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-MIX-009

[CR-MIX-009](../operations/15-qarorlar.md#cr-mix-009) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 → aparatchi#2 · [Q52](../open-questions/README.md#q52)

**Given** tayyorlov_masteri#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Material o‘zgardi, eski va yangi o‘lchovlar mustaqil.

**When** aparatchi#2 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bitta specification aralashma hisoblanmaydi. Mavjud bo‘lmagan GSM ni nolga almashtirmaslik. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · order, revision, hisob qiymatlari, material yoki event_id. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.
