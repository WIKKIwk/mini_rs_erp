# Paddon bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-ACTIVEPAL-006

[CR-ACTIVEPAL-006](../operations/12-paddon.md#cr-activepal-006) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** rezka_master#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-007

[CR-ACTIVEPAL-007](../operations/12-paddon.md#cr-activepal-007) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** aparatchi#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-008

[CR-ACTIVEPAL-008](../operations/12-paddon.md#cr-activepal-008) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** rezka_master#1 o‘z selectionini o‘qiydi.

**Then** Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-009

[CR-ACTIVEPAL-009](../operations/12-paddon.md#cr-activepal-009) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** rezka_master#2 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-010

[CR-ACTIVEPAL-010](../operations/12-paddon.md#cr-activepal-010) · P0 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** admin#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-011

[CR-ACTIVEPAL-011](../operations/12-paddon.md#cr-activepal-011) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** brigader#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-012

[CR-ACTIVEPAL-012](../operations/12-paddon.md#cr-activepal-012) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** aparatchi#1 use_active_paddon bilan Roll Complete qiladi.

**Then** Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ACTIVEPAL-013

[CR-ACTIVEPAL-013](../operations/12-paddon.md#cr-activepal-013) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** aparatchi#2 use_active_paddon bilan Roll Complete qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ACTIVEPAL-014

[CR-ACTIVEPAL-014](../operations/12-paddon.md#cr-activepal-014) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** rezka_master#1 use_active_paddon bilan Roll Complete qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ACTIVEPAL-015

[CR-ACTIVEPAL-015](../operations/12-paddon.md#cr-activepal-015) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** aparatchi#1 use_active_paddon bilan Roll Complete qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ACTIVEPAL-016

[CR-ACTIVEPAL-016](../operations/12-paddon.md#cr-activepal-016) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** rezka_master#1 use_active_paddon bilan Roll Complete qiladi.

**Then** Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ACTIVEPAL-017

[CR-ACTIVEPAL-017](../operations/12-paddon.md#cr-activepal-017) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** rezka_master#2 use_active_paddon bilan Roll Complete qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ACTIVEPAL-018

[CR-ACTIVEPAL-018](../operations/12-paddon.md#cr-activepal-018) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Eski oynada yuborilgan aniq output_paddon_code allaqachon muhrlangan yoki qabul qilingan.

**When** aparatchi#1 eski code bilan output yozadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-019

[CR-ACTIVEPAL-019](../operations/12-paddon.md#cr-activepal-019) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Eski oynada yuborilgan aniq output_paddon_code allaqachon muhrlangan yoki qabul qilingan.

**When** aparatchi#1 eski code bilan output yozadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-020

[CR-ACTIVEPAL-020](../operations/12-paddon.md#cr-activepal-020) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. Eski oynada yuborilgan aniq output_paddon_code allaqachon muhrlangan yoki qabul qilingan.

**When** rezka_master#1 eski code bilan output yozadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-021

[CR-ACTIVEPAL-021](../operations/12-paddon.md#cr-activepal-021) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Eski oynada yuborilgan aniq output_paddon_code allaqachon muhrlangan yoki qabul qilingan.

**When** aparatchi#2 eski code bilan output yozadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-ACTIVEPAL-022

[CR-ACTIVEPAL-022](../operations/12-paddon.md#cr-activepal-022) · P0 · NOT_COVERED · admin#1 → admin#2 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 o‘z Cut profilida faol code ni saqlagan. D1 Cut uchun tanlov saqlagan. Ikkinchi profilga ushbu Cut doirasi bor.

**When** admin#2 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa profilga D1 selectioni meros bo‘lmaydi. Har kim o‘z kalitini ko‘radi. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ACTIVEPAL-023

[CR-ACTIVEPAL-023](../operations/12-paddon.md#cr-activepal-023) · P0 · NOT_COVERED · admin#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 o‘z Cut profilida faol code ni saqlagan. D1 Cut uchun tanlov saqlagan. Ikkinchi profilga ushbu Cut doirasi bor.

**When** aparatchi#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa profilga D1 selectioni meros bo‘lmaydi. Har kim o‘z kalitini ko‘radi. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ACTIVEPAL-024

[CR-ACTIVEPAL-024](../operations/12-paddon.md#cr-activepal-024) · P0 · NOT_COVERED · admin#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 o‘z Cut profilida faol code ni saqlagan. D1 Cut uchun tanlov saqlagan. Ikkinchi profilga ushbu Cut doirasi bor.

**When** rezka_master#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa profilga D1 selectioni meros bo‘lmaydi. Har kim o‘z kalitini ko‘radi. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-001

[CR-PALMOVE-001](../operations/12-paddon.md#cr-palmove-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikkalasi ko‘rinadi, biri begona va free_movement o‘chiq.

**When** aparatchi#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Ko‘rinish ruxsati transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALMOVE-002

[CR-PALMOVE-002](../operations/12-paddon.md#cr-palmove-002) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikkalasi ko‘rinadi, biri begona va free_movement o‘chiq.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Ko‘rinish ruxsati transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALMOVE-003

[CR-PALMOVE-003](../operations/12-paddon.md#cr-palmove-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-004

[CR-PALMOVE-004](../operations/12-paddon.md#cr-palmove-004) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-005

[CR-PALMOVE-005](../operations/12-paddon.md#cr-palmove-005) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-006

[CR-PALMOVE-006](../operations/12-paddon.md#cr-palmove-006) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-007

[CR-PALMOVE-007](../operations/12-paddon.md#cr-palmove-007) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-008

[CR-PALMOVE-008](../operations/12-paddon.md#cr-palmove-008) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-009

[CR-PALMOVE-009](../operations/12-paddon.md#cr-palmove-009) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-010

[CR-PALMOVE-010](../operations/12-paddon.md#cr-palmove-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-011

[CR-PALMOVE-011](../operations/12-paddon.md#cr-palmove-011) · P0 · PARTIALLY_COVERED · rezka_master#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-012

[CR-PALMOVE-012](../operations/12-paddon.md#cr-palmove-012) · P0 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-013

[CR-PALMOVE-013](../operations/12-paddon.md#cr-palmove-013) · P0 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-014

[CR-PALMOVE-014](../operations/12-paddon.md#cr-palmove-014) · P0 · PARTIALLY_COVERED · brigader#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-015

[CR-PALMOVE-015](../operations/12-paddon.md#cr-palmove-015) · P0 · PARTIALLY_COVERED · admin#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-016

[CR-PALMOVE-016](../operations/12-paddon.md#cr-palmove-016) · P0 · PARTIALLY_COVERED · admin#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-017

[CR-PALMOVE-017](../operations/12-paddon.md#cr-palmove-017) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-018

[CR-PALMOVE-018](../operations/12-paddon.md#cr-palmove-018) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-019

[CR-PALMOVE-019](../operations/12-paddon.md#cr-palmove-019) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-020

[CR-PALMOVE-020](../operations/12-paddon.md#cr-palmove-020) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-021

[CR-PALMOVE-021](../operations/12-paddon.md#cr-palmove-021) · P0 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-022

[CR-PALMOVE-022](../operations/12-paddon.md#cr-palmove-022) · P0 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-024

[CR-PALMOVE-024](../operations/12-paddon.md#cr-palmove-024) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** aparatchi#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALMOVE-025

[CR-PALMOVE-025](../operations/12-paddon.md#cr-palmove-025) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALMOVE-026

[CR-PALMOVE-026](../operations/12-paddon.md#cr-palmove-026) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALMOVE-027

[CR-PALMOVE-027](../operations/12-paddon.md#cr-palmove-027) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** rezka_master#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALMOVE-028

[CR-PALMOVE-028](../operations/12-paddon.md#cr-palmove-028) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALMOVE-029

[CR-PALMOVE-029](../operations/12-paddon.md#cr-palmove-029) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALMOVE-030

[CR-PALMOVE-030](../operations/12-paddon.md#cr-palmove-030) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. O‘rtadagi xodim ko‘chirdi. Oxirgisi eski ro‘yxatdan qaytarishga urinadi.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi source, bog‘lanish va huquqlar mos bo‘lsagina qaytadi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-031

[CR-PALMOVE-031](../operations/12-paddon.md#cr-palmove-031) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. O‘rtadagi xodim ko‘chirdi. Oxirgisi eski ro‘yxatdan qaytarishga urinadi.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi source, bog‘lanish va huquqlar mos bo‘lsagina qaytadi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALMOVE-032

[CR-PALMOVE-032](../operations/12-paddon.md#cr-palmove-032) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. O‘rtadagi xodim ko‘chirdi. Oxirgisi eski ro‘yxatdan qaytarishga urinadi.

**When** aparatchi#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi source, bog‘lanish va huquqlar mos bo‘lsagina qaytadi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-002

[CR-SEAL-002](../operations/12-paddon.md#cr-seal-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → werka#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** werka#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-003

[CR-SEAL-003](../operations/12-paddon.md#cr-seal-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → qolipchi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** qolipchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-004

[CR-SEAL-004](../operations/12-paddon.md#cr-seal-004) · P0 · PARTIALLY_COVERED · aparatchi#1 → boyoqchi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** boyoqchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** B1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-005

[CR-SEAL-005](../operations/12-paddon.md#cr-seal-005) · P0 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** material_taminotchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-006

[CR-SEAL-006](../operations/12-paddon.md#cr-seal-006) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** admin#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-007

[CR-SEAL-007](../operations/12-paddon.md#cr-seal-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → tayyorlov_masteri#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** tayyorlov_masteri#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-008

[CR-SEAL-008](../operations/12-paddon.md#cr-seal-008) · P0 · PARTIALLY_COVERED · aparatchi#1 → homashyo_rezkachi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** homashyo_rezkachi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-009

[CR-SEAL-009](../operations/12-paddon.md#cr-seal-009) · P0 · NOT_COVERED · aparatchi#1 → tayyorlov_ishchisi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. I uchun umumiy POST ro‘yxatda yo‘q.

**When** tayyorlov_ishchisi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Test nomidagi every authenticated role I ni qamramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-010

[CR-SEAL-010](../operations/12-paddon.md#cr-seal-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** rezka_master#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-011

[CR-SEAL-011](../operations/12-paddon.md#cr-seal-011) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** aparatchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-012

[CR-SEAL-012](../operations/12-paddon.md#cr-seal-012) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** rezka_master#1 QR ni qayta chop qiladi.

**Then** Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-013

[CR-SEAL-013](../operations/12-paddon.md#cr-seal-013) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** rezka_master#2 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-014

[CR-SEAL-014](../operations/12-paddon.md#cr-seal-014) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** aparatchi#1 QR ni qayta chop qiladi.

**Then** Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-015

[CR-SEAL-015](../operations/12-paddon.md#cr-seal-015) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** brigader#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-016

[CR-SEAL-016](../operations/12-paddon.md#cr-seal-016) · P0 · PARTIALLY_COVERED · aparatchi#1 → chiqindi_qabulchi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** chiqindi_qabulchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-017

[CR-SEAL-017](../operations/12-paddon.md#cr-seal-017) · P0 · PARTIALLY_COVERED · aparatchi#1 → metalayzer#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** metalayzer#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-019

[CR-SEAL-019](../operations/12-paddon.md#cr-seal-019) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Mos Cut yo‘q, boshqa tur yoki assignment yo‘q.

**When** aparatchi#2 birinchi chop so‘rovini yuboradi.

**Then** HTTP 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-020

[CR-SEAL-020](../operations/12-paddon.md#cr-seal-020) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** aparatchi#1 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-021

[CR-SEAL-021](../operations/12-paddon.md#cr-seal-021) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** aparatchi#2 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-022

[CR-SEAL-022](../operations/12-paddon.md#cr-seal-022) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** rezka_master#1 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-023

[CR-SEAL-023](../operations/12-paddon.md#cr-seal-023) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** aparatchi#1 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-024

[CR-SEAL-024](../operations/12-paddon.md#cr-seal-024) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** rezka_master#1 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-025

[CR-SEAL-025](../operations/12-paddon.md#cr-seal-025) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** rezka_master#2 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-026

[CR-SEAL-026](../operations/12-paddon.md#cr-seal-026) · P0 · NOT_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** admin#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-027

[CR-SEAL-027](../operations/12-paddon.md#cr-seal-027) · P0 · NOT_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** brigader#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-028

[CR-SEAL-028](../operations/12-paddon.md#cr-seal-028) · P0 · NOT_COVERED · rezka_master#1 → admin#1

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** admin#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-029

[CR-SEAL-029](../operations/12-paddon.md#cr-seal-029) · P0 · NOT_COVERED · rezka_master#1 → brigader#1

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** brigader#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-030

[CR-SEAL-030](../operations/12-paddon.md#cr-seal-030) · P0 · NOT_COVERED · aparatchi#1 → werka#1

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** werka#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-031

[CR-SEAL-031](../operations/12-paddon.md#cr-seal-031) · P0 · NOT_COVERED · rezka_master#1 → werka#1

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** werka#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-032

[CR-SEAL-032](../operations/12-paddon.md#cr-seal-032) · P0 · NOT_COVERED · rezka_master#1 → tayyorlov_ishchisi#1

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R tayyorlagan va yopilgan paddon mavjud.

**When** tayyorlov_ishchisi#1 QR ni qayta chop qiladi.

**Then** I uchun POST chop marshruti ruxsat etilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SEAL-033

[CR-SEAL-033](../operations/12-paddon.md#cr-seal-033) · P0 · NOT_COVERED · rezka_master#1 → homashyo_rezkachi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** homashyo_rezkachi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-034

[CR-SEAL-034](../operations/12-paddon.md#cr-seal-034) · P0 · NOT_COVERED · rezka_master#1 → tayyorlov_masteri#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** tayyorlov_masteri#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-035

[CR-SEAL-035](../operations/12-paddon.md#cr-seal-035) · P0 · NOT_COVERED · rezka_master#1 → qolipchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** qolipchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-036

[CR-SEAL-036](../operations/12-paddon.md#cr-seal-036) · P0 · NOT_COVERED · rezka_master#1 → material_taminotchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** material_taminotchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-037

[CR-SEAL-037](../operations/12-paddon.md#cr-seal-037) · P0 · NOT_COVERED · rezka_master#1 → boyoqchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** boyoqchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** B1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-038

[CR-SEAL-038](../operations/12-paddon.md#cr-seal-038) · P0 · NOT_COVERED · rezka_master#1 → chiqindi_qabulchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** chiqindi_qabulchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SEAL-039

[CR-SEAL-039](../operations/12-paddon.md#cr-seal-039) · P0 · NOT_COVERED · rezka_master#1 → metalayzer#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** metalayzer#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNSEAL-005

[CR-UNSEAL-005](../operations/12-paddon.md#cr-unseal-005) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** admin#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNSEAL-006

[CR-UNSEAL-006](../operations/12-paddon.md#cr-unseal-006) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** brigader#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNSEAL-007

[CR-UNSEAL-007](../operations/12-paddon.md#cr-unseal-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** rezka_master#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNSEAL-008

[CR-UNSEAL-008](../operations/12-paddon.md#cr-unseal-008) · P0 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** admin#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNSEAL-009

[CR-UNSEAL-009](../operations/12-paddon.md#cr-unseal-009) · P0 · PARTIALLY_COVERED · rezka_master#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** brigader#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNSEAL-010

[CR-UNSEAL-010](../operations/12-paddon.md#cr-unseal-010) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** rezka_master#1 muhrni yechadi.

**Then** R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNSEAL-011

[CR-UNSEAL-011](../operations/12-paddon.md#cr-unseal-011) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** rezka_master#2 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNSEAL-012

[CR-UNSEAL-012](../operations/12-paddon.md#cr-unseal-012) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 paddonni muhrlagan. R muhrlagan. Sharing va erkin ko‘chirish, yoki ref teng.

**When** aparatchi#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Taqqoslash locked_by_ref bilan. Role bir xilligi tekshirilmaydi. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNSEAL-013

[CR-UNSEAL-013](../operations/12-paddon.md#cr-unseal-013) · P0 · PARTIALLY_COVERED · werka#1 → aparatchi#1

**Given** werka#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** aparatchi#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNSEAL-014

[CR-UNSEAL-014](../operations/12-paddon.md#cr-unseal-014) · P0 · PARTIALLY_COVERED · werka#1 → rezka_master#1

**Given** werka#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** rezka_master#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNSEAL-015

[CR-UNSEAL-015](../operations/12-paddon.md#cr-unseal-015) · P0 · PARTIALLY_COVERED · werka#1 → admin#1

**Given** werka#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** admin#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNSEAL-016

[CR-UNSEAL-016](../operations/12-paddon.md#cr-unseal-016) · P0 · PARTIALLY_COVERED · werka#1 → brigader#1

**Given** werka#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** brigader#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNSEAL-017

[CR-UNSEAL-017](../operations/12-paddon.md#cr-unseal-017) · P0 · PARTIALLY_COVERED · aparatchi#1 → werka#1 → aparatchi#1

**Given** aparatchi#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** aparatchi#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNSEAL-018

[CR-UNSEAL-018](../operations/12-paddon.md#cr-unseal-018) · P0 · PARTIALLY_COVERED · rezka_master#1 → werka#1 → rezka_master#1

**Given** rezka_master#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** rezka_master#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-002

[CR-PALIN-002](../operations/12-paddon.md#cr-palin-002) · P0 · NOT_COVERED · rezka_master#1 → werka#1 · [Q29](../open-questions/README.md#q29)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Hali muhrlanmagan paddonda hamma partiyalar final va eligible, tarkib tekshiriladi.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q29). Tekshiriladigan kod natijasi — Muhrni tasdiqlash va ombor kirimi alohida. receive tekshiruvida locked_at majburiy shart sifatida topilmadi. Orderlar, apparatlar va paddon qulflanadi. Barcha batch, stock, receipt lines va qabulchi bitta tranzaksiyada. Asl batch QR va worker saqlanadi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALIN-003

[CR-PALIN-003](../operations/12-paddon.md#cr-palin-003) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → werka#1 · [Q29](../open-questions/README.md#q29)

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. Hali muhrlanmagan paddonda hamma partiyalar final va eligible, tarkib tekshiriladi.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q29). Tekshiriladigan kod natijasi — Muhrni tasdiqlash va ombor kirimi alohida. receive tekshiruvida locked_at majburiy shart sifatida topilmadi. Orderlar, apparatlar va paddon qulflanadi. Barcha batch, stock, receipt lines va qabulchi bitta tranzaksiyada. Asl batch QR va worker saqlanadi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALIN-004

[CR-PALIN-004](../operations/12-paddon.md#cr-palin-004) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → werka#1 · [Q29](../open-questions/README.md#q29)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Hali muhrlanmagan paddonda hamma partiyalar final va eligible, tarkib tekshiriladi.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q29). Tekshiriladigan kod natijasi — Muhrni tasdiqlash va ombor kirimi alohida. receive tekshiruvida locked_at majburiy shart sifatida topilmadi. Orderlar, apparatlar va paddon qulflanadi. Barcha batch, stock, receipt lines va qabulchi bitta tranzaksiyada. Asl batch QR va worker saqlanadi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALIN-005

[CR-PALIN-005](../operations/12-paddon.md#cr-palin-005) · P0 · PARTIALLY_COVERED · aparatchi#1 → werka#1

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. W ga ombor biriktirilmagan yoki boshqa warehouse.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Lookup dan oldin 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-006

[CR-PALIN-006](../operations/12-paddon.md#cr-palin-006) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. W endpointini ishlab chiqaruvchi yoki admin chaqiradi.

**When** admin#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Rol to‘g‘ri bo‘lishi shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-007

[CR-PALIN-007](../operations/12-paddon.md#cr-palin-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. W endpointini ishlab chiqaruvchi yoki admin chaqiradi.

**When** aparatchi#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Rol to‘g‘ri bo‘lishi shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-008

[CR-PALIN-008](../operations/12-paddon.md#cr-palin-008) · P0 · PARTIALLY_COVERED · aparatchi#1 → werka#1

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. Snapshot eskirdi, bir batch o‘zgargan yoki yakuniy emas.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Butun to‘plam rad, qisman kirim bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-009

[CR-PALIN-009](../operations/12-paddon.md#cr-palin-009) · P0 · PARTIALLY_COVERED · rezka_master#1 → werka#1

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Snapshot eskirdi, bir batch o‘zgargan yoki yakuniy emas.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Butun to‘plam rad, qisman kirim bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-010

[CR-PALIN-010](../operations/12-paddon.md#cr-palin-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 → werka#1

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. Snapshot eskirdi, bir batch o‘zgargan yoki yakuniy emas.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Butun to‘plam rad, qisman kirim bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-011

[CR-PALIN-011](../operations/12-paddon.md#cr-palin-011) · P0 · PARTIALLY_COVERED · werka#1 → werka#1

**Given** werka#1 tayyorlagan paddon uchun preview olindi. Oldin qabul qilingan.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Ombor va batchlar ayni to‘plam bo‘lsa mavjud receipt, boshqa bo‘lsa AlreadyReceived. Qabulchi qayta yozilmaydi. Ikkinchi zaxira yaratmaydi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALIN-012

[CR-PALIN-012](../operations/12-paddon.md#cr-palin-012) · P0 · PARTIALLY_COVERED · werka#1 → werka#2 · [Q49](../open-questions/README.md#q49)

**Given** werka#1 tayyorlagan paddon uchun preview olindi. Oldin qabul qilingan.

**When** werka#2 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Ombor va batchlar ayni to‘plam bo‘lsa mavjud receipt, boshqa bo‘lsa AlreadyReceived. Qabulchi qayta yozilmaydi. Ikkinchi zaxira yaratmaydi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W2 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALIN-013

[CR-PALIN-013](../operations/12-paddon.md#cr-palin-013) · P0 · PARTIALLY_COVERED · aparatchi#1 → werka#1 → aparatchi#1

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. O‘rtada qabul saqlandi.

**When** aparatchi#1 eskirgan detaildan muhrni ochadi.

**Then** A’zolik va muhr endi o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-014

[CR-PALIN-014](../operations/12-paddon.md#cr-palin-014) · P0 · PARTIALLY_COVERED · rezka_master#1 → werka#1 → rezka_master#1

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. O‘rtada qabul saqlandi.

**When** rezka_master#1 eskirgan detaildan muhrni ochadi.

**Then** A’zolik va muhr endi o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-015

[CR-PALIN-015](../operations/12-paddon.md#cr-palin-015) · P0 · PARTIALLY_COVERED · rezka_master#1 → werka#1 → aparatchi#1

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. O‘rtada qabul saqlandi.

**When** aparatchi#1 eskirgan detaildan muhrni ochadi.

**Then** A’zolik va muhr endi o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-016

[CR-PALIN-016](../operations/12-paddon.md#cr-palin-016) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. Ikkala A ham ishlab chiqaruvchi.

**When** aparatchi#2 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Ombor receive so‘rovi W uchun. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-017

[CR-PALIN-017](../operations/12-paddon.md#cr-palin-017) · P0 · NOT_COVERED · werka#1 → aparatchi#1

**Given** werka#1 tayyorlagan paddon uchun preview olindi. Birinchi kirim bajarilgan.

**When** aparatchi#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** A uchun W receipt endpointi yopiq. Takroriy stock hosil bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-018

[CR-PALIN-018](../operations/12-paddon.md#cr-palin-018) · P0 · NOT_COVERED · rezka_master#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Paddon uchun master tayyorlagan tarkib bor, W tasdig‘i yo‘q.

**When** admin#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Operator yoki admin W sifatida kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-019

[CR-PALIN-019](../operations/12-paddon.md#cr-palin-019) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Paddon uchun master tayyorlagan tarkib bor, W tasdig‘i yo‘q.

**When** rezka_master#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Operator yoki admin W sifatida kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALIN-020

[CR-PALIN-020](../operations/12-paddon.md#cr-palin-020) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Paddon uchun master tayyorlagan tarkib bor, W tasdig‘i yo‘q.

**When** rezka_master#2 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Operator yoki admin W sifatida kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-001

[CR-SINGLEIN-001](../operations/12-paddon.md#cr-singlein-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → werka#1

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. Bitta yaroqli QR, final Waiting, ishlatilmagan va paddonda emas.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** W kirim natijasini qayta o‘qiydi. Snapshot va batch tekshiriladi. Bir stock, bir receipt, ishlab chiqargan operator o‘zgarmaydi. Qayta preview da receipt bor, qabul tugmasi o‘chiq.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SINGLEIN-002

[CR-SINGLEIN-002](../operations/12-paddon.md#cr-singlein-002) · P0 · PARTIALLY_COVERED · rezka_master#1 → werka#1

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. Bitta yaroqli QR, final Waiting, ishlatilmagan va paddonda emas.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** W kirim natijasini qayta o‘qiydi. Snapshot va batch tekshiriladi. Bir stock, bir receipt, ishlab chiqargan operator o‘zgarmaydi. Qayta preview da receipt bor, qabul tugmasi o‘chiq.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SINGLEIN-003

[CR-SINGLEIN-003](../operations/12-paddon.md#cr-singlein-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → werka#1

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. Paddonda, QR ning o‘zi paddon yoki allaqachon olingan.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** Bitta WIP endpointida ikkinchi stock yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-004

[CR-SINGLEIN-004](../operations/12-paddon.md#cr-singlein-004) · P0 · PARTIALLY_COVERED · rezka_master#1 → werka#1

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. Paddonda, QR ning o‘zi paddon yoki allaqachon olingan.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** Bitta WIP endpointida ikkinchi stock yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-005

[CR-SINGLEIN-005](../operations/12-paddon.md#cr-singlein-005) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 → werka#1

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. O‘rtadagi actor skandan so‘ng o‘lchovni tuzatdi.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** Eski token bo‘yicha yozilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-006

[CR-SINGLEIN-006](../operations/12-paddon.md#cr-singlein-006) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 → werka#1

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. O‘rtadagi actor skandan so‘ng o‘lchovni tuzatdi.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** Eski token bo‘yicha yozilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-009

[CR-SINGLEIN-009](../operations/12-paddon.md#cr-singlein-009) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** aparatchi#1 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-010

[CR-SINGLEIN-010](../operations/12-paddon.md#cr-singlein-010) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** aparatchi#2 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-011

[CR-SINGLEIN-011](../operations/12-paddon.md#cr-singlein-011) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** rezka_master#1 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-012

[CR-SINGLEIN-012](../operations/12-paddon.md#cr-singlein-012) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** rezka_master#2 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-013

[CR-SINGLEIN-013](../operations/12-paddon.md#cr-singlein-013) · P0 · NOT_COVERED · werka#1 → aparatchi#1

**Given** werka#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** aparatchi#1 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-SINGLEIN-014

[CR-SINGLEIN-014](../operations/12-paddon.md#cr-singlein-014) · P0 · NOT_COVERED · werka#1 → rezka_master#1

**Given** werka#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** rezka_master#1 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PACK-001

[CR-PACK-001](../operations/12-paddon.md#cr-pack-001) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Tegishli receiptlar, yaroqli tanlov va maqsad.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Prepared yoki batch manbasini qayta sanash talab etiladi. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PACK-003

[CR-PACK-003](../operations/12-paddon.md#cr-pack-003) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. P tayyorlov masterining production/paddon-attach yo‘lini ishlatmoqda.

**When** material_taminotchi#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Prepared faqat T. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PACK-004

[CR-PACK-004](../operations/12-paddon.md#cr-pack-004) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Maqsad paddon birinchi xodimga tegishli. Ikkinchisi shu omborda.

**When** material_taminotchi#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** shared warehouse shaxsiy paddonni ulashmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PACK-005

[CR-PACK-005](../operations/12-paddon.md#cr-pack-005) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1

**Given** material_taminotchi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Maqsad paddon birinchi xodimga tegishli. Ikkinchisi shu omborda.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** shared warehouse shaxsiy paddonni ulashmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PACK-006

[CR-PACK-006](../operations/12-paddon.md#cr-pack-006) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Maqsad paddon birinchi xodimga tegishli. Ikkinchisi shu omborda.

**When** tayyorlov_masteri#2 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** shared warehouse shaxsiy paddonni ulashmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PACK-007

[CR-PACK-007](../operations/12-paddon.md#cr-pack-007) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2

**Given** material_taminotchi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Maqsad paddon birinchi xodimga tegishli. Ikkinchisi shu omborda.

**When** material_taminotchi#2 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** shared warehouse shaxsiy paddonni ulashmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PACK-008

[CR-PACK-008](../operations/12-paddon.md#cr-pack-008) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Inventory ruxsati, mos guruh va ombor.

**When** material_taminotchi#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Bir tanlovda yaroqsiz stock bo‘lsa qisman o‘tkazilmaydi. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PACK-009

[CR-PACK-009](../operations/12-paddon.md#cr-pack-009) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Inventory ruxsati, mos guruh va ombor.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Bir tanlovda yaroqsiz stock bo‘lsa qisman o‘tkazilmaydi. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PACK-010

[CR-PACK-010](../operations/12-paddon.md#cr-pack-010) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_ishchisi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Tayyorlangan rulon master hisobi orqali haqiqiy inventarga kirgan. Oxirgi shaxs faqat ruxsatli o‘z paddonini tanlaydi.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — I login bilan attach bajarilmaydi. P da inventory sharti qo‘shimcha. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PACK-011

[CR-PACK-011](../operations/12-paddon.md#cr-pack-011) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Tayyorlangan rulon master hisobi orqali haqiqiy inventarga kirgan. Oxirgi shaxs faqat ruxsatli o‘z paddonini tanlaydi.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — I login bilan attach bajarilmaydi. P da inventory sharti qo‘shimcha. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PACK-012

[CR-PACK-012](../operations/12-paddon.md#cr-pack-012) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → material_taminotchi#1 · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_ishchisi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Tayyorlangan rulon master hisobi orqali haqiqiy inventarga kirgan. Oxirgi shaxs faqat ruxsatli o‘z paddonini tanlaydi.

**When** material_taminotchi#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — I login bilan attach bajarilmaydi. P da inventory sharti qo‘shimcha. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNPACK-003

[CR-UNPACK-003](../operations/12-paddon.md#cr-unpack-003) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. Bir warehouse yoki oldingi release kodi boshqa shaxsga tegishli.

**When** tayyorlov_masteri#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** scoped_paddon owner_role va owner_ref ni tekshiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNPACK-004

[CR-UNPACK-004](../operations/12-paddon.md#cr-unpack-004) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 ga tegishli fizik birlik paddonda turibdi. Bir warehouse yoki oldingi release kodi boshqa shaxsga tegishli.

**When** material_taminotchi#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** scoped_paddon owner_role va owner_ref ni tekshiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNPACK-005

[CR-UNPACK-005](../operations/12-paddon.md#cr-unpack-005) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. Bir warehouse yoki oldingi release kodi boshqa shaxsga tegishli.

**When** material_taminotchi#2 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** scoped_paddon owner_role va owner_ref ni tekshiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNPACK-006

[CR-UNPACK-006](../operations/12-paddon.md#cr-unpack-006) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 ga tegishli fizik birlik paddonda turibdi. Bir warehouse yoki oldingi release kodi boshqa shaxsga tegishli.

**When** tayyorlov_masteri#2 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** scoped_paddon owner_role va owner_ref ni tekshiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNPACK-007

[CR-UNPACK-007](../operations/12-paddon.md#cr-unpack-007) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 ga tegishli fizik birlik paddonda turibdi. Ochiq qoldiq eskirgan yoki oldingi request_id bilan qiymatlar boshqacha.

**When** tayyorlov_masteri#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Yana chiqim qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNPACK-008

[CR-UNPACK-008](../operations/12-paddon.md#cr-unpack-008) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. Ochiq qoldiq eskirgan yoki oldingi request_id bilan qiymatlar boshqacha.

**When** material_taminotchi#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Yana chiqim qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNPACK-009

[CR-UNPACK-009](../operations/12-paddon.md#cr-unpack-009) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q49](../open-questions/README.md#q49)

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. P qisman chiqarib T omboriga transfer qildi.

**When** tayyorlov_masteri#1 o‘ziga kelgan transferni qabul qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Transfer qabulini foydalanuvchi vakolati va statusi belgilaydi. Receipt transferga bog‘lanadi. P dagi qolgan birlik egasi saqlanadi. Oluvchi transfer holatini tekshiradi. Keyingi chiqim yangi qoldiq bilan ishlaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNPACK-010

[CR-UNPACK-010](../operations/12-paddon.md#cr-unpack-010) · P0 · NOT_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 → material_taminotchi#1 · [Q49](../open-questions/README.md#q49)

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. Birinchi so‘rovdan keyin transfer qabul qilindi, eski expected_open_kg bilan yangi kalit ishlatilmoqda.

**When** material_taminotchi#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Eski qoldiq qiymatida qayta yozish rad etilishi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-UNPACK-011

[CR-UNPACK-011](../operations/12-paddon.md#cr-unpack-011) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1 · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_masteri#1 ga tegishli fizik birlik paddonda turibdi. Birinchi so‘rovdan keyin transfer qabul qilindi, eski expected_open_kg bilan yangi kalit ishlatilmoqda.

**When** tayyorlov_masteri#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Eski qoldiq qiymatida qayta yozish rad etilishi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-006

[CR-PALLET-006](../operations/12-paddon.md#cr-pallet-006) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. R da faol Cut bor.

**When** rezka_master#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Creator filtri A ga xos. R uchun Cut chegarasi saqlanadi. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-007

[CR-PALLET-007](../operations/12-paddon.md#cr-pallet-007) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. R da faol Cut bor.

**When** rezka_master#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Creator filtri A ga xos. R uchun Cut chegarasi saqlanadi. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-008

[CR-PALLET-008](../operations/12-paddon.md#cr-pallet-008) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. R da faol Cut bor.

**When** rezka_master#2 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Creator filtri A ga xos. R uchun Cut chegarasi saqlanadi. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-009

[CR-PALLET-009](../operations/12-paddon.md#cr-pallet-009) · P1 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Boshqa ref yaratgan paddon.

**When** aparatchi#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — A ga ko‘rinishi uchun sharing va Cut doirasi kerak. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-010

[CR-PALLET-010](../operations/12-paddon.md#cr-pallet-010) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Boshqa ref yaratgan paddon.

**When** aparatchi#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — A ga ko‘rinishi uchun sharing va Cut doirasi kerak. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-011

[CR-PALLET-011](../operations/12-paddon.md#cr-pallet-011) · P1 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Boshqa ref yaratgan paddon.

**When** aparatchi#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — A ga ko‘rinishi uchun sharing va Cut doirasi kerak. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-012

[CR-PALLET-012](../operations/12-paddon.md#cr-pallet-012) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-013

[CR-PALLET-013](../operations/12-paddon.md#cr-pallet-013) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-014

[CR-PALLET-014](../operations/12-paddon.md#cr-pallet-014) · P1 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-015

[CR-PALLET-015](../operations/12-paddon.md#cr-pallet-015) · P1 · NOT_COVERED · rezka_master#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-016

[CR-PALLET-016](../operations/12-paddon.md#cr-pallet-016) · P1 · NOT_COVERED · brigader#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-017

[CR-PALLET-017](../operations/12-paddon.md#cr-pallet-017) · P1 · NOT_COVERED · brigader#1 → brigader#2 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#2 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-018

[CR-PALLET-018](../operations/12-paddon.md#cr-pallet-018) · P1 · NOT_COVERED · brigader#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-019

[CR-PALLET-019](../operations/12-paddon.md#cr-pallet-019) · P1 · NOT_COVERED · admin#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-020

[CR-PALLET-020](../operations/12-paddon.md#cr-pallet-020) · P1 · NOT_COVERED · admin#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-021

[CR-PALLET-021](../operations/12-paddon.md#cr-pallet-021) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#2 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D2.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-022

[CR-PALLET-022](../operations/12-paddon.md#cr-pallet-022) · P1 · NOT_COVERED · brigader#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** rezka_master#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-023

[CR-PALLET-023](../operations/12-paddon.md#cr-pallet-023) · P1 · NOT_COVERED · admin#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** rezka_master#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-024

[CR-PALLET-024](../operations/12-paddon.md#cr-pallet-024) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-025

[CR-PALLET-025](../operations/12-paddon.md#cr-pallet-025) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#2 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-026

[CR-PALLET-026](../operations/12-paddon.md#cr-pallet-026) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-027

[CR-PALLET-027](../operations/12-paddon.md#cr-pallet-027) · P1 · PARTIALLY_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-028

[CR-PALLET-028](../operations/12-paddon.md#cr-pallet-028) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-029

[CR-PALLET-029](../operations/12-paddon.md#cr-pallet-029) · P1 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-030

[CR-PALLET-030](../operations/12-paddon.md#cr-pallet-030) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-031

[CR-PALLET-031](../operations/12-paddon.md#cr-pallet-031) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#2 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-032

[CR-PALLET-032](../operations/12-paddon.md#cr-pallet-032) · P1 · PARTIALLY_COVERED · rezka_master#1 → brigader#1

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-033

[CR-PALLET-033](../operations/12-paddon.md#cr-pallet-033) · P1 · PARTIALLY_COVERED · rezka_master#1 → admin#1

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-034

[CR-PALLET-034](../operations/12-paddon.md#cr-pallet-034) · P1 · PARTIALLY_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-035

[CR-PALLET-035](../operations/12-paddon.md#cr-pallet-035) · P1 · PARTIALLY_COVERED · brigader#1 → rezka_master#1

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-036

[CR-PALLET-036](../operations/12-paddon.md#cr-pallet-036) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-037

[CR-PALLET-037](../operations/12-paddon.md#cr-pallet-037) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#2 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-038

[CR-PALLET-038](../operations/12-paddon.md#cr-pallet-038) · P1 · PARTIALLY_COVERED · brigader#1 → admin#1

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-039

[CR-PALLET-039](../operations/12-paddon.md#cr-pallet-039) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-040

[CR-PALLET-040](../operations/12-paddon.md#cr-pallet-040) · P1 · PARTIALLY_COVERED · admin#1 → rezka_master#1

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-041

[CR-PALLET-041](../operations/12-paddon.md#cr-pallet-041) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-042

[CR-PALLET-042](../operations/12-paddon.md#cr-pallet-042) · P1 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-043

[CR-PALLET-043](../operations/12-paddon.md#cr-pallet-043) · P1 · PARTIALLY_COVERED · admin#1 → admin#2

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#2 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALLET-044

[CR-PALLET-044](../operations/12-paddon.md#cr-pallet-044) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Ishlatilmagan, yozish huquqi va to‘g‘ri code.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Server tarix yo‘qligini ham tekshiradi. Faqat ishlatilmagan obyekt o‘chadi. Eski code bo‘yicha yangi a’zolik yo‘q. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-045

[CR-PALLET-045](../operations/12-paddon.md#cr-pallet-045) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Ishlatilmagan, yozish huquqi va to‘g‘ri code.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Server tarix yo‘qligini ham tekshiradi. Faqat ishlatilmagan obyekt o‘chadi. Eski code bo‘yicha yangi a’zolik yo‘q. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-046

[CR-PALLET-046](../operations/12-paddon.md#cr-pallet-046) · P1 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ishlatilmagan, yozish huquqi va to‘g‘ri code.

**When** admin#1 paddonni o‘chiradi.

**Then** Server tarix yo‘qligini ham tekshiradi. Faqat ishlatilmagan obyekt o‘chadi. Eski code bo‘yicha yangi a’zolik yo‘q. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALLET-047

[CR-PALLET-047](../operations/12-paddon.md#cr-pallet-047) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ishlatilmagan, yozish huquqi va to‘g‘ri code.

**When** brigader#1 paddonni o‘chiradi.

**Then** Server tarix yo‘qligini ham tekshiradi. Faqat ishlatilmagan obyekt o‘chadi. Eski code bo‘yicha yangi a’zolik yo‘q. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-003

[CR-PALPOLICY-003](../operations/12-paddon.md#cr-palpolicy-003) · P1 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** admin#2 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-004

[CR-PALPOLICY-004](../operations/12-paddon.md#cr-palpolicy-004) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** brigader#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-005

[CR-PALPOLICY-005](../operations/12-paddon.md#cr-palpolicy-005) · P1 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** admin#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-006

[CR-PALPOLICY-006](../operations/12-paddon.md#cr-palpolicy-006) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** brigader#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-007

[CR-PALPOLICY-007](../operations/12-paddon.md#cr-palpolicy-007) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** brigader#2 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-008

[CR-PALPOLICY-008](../operations/12-paddon.md#cr-palpolicy-008) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q27](../open-questions/README.md#q27)

**Given** rezka_master#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** rezka_master#2 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-009

[CR-PALPOLICY-009](../operations/12-paddon.md#cr-palpolicy-009) · P1 · NOT_COVERED · rezka_master#1 → admin#1 · [Q27](../open-questions/README.md#q27)

**Given** rezka_master#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** admin#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-010

[CR-PALPOLICY-010](../operations/12-paddon.md#cr-palpolicy-010) · P1 · NOT_COVERED · admin#1 → rezka_master#1 · [Q27](../open-questions/README.md#q27)

**Given** admin#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** rezka_master#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-011

[CR-PALPOLICY-011](../operations/12-paddon.md#cr-palpolicy-011) · P1 · NOT_COVERED · rezka_master#1 → brigader#1 · [Q27](../open-questions/README.md#q27)

**Given** rezka_master#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** brigader#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-012

[CR-PALPOLICY-012](../operations/12-paddon.md#cr-palpolicy-012) · P1 · NOT_COVERED · brigader#1 → rezka_master#1 · [Q27](../open-questions/README.md#q27)

**Given** brigader#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** rezka_master#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-013

[CR-PALPOLICY-013](../operations/12-paddon.md#cr-palpolicy-013) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 foydalangan joriy sozlama bor. O‘rtadagi rahbar sharing ni o‘zgartirgan.

**When** aparatchi#2 creator bo‘lmagan holda detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy bayroqlarni yangi so‘rovda o‘qish kerak. A uchun sharing va assignment bo‘lsa ko‘rinadi. Boshqa holatda rad. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-014

[CR-PALPOLICY-014](../operations/12-paddon.md#cr-palpolicy-014) · P1 · PARTIALLY_COVERED · brigader#1 → rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 foydalangan joriy sozlama bor. O‘rtadagi rahbar sharing ni o‘zgartirgan.

**When** aparatchi#1 creator bo‘lmagan holda detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy bayroqlarni yangi so‘rovda o‘qish kerak. A uchun sharing va assignment bo‘lsa ko‘rinadi. Boshqa holatda rad. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALPOLICY-015

[CR-PALPOLICY-015](../operations/12-paddon.md#cr-palpolicy-015) · P1 · PARTIALLY_COVERED · rezka_master#1 → admin#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 foydalangan joriy sozlama bor. O‘rtadagi rahbar sharing ni o‘zgartirgan.

**When** aparatchi#1 creator bo‘lmagan holda detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy bayroqlarni yangi so‘rovda o‘qish kerak. A uchun sharing va assignment bo‘lsa ko‘rinadi. Boshqa holatda rad. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-001

[CR-PALITEM-001](../operations/12-paddon.md#cr-palitem-001) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-002

[CR-PALITEM-002](../operations/12-paddon.md#cr-palitem-002) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-003

[CR-PALITEM-003](../operations/12-paddon.md#cr-palitem-003) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-004

[CR-PALITEM-004](../operations/12-paddon.md#cr-palitem-004) · P1 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-005

[CR-PALITEM-005](../operations/12-paddon.md#cr-palitem-005) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-006

[CR-PALITEM-006](../operations/12-paddon.md#cr-palitem-006) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-007

[CR-PALITEM-007](../operations/12-paddon.md#cr-palitem-007) · P1 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-008

[CR-PALITEM-008](../operations/12-paddon.md#cr-palitem-008) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-009

[CR-PALITEM-009](../operations/12-paddon.md#cr-palitem-009) · P1 · PARTIALLY_COVERED · rezka_master#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-010

[CR-PALITEM-010](../operations/12-paddon.md#cr-palitem-010) · P1 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-011

[CR-PALITEM-011](../operations/12-paddon.md#cr-palitem-011) · P1 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-012

[CR-PALITEM-012](../operations/12-paddon.md#cr-palitem-012) · P1 · PARTIALLY_COVERED · brigader#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-013

[CR-PALITEM-013](../operations/12-paddon.md#cr-palitem-013) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-014

[CR-PALITEM-014](../operations/12-paddon.md#cr-palitem-014) · P1 · PARTIALLY_COVERED · admin#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-015

[CR-PALITEM-015](../operations/12-paddon.md#cr-palitem-015) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-016

[CR-PALITEM-016](../operations/12-paddon.md#cr-palitem-016) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#2 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-017

[CR-PALITEM-017](../operations/12-paddon.md#cr-palitem-017) · P1 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-018

[CR-PALITEM-018](../operations/12-paddon.md#cr-palitem-018) · P1 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-019

[CR-PALITEM-019](../operations/12-paddon.md#cr-palitem-019) · P1 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-020

[CR-PALITEM-020](../operations/12-paddon.md#cr-palitem-020) · P1 · PARTIALLY_COVERED · admin#1 → admin#2 · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-021

[CR-PALITEM-021](../operations/12-paddon.md#cr-palitem-021) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishlab chiqargan WIP bor. Aralash peremotka va odatiy rulon yoki yaroqsiz bitta WIP.

**When** aparatchi#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Qisman saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALITEM-022

[CR-PALITEM-022](../operations/12-paddon.md#cr-palitem-022) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ishlab chiqargan WIP bor. Aralash peremotka va odatiy rulon yoki yaroqsiz bitta WIP.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Qisman saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALITEM-023

[CR-PALITEM-023](../operations/12-paddon.md#cr-palitem-023) · P1 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ishlab chiqargan WIP bor. Aralash peremotka va odatiy rulon yoki yaroqsiz bitta WIP.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Qisman saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALITEM-024

[CR-PALITEM-024](../operations/12-paddon.md#cr-palitem-024) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishlab chiqargan WIP bor. Aralash peremotka va odatiy rulon yoki yaroqsiz bitta WIP.

**When** rezka_master#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Qisman saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALITEM-025

[CR-PALITEM-025](../operations/12-paddon.md#cr-palitem-025) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. O‘rtadagi operator eski a’zolikni olib tashladi.

**When** aparatchi#1 boshqa paddonga qo‘shadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi Cut ham, asl ishlab chiqargan Cut ham actor scope da bo‘lsin. Eski tarix saqlanib faqat bitta joriy bog‘lanish bo‘ladi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-026

[CR-PALITEM-026](../operations/12-paddon.md#cr-palitem-026) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. O‘rtadagi operator eski a’zolikni olib tashladi.

**When** aparatchi#2 boshqa paddonga qo‘shadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi Cut ham, asl ishlab chiqargan Cut ham actor scope da bo‘lsin. Eski tarix saqlanib faqat bitta joriy bog‘lanish bo‘ladi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-027

[CR-PALITEM-027](../operations/12-paddon.md#cr-palitem-027) · P1 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. O‘rtadagi operator eski a’zolikni olib tashladi.

**When** rezka_master#1 boshqa paddonga qo‘shadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi Cut ham, asl ishlab chiqargan Cut ham actor scope da bo‘lsin. Eski tarix saqlanib faqat bitta joriy bog‘lanish bo‘ladi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-028

[CR-PALITEM-028](../operations/12-paddon.md#cr-palitem-028) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishlab chiqargan WIP bor. Amaldagi a’zolikni olib tashlash.

**When** aparatchi#1 elementni yechadi.

**Then** Yopilgan yoki qabul qilingan paddondan olish mumkin emas. Faqat tegishli joriy aloqa yopiladi. Batch tarixi o‘chmaydi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-029

[CR-PALITEM-029](../operations/12-paddon.md#cr-palitem-029) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishlab chiqargan WIP bor. Amaldagi a’zolikni olib tashlash.

**When** rezka_master#1 elementni yechadi.

**Then** Yopilgan yoki qabul qilingan paddondan olish mumkin emas. Faqat tegishli joriy aloqa yopiladi. Batch tarixi o‘chmaydi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-030

[CR-PALITEM-030](../operations/12-paddon.md#cr-palitem-030) · P1 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 ishlab chiqargan WIP bor. Amaldagi a’zolikni olib tashlash.

**When** admin#1 elementni yechadi.

**Then** Yopilgan yoki qabul qilingan paddondan olish mumkin emas. Faqat tegishli joriy aloqa yopiladi. Batch tarixi o‘chmaydi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALITEM-031

[CR-PALITEM-031](../operations/12-paddon.md#cr-palitem-031) · P1 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 ishlab chiqargan WIP bor. Amaldagi a’zolikni olib tashlash.

**When** brigader#1 elementni yechadi.

**Then** Yopilgan yoki qabul qilingan paddondan olish mumkin emas. Faqat tegishli joriy aloqa yopiladi. Batch tarixi o‘chmaydi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALNEXT-003

[CR-PALNEXT-003](../operations/12-paddon.md#cr-palnext-003) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q28](../open-questions/README.md#q28)

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** aparatchi#2 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALNEXT-004

[CR-PALNEXT-004](../operations/12-paddon.md#cr-palnext-004) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q28](../open-questions/README.md#q28)

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** rezka_master#1 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALNEXT-005

[CR-PALNEXT-005](../operations/12-paddon.md#cr-palnext-005) · P1 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q28](../open-questions/README.md#q28)

**Given** rezka_master#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** aparatchi#1 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALNEXT-006

[CR-PALNEXT-006](../operations/12-paddon.md#cr-palnext-006) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q28](../open-questions/README.md#q28)

**Given** rezka_master#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** rezka_master#1 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALNEXT-007

[CR-PALNEXT-007](../operations/12-paddon.md#cr-palnext-007) · P1 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q28](../open-questions/README.md#q28)

**Given** rezka_master#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** rezka_master#2 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALNEXT-008

[CR-PALNEXT-008](../operations/12-paddon.md#cr-palnext-008) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 → aparatchi#1

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. O‘rtadagi shaxs muhrni ochib bo‘ldi.

**When** aparatchi#1 next ni chaqiradi.

**Then** Eski successorni qaytarmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALNEXT-009

[CR-PALNEXT-009](../operations/12-paddon.md#cr-palnext-009) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. O‘rtadagi shaxs muhrni ochib bo‘ldi.

**When** aparatchi#2 next ni chaqiradi.

**Then** Eski successorni qaytarmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-PALKG-001

[CR-PALKG-001](../operations/12-paddon.md#cr-palkg-001) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** aparatchi#1 jami vaznni o‘qiydi.

**Then** Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-002

[CR-PALKG-002](../operations/12-paddon.md#cr-palkg-002) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** aparatchi#2 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-003

[CR-PALKG-003](../operations/12-paddon.md#cr-palkg-003) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** rezka_master#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-004

[CR-PALKG-004](../operations/12-paddon.md#cr-palkg-004) · P1 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** aparatchi#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-005

[CR-PALKG-005](../operations/12-paddon.md#cr-palkg-005) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** rezka_master#1 jami vaznni o‘qiydi.

**Then** Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-006

[CR-PALKG-006](../operations/12-paddon.md#cr-palkg-006) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** rezka_master#2 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-007

[CR-PALKG-007](../operations/12-paddon.md#cr-palkg-007) · P1 · PARTIALLY_COVERED · aparatchi#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** admin#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-008

[CR-PALKG-008](../operations/12-paddon.md#cr-palkg-008) · P1 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** brigader#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-009

[CR-PALKG-009](../operations/12-paddon.md#cr-palkg-009) · P1 · PARTIALLY_COVERED · rezka_master#1 → admin#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** admin#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-010

[CR-PALKG-010](../operations/12-paddon.md#cr-palkg-010) · P1 · PARTIALLY_COVERED · rezka_master#1 → brigader#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** brigader#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-011

[CR-PALKG-011](../operations/12-paddon.md#cr-palkg-011) · P1 · PARTIALLY_COVERED · aparatchi#1 → werka#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-012

[CR-PALKG-012](../operations/12-paddon.md#cr-palkg-012) · P1 · PARTIALLY_COVERED · rezka_master#1 → werka#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-013

[CR-PALKG-013](../operations/12-paddon.md#cr-palkg-013) · P1 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 → werka#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ikkinchi profil ruxsatli kg correction qildi.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-014

[CR-PALKG-014](../operations/12-paddon.md#cr-palkg-014) · P1 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2 → werka#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ikkinchi profil ruxsatli kg correction qildi.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-015

[CR-PALKG-015](../operations/12-paddon.md#cr-palkg-015) · P1 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1 → werka#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ikkinchi profil ruxsatli kg correction qildi.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-016

[CR-PALKG-016](../operations/12-paddon.md#cr-palkg-016) · P1 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1 → werka#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ikkinchi profil ruxsatli kg correction qildi.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-017

[CR-PALKG-017](../operations/12-paddon.md#cr-palkg-017) · P1 · PARTIALLY_COVERED · aparatchi#1 → werka#1 → aparatchi#1 · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. W qabul qilib bo‘ldi.

**When** aparatchi#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Qabuldagi vazn keyingi hisoblash tarixidan mustaqil saqlanishi kerak. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PALKG-018

[CR-PALKG-018](../operations/12-paddon.md#cr-palkg-018) · P1 · PARTIALLY_COVERED · rezka_master#1 → werka#1 → rezka_master#1 · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. W qabul qilib bo‘ldi.

**When** rezka_master#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Qabuldagi vazn keyingi hisoblash tarixidan mustaqil saqlanishi kerak. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-RAWPAL-004

[CR-RAWPAL-004](../operations/12-paddon.md#cr-rawpal-004) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. Tarkib bor.

**When** material_taminotchi#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Oila va item group, legacy tarozi materiali uchun T eksklyuzivligi, warehouse tekshiruvi. role, ref, request_id bo‘yicha mos retry bir natijaga keladi. Har bir tarkib uchun stock, T da tayyorlov kirimi ham saqlanadi. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-RAWPAL-005

[CR-RAWPAL-005](../operations/12-paddon.md#cr-rawpal-005) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Tarkib bor.

**When** tayyorlov_masteri#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Oila va item group, legacy tarozi materiali uchun T eksklyuzivligi, warehouse tekshiruvi. role, ref, request_id bo‘yicha mos retry bir natijaga keladi. Har bir tarkib uchun stock, T da tayyorlov kirimi ham saqlanadi. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-RAWPAL-008

[CR-RAWPAL-008](../operations/12-paddon.md#cr-rawpal-008) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Hatto bir warehouse va request_id bo‘lsa ham ref boshqa.

**When** tayyorlov_masteri#2 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa egada alohida kirim bo‘lishi mumkin. Oldingi qoldiq ko‘chmaydi. role, ref, request_id bo‘yicha mos retry bir natijaga keladi. Har bir tarkib uchun stock, T da tayyorlov kirimi ham saqlanadi. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-RAWPAL-009

[CR-RAWPAL-009](../operations/12-paddon.md#cr-rawpal-009) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q49](../open-questions/README.md#q49)

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. Hatto bir warehouse va request_id bo‘lsa ham ref boshqa.

**When** material_taminotchi#2 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa egada alohida kirim bo‘lishi mumkin. Oldingi qoldiq ko‘chmaydi. role, ref, request_id bo‘yicha mos retry bir natijaga keladi. Har bir tarkib uchun stock, T da tayyorlov kirimi ham saqlanadi. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-RAWPAL-010

[CR-RAWPAL-010](../operations/12-paddon.md#cr-rawpal-010) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Xomashyo paddoniga bevosita kirim.

**When** tayyorlov_ishchisi#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Yordamchi, iste’molchi yoki admin ushbu endpoint egasi bo‘la olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-RAWPAL-011

[CR-RAWPAL-011](../operations/12-paddon.md#cr-rawpal-011) · P1 · NOT_COVERED · material_taminotchi#1 → homashyo_rezkachi#1

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. Xomashyo paddoniga bevosita kirim.

**When** homashyo_rezkachi#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Yordamchi, iste’molchi yoki admin ushbu endpoint egasi bo‘la olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-RAWPAL-012

[CR-RAWPAL-012](../operations/12-paddon.md#cr-rawpal-012) · P1 · NOT_COVERED · material_taminotchi#1 → aparatchi#1

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. Xomashyo paddoniga bevosita kirim.

**When** aparatchi#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Yordamchi, iste’molchi yoki admin ushbu endpoint egasi bo‘la olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-RAWPAL-013

[CR-RAWPAL-013](../operations/12-paddon.md#cr-rawpal-013) · P1 · NOT_COVERED · tayyorlov_masteri#1 → admin#1

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Xomashyo paddoniga bevosita kirim.

**When** admin#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Yordamchi, iste’molchi yoki admin ushbu endpoint egasi bo‘la olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-RAWLABEL-004

[CR-RAWLABEL-004](../operations/12-paddon.md#cr-rawlabel-004) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 ning issue qilingan birligi yorliq kutmoqda. Yot owner yoki ombor.

**When** material_taminotchi#1 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Egalik qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-RAWLABEL-005

[CR-RAWLABEL-005](../operations/12-paddon.md#cr-rawlabel-005) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 ning issue qilingan birligi yorliq kutmoqda. Yot owner yoki ombor.

**When** tayyorlov_masteri#2 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Egalik qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-RAWLABEL-006

[CR-RAWLABEL-006](../operations/12-paddon.md#cr-rawlabel-006) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2

**Given** material_taminotchi#1 ning issue qilingan birligi yorliq kutmoqda. Yot owner yoki ombor.

**When** material_taminotchi#2 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Egalik qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

### CR-RAWLABEL-007

[CR-RAWLABEL-007](../operations/12-paddon.md#cr-rawlabel-007) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 ning issue qilingan birligi yorliq kutmoqda. O‘z issue, amaldagi ruxsat va tasdiq.

**When** tayyorlov_masteri#1 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Split bo‘yicha berilgan issue alohida endpoint talab qiladi. issue_id va barcode bo‘yicha qulf. Faqat dolzarb urinish printed=true. Stockga yangi kirim yo‘q. Tarixdan chop holati qayta o‘qiladi. Qurilma qog‘ozi mustaqil tekshiruv.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**Qayta o‘qish** · paddon va tarkib, QR, creator, seal, kg, receipt va custody. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.
