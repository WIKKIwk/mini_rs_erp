# Tayyorlov va bichim bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-TEAM-004

[CR-TEAM-004](../operations/05-tayyorlov-va-bichim.md#cr-team-004) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → brigader#1

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** brigader#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-005

[CR-TEAM-005](../operations/05-tayyorlov-va-bichim.md#cr-team-005) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_masteri#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-006

[CR-TEAM-006](../operations/05-tayyorlov-va-bichim.md#cr-team-006) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_masteri#2 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-007

[CR-TEAM-007](../operations/05-tayyorlov-va-bichim.md#cr-team-007) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_ishchisi#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-008

[CR-TEAM-008](../operations/05-tayyorlov-va-bichim.md#cr-team-008) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_ishchisi#2 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-009

[CR-TEAM-009](../operations/05-tayyorlov-va-bichim.md#cr-team-009) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Admin jamoalar endpointi, master almashmoqda.

**When** tayyorlov_masteri#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Faqat D. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-010

[CR-TEAM-010](../operations/05-tayyorlov-va-bichim.md#cr-team-010) · P0 · NOT_COVERED · admin#1 → admin#1 · [Q42](../open-questions/README.md#q42)

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Jamoa va daraja bir xil.

**When** admin#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Idempotent javob. A’zolik soni o‘zgarmaydi. Yangilangan jamoa va amaldagi a’zolik qayta o‘qiladi. Eski ish tarixi va egasi saqlanadi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-011

[CR-TEAM-011](../operations/05-tayyorlov-va-bichim.md#cr-team-011) · P0 · NOT_COVERED · admin#1 → admin#2 · [Q42](../open-questions/README.md#q42)

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Jamoa va daraja bir xil.

**When** admin#2 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Idempotent javob. A’zolik soni o‘zgarmaydi. Yangilangan jamoa va amaldagi a’zolik qayta o‘qiladi. Eski ish tarixi va egasi saqlanadi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-012

[CR-TEAM-012](../operations/05-tayyorlov-va-bichim.md#cr-team-012) · P0 · PARTIALLY_COVERED · admin#1 → admin#2

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Boshqa jamoa yoki master, expected qiymat eskirgan.

**When** admin#2 ishchi yoki master bog‘lanishini yangilaydi.

**Then** 409. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-013

[CR-TEAM-013](../operations/05-tayyorlov-va-bichim.md#cr-team-013) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → admin#1

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I da boshlangan yoki paused bichim bor. Boshqa jamoaga o‘tkazish.

**When** admin#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Roll_detached ham paused holatini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-014

[CR-TEAM-014](../operations/05-tayyorlov-va-bichim.md#cr-team-014) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → admin#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I ning ochiq bichimi yo‘q. D jamoani o‘zgartirdi.

**When** tayyorlov_ishchisi#1 yangi jamoada ish ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Yangi a’zolikda apparatus meros bo‘lmaydi. Yangi master apparatni sozlashi kerak. Eski jamoa navbati ko‘rinmasin. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TEAM-015

[CR-TEAM-015](../operations/05-tayyorlov-va-bichim.md#cr-team-015) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I hali paused, T o‘z ishchisini katta yoki kichik kesimga o‘tkazmoqchi.

**When** tayyorlov_masteri#1 ishchi yoki master bog‘lanishini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Avval bichim yakunlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-TEAM-016

[CR-TEAM-016](../operations/05-tayyorlov-va-bichim.md#cr-team-016) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I da ochiq bichim yo‘q. T worker_required ni yoqqan.

**When** T apparatni almashtiradi va I yangi apparatni o‘qiydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Sozlangan kesim va faol a’zolik shart. Yangilangan jamoa va amaldagi a’zolik qayta o‘qiladi. Eski ish tarixi va egasi saqlanadi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TEAM-017

[CR-TEAM-017](../operations/05-tayyorlov-va-bichim.md#cr-team-017) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. I da ochiq bichim yo‘q. T worker_required ni yoqqan.

**When** T apparatni almashtiradi va I yangi apparatni o‘qiydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Sozlangan kesim va faol a’zolik shart. Yangilangan jamoa va amaldagi a’zolik qayta o‘qiladi. Eski ish tarixi va egasi saqlanadi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TEAM-018

[CR-TEAM-018](../operations/05-tayyorlov-va-bichim.md#cr-team-018) · P0 · NOT_COVERED · admin#1 → tayyorlov_masteri#1 · [Q42](../open-questions/README.md#q42)

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Yangi jamoa a’zoligi bor. Uskuna yangi jamoada alohida belgilanadi.

**When** tayyorlov_masteri#1 o‘z profilida tayyorlov ro‘yxatini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoani ko‘rish admin sifatida qayta tayinlash vakolati bermaydi. T amaldagi ishchilarni, I faqat o‘z ish kontekstini oladi. A’zolik tugagan bo‘lsa avvalgi apparatga huquq berilmaydi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TEAM-019

[CR-TEAM-019](../operations/05-tayyorlov-va-bichim.md#cr-team-019) · P0 · NOT_COVERED · admin#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** admin#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Yangi jamoa a’zoligi bor. Uskuna yangi jamoada alohida belgilanadi.

**When** tayyorlov_ishchisi#1 o‘z profilida tayyorlov ro‘yxatini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoani ko‘rish admin sifatida qayta tayinlash vakolati bermaydi. T amaldagi ishchilarni, I faqat o‘z ish kontekstini oladi. A’zolik tugagan bo‘lsa avvalgi apparatga huquq berilmaydi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TEAM-020

[CR-TEAM-020](../operations/05-tayyorlov-va-bichim.md#cr-team-020) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 bilan bog‘liq jamoa va ishchining amaldagi a’zoligi ma’lum. Yangi jamoa a’zoligi bor. Uskuna yangi jamoada alohida belgilanadi.

**When** tayyorlov_ishchisi#1 o‘z profilida tayyorlov ro‘yxatini yangilaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoani ko‘rish admin sifatida qayta tayinlash vakolati bermaydi. T amaldagi ishchilarni, I faqat o‘z ish kontekstini oladi. A’zolik tugagan bo‘lsa avvalgi apparatga huquq berilmaydi. I apparatini va T ishchilar ro‘yxatini yangidan o‘qish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-CUTSTART-007

[CR-CUTSTART-007](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-007) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** tayyorlov_masteri#1 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTSTART-008

[CR-CUTSTART-008](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-008) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** tayyorlov_masteri#2 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTSTART-009

[CR-CUTSTART-009](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-009) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1

**Given** tayyorlov_ishchisi#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** tayyorlov_masteri#1 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTSTART-010

[CR-CUTSTART-010](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-010) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** aparatchi#1 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTSTART-011

[CR-CUTSTART-011](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-011) · P0 · NOT_COVERED · tayyorlov_masteri#1 → homashyo_rezkachi#1

**Given** tayyorlov_masteri#1 ishtirokidagi jamoa navbatida formula biriktirilgan pending ish bor. I logini yo‘q.

**When** homashyo_rezkachi#1 Start yuboradi.

**Then** Boshqa production roli I o‘rnini egallamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** claimdan oldingi job.worker_id · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-001

[CR-CUTPAUSE-001](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-001) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Paused, bosh vazifa va retsept mavjud.

**When** tayyorlov_ishchisi#1 paused ish uchun Resume yuboradi.

**Then** in_progress. Avvalgi worker_id o‘zgarmaydi. Yangi revision va event, oldingi rulonlar saqlanadi. I qayta pauza yoki ajratish qiladi. T monitoringda ko‘radi.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-002

[CR-CUTPAUSE-002](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-002) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2 · [Q15](../open-questions/README.md#q15)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Bitta jamoa, smena o‘zgargan, paused, rulon yechilgan.

**When** tayyorlov_ishchisi#2 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q15). Tekshiriladigan kod natijasi — Worker_id almashish yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-003

[CR-CUTPAUSE-003](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-003) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#2 · [Q15](../open-questions/README.md#q15)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Bitta jamoa, smena o‘zgargan, paused, rulon yechilgan.

**When** tayyorlov_ishchisi#2 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q15). Tekshiriladigan kod natijasi — Worker_id almashish yo‘li yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-004

[CR-CUTPAUSE-004](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-004) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. I1 pauzada qolgan, rulon yechilmagan.

**When** tayyorlov_ishchisi#2 paused ish uchun Resume yuboradi.

**Then** Hatto bir jamoada ham owner tengligi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-005

[CR-CUTPAUSE-005](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-005) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Ijrochi tayyorlov ishchisi emas.

**When** tayyorlov_masteri#1 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-006

[CR-CUTPAUSE-006](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-006) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → aparatchi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Ijrochi tayyorlov ishchisi emas.

**When** aparatchi#1 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-007

[CR-CUTPAUSE-007](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-007) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → rezka_master#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Ijrochi tayyorlov ishchisi emas.

**When** rezka_master#1 paused ish uchun Resume yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-008

[CR-CUTPAUSE-008](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-008) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Eski job, retsept yo‘q.

**When** tayyorlov_ishchisi#1 paused ish uchun Resume yuboradi.

**Then** Formulasiz ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-010

[CR-CUTPAUSE-010](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-010) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Ijobiy metr, rolls bo‘sh, running yoki paused.

**When** tayyorlov_ishchisi#1 Remainder yuboradi.

**Then** Astatka tarixi qo‘shiladi. Job holati o‘zgarmaydi, rulon kirimi yo‘q. I qayta pauza yoki ajratish qiladi. T monitoringda ko‘radi.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-011

[CR-CUTPAUSE-011](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-011) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. in_progress.

**When** tayyorlov_ishchisi#2 Pause yoki astatka yozishga urinadi.

**Then** Begona worker. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPAUSE-012

[CR-CUTPAUSE-012](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-012) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 olgan job va uning yozilgan worker_id si bor. Remainder 0 yoki rolls yuborilgan.

**When** tayyorlov_ishchisi#1 Remainder yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Validatsiya. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTCTRL-004

[CR-CUTCTRL-004](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-004) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. Pending va active.

**When** tayyorlov_masteri#1 Cancel yoki CloseEarly ni alohida nusxada yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Cancel faqat pending uchun. CloseEarly pending ishga yo‘q. Cancel → cancelled va event. Noqonuniy erta yopish holatni o‘zgartirmaydi. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-CUTCTRL-007

[CR-CUTCTRL-007](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-007) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. T1 muzlatdi, I2 o‘sha jamoada.

**When** tayyorlov_ishchisi#2 DetachRoll qiladi.

**Then** Faqat egasi rulonni yechadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTCTRL-008

[CR-CUTCTRL-008](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-008) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. So‘rov freeze_requested yoki early_close_requested.

**When** tayyorlov_ishchisi#1 Resume yoki Complete qiladi.

**Then** DetachRoll dan boshqa harakat o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTCTRL-010

[CR-CUTCTRL-010](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-010) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. Band retseptli ishda T1 sabab bilan CloseEarly berdi.

**When** tayyorlov_ishchisi#1 so‘rovga DetachRoll bilan javob beradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — I1 yechmaguncha so‘rov ochiq. Kirim tasdiqlansa early_closed, completed va eventlar birga saqlanadi. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-CUTCTRL-011

[CR-CUTCTRL-011](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-011) · P0 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2 · [Q14](../open-questions/README.md#q14)

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. D master almashtirdi. Oldingi frozen job, yangi master jamoada.

**When** tayyorlov_masteri#2 Unfreeze qiladi.

**Then** Biznes qarori ochiq (Q14). Tekshiriladigan kod natijasi — Qulf team bilan tekshiriladi. active, eski master tarixi qoladi, yangi master_control T2 bilan. Band holatda I DetachRoll qiladi, frozen dan T Unfreeze beradi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTCTRL-012

[CR-CUTCTRL-012](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-012) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 jamoasidagi bichim va joriy revision mavjud. T1 ning ishlayotgan jamoasiga T2 mas’ul emas. Revision to‘g‘ri.

**When** tayyorlov_masteri#2 Freeze yuboradi.

**Then** Boshqa master bir xil rol bilan bu jamoaning ishini muzlata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTCTRL-013

[CR-CUTCTRL-013](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-013) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. Ishchi boshlangan jobga ega.

**When** tayyorlov_ishchisi#1 Freeze yuboradi.

**Then** DetachRoll bilan master Freeze alohida. I boshqaruvchi sifatida muzlata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTCTRL-014

[CR-CUTCTRL-014](../operations/05-tayyorlov-va-bichim.md#cr-cutctrl-014) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 jamoasidagi bichim va joriy revision mavjud. Ishchi boshlangan jobga ega.

**When** tayyorlov_ishchisi#2 Freeze yuboradi.

**Then** DetachRoll bilan master Freeze alohida. I boshqaruvchi sifatida muzlata olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTROLL-008

[CR-CUTROLL-008](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-008) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Boshqa profil egasi nomidan yopmoqda.

**When** tayyorlov_ishchisi#2 Complete yuboradi.

**Then** Role yoki worker_id to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTROLL-009

[CR-CUTROLL-009](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-009) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Boshqa profil egasi nomidan yopmoqda.

**When** tayyorlov_masteri#1 Complete yuboradi.

**Then** Role yoki worker_id to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTROLL-011

[CR-CUTROLL-011](../operations/05-tayyorlov-va-bichim.md#cr-cutroll-011) · P0 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 ishlagan job, actual kg, metr va en, retsept hamda tanlangan ombor ma’lum. Ayni request_id, boshqa payload.

**When** tayyorlov_ishchisi#1 DetachRoll yuboradi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Konflikt. Avvalgi receipt yagona. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id I1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-WORKER-001

[CR-WORKER-001](../operations/05-tayyorlov-va-bichim.md#cr-worker-001) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. Joriy va birinchi master bir xil, xodim faol, tayyorlov ishchisi.

**When** tayyorlov_masteri#1 login ma’lumotini so‘raydi.

**Then** Joriy login ko‘rinadi. Loginni o‘qish vazifani qayta biriktirmaydi. I o‘z profili bilan apparat yo‘lini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-WORKER-004

[CR-WORKER-004](../operations/05-tayyorlov-va-bichim.md#cr-worker-004) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. T ning login boshqarish endpointi, I ning o‘z autentifikatsiyasi alohida.

**When** tayyorlov_ishchisi#1 login ma’lumotini so‘raydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-WORKER-005

[CR-WORKER-005](../operations/05-tayyorlov-va-bichim.md#cr-worker-005) · P1 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. T ning login boshqarish endpointi, I ning o‘z autentifikatsiyasi alohida.

**When** admin#1 login ma’lumotini so‘raydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-WORKER-006

[CR-WORKER-006](../operations/05-tayyorlov-va-bichim.md#cr-worker-006) · P1 · NOT_COVERED · tayyorlov_masteri#1 → brigader#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 yaratgan ishchi profili va birinchi a’zolik mavjud. T ning login boshqarish endpointi, I ning o‘z autentifikatsiyasi alohida.

**When** brigader#1 login ma’lumotini so‘raydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPLAN-005

[CR-CUTPLAN-005](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-005) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. Begona jamoa id bo‘yicha tahrir.

**When** tayyorlov_masteri#2 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Team scope. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPLAN-006

[CR-CUTPLAN-006](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-006) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1

**Given** tayyorlov_ishchisi#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. I allaqachon olgan.

**When** tayyorlov_masteri#1 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Pending tahriri yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPLAN-007

[CR-CUTPLAN-007](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-007) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. Pending va amaldagi revision.

**When** tayyorlov_masteri#1 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Reja tarixi bilan yangilanadi. Bichim rejasi va retsept nusxasi saqlanadi. Ishga olinmagan vazifani I navbatdan oladi. Navbat, revision va formula tarkibini I sifatida qayta ochish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPLAN-008

[CR-CUTPLAN-008](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-008) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. Ishchi reja qatorini ko‘ra oladi.

**When** tayyorlov_ishchisi#1 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Master plan tahririni I bajarolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTPLAN-009

[CR-CUTPLAN-009](../operations/05-tayyorlov-va-bichim.md#cr-cutplan-009) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 jamoasida tanlangan order, kadr, en, variant va shnek tarkibi mavjud. Ishchi reja qatorini ko‘ra oladi.

**When** tayyorlov_ishchisi#2 reja yuboradi yoki pending rejani tahrirlaydi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Master plan tahririni I bajarolmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTQUEUE-002

[CR-CUTQUEUE-002](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-002) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 qatnashgan navbatda ikkita bichim bor. Eskirgan versiya va boshqa tartib.

**When** tayyorlov_masteri#1 sequence_version bilan ishni yuqoriga olib chiqadi.

**Then** Versiya konflikti. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTQUEUE-003

[CR-CUTQUEUE-003](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-003) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 qatnashgan navbatda ikkita bichim bor. Begona jamoa.

**When** tayyorlov_masteri#2 sequence_version bilan ishni yuqoriga olib chiqadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTQUEUE-005

[CR-CUTQUEUE-005](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-005) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#2

**Given** tayyorlov_ishchisi#1 qatnashgan navbatda ikkita bichim bor. I1 pauza qilgan va rulon joyida. T1 navbatni o‘zgartirdi.

**When** tayyorlov_ishchisi#2 yuqoriga ko‘chirilgan boshqa ishga Start qiladi.

**Then** Band apparat sabab boshqa ishga 409. Navbatning tasdiqlangan o‘zgarishi saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTQUEUE-006

[CR-CUTQUEUE-006](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-006) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_ishchisi#1 qatnashgan navbatda ikkita bichim bor. I1 pauza qilgan va rulon joyida. T1 navbatni o‘zgartirdi.

**When** tayyorlov_ishchisi#1 yuqoriga ko‘chirilgan boshqa ishga Start qiladi.

**Then** Band apparat sabab boshqa ishga 409. Navbatning tasdiqlangan o‘zgarishi saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTQUEUE-007

[CR-CUTQUEUE-007](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-007) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 qatnashgan navbatda ikkita bichim bor. I ishchi navbatini ko‘radi.

**When** tayyorlov_ishchisi#1 sequence_version bilan ishni yuqoriga olib chiqadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoa rejasining ketma-ketligini master yozadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTQUEUE-008

[CR-CUTQUEUE-008](../operations/05-tayyorlov-va-bichim.md#cr-cutqueue-008) · P1 · NOT_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 qatnashgan navbatda ikkita bichim bor. I ishchi navbatini ko‘radi.

**When** tayyorlov_ishchisi#2 sequence_version bilan ishni yuqoriga olib chiqadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — Jamoa rejasining ketma-ketligini master yozadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTLOG-002

[CR-CUTLOG-002](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-002) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 ning bichim yozuvlari bor. I2 o‘z kunligini o‘qiydi.

**When** tayyorlov_ishchisi#2 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — I1 shaxsiy natijasi I2 ga yozilmaydi. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** I2 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTLOG-003

[CR-CUTLOG-003](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-003) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 ning bichim yozuvlari bor. Jamoa umumiy, completed yoki history kesimi tanlandi.

**When** tayyorlov_masteri#1 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — T completed va I team history turli proyeksiya. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** T1 · **Avval** job.worker_id I1 · **Keyin** shart bajarilsa job.worker_id I1.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-CUTLOG-004

[CR-CUTLOG-004](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-004) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_masteri#1 ning bichim yozuvlari bor. Jamoa umumiy, completed yoki history kesimi tanlandi.

**When** tayyorlov_ishchisi#1 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — T completed va I team history turli proyeksiya. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** I1 · **Avval** job.worker_id T1 · **Keyin** shart bajarilsa job.worker_id T1.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-CUTLOG-005

[CR-CUTLOG-005](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-005) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#2 · [Q42](../open-questions/README.md#q42)

**Given** tayyorlov_ishchisi#1 ning bichim yozuvlari bor. T2 boshqa jamoada.

**When** tayyorlov_masteri#2 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q42). Tekshiriladigan kod natijasi — O‘z completed ro‘yxati ochiladi. I1 yozuvi ko‘rinmaydi. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** T2 · **Avval** job.worker_id I1 · **Keyin** job.worker_id I1.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event.

### CR-CUTLOG-006

[CR-CUTLOG-006](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-006) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1 · [Q14](../open-questions/README.md#q14)

**Given** tayyorlov_masteri#1 ning bichim yozuvlari bor. Tayyorlov sexidagi tarix bir masterdan so‘ng qayta ochilgan.

**When** tayyorlov_masteri#1 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q14). Tekshiriladigan kod natijasi — Hozirgi mas’ul, jamoa va qaysi tarix endpointi tanlangani muhim. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** T1 · **Avval** job.worker_id T1 · **Keyin** shart bajarilsa job.worker_id T1.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-CUTLOG-007

[CR-CUTLOG-007](../operations/05-tayyorlov-va-bichim.md#cr-cutlog-007) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q14](../open-questions/README.md#q14)

**Given** tayyorlov_masteri#1 ning bichim yozuvlari bor. Tayyorlov sexidagi tarix bir masterdan so‘ng qayta ochilgan.

**When** tayyorlov_masteri#2 kunlik yoki jamoa tarixini ochadi.

**Then** Biznes qarori ochiq (Q14). Tekshiriladigan kod natijasi — Hozirgi mas’ul, jamoa va qaysi tarix endpointi tanlangani muhim. Ruxsatli kesim ko‘rinadi. Miqdorlar mutatsiyasiz. Label huquqini yana alohida tekshirish.

**Amal ijrochisi** T2 · **Avval** job.worker_id T1 · **Keyin** shart bajarilsa job.worker_id T1.

**Qayta o‘qish** · team_id, master_ref, worker_id, apparatus, job revision, chiqish va event. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.
