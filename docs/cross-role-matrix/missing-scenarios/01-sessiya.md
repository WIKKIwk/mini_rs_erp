# Sessiya bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-START-001

[CR-START-001](../operations/01-sessiya.md#cr-start-001) · P0 · NOT_COVERED · admin#1 → aparatchi#1 · [Q38](../open-questions/README.md#q38)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Amaldagi biriktirish, tartib, preflight, material va qolip tekshiruvlari o‘tgan. R uchun Rezka.

**When** aparatchi#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Xarita muallifi sessiya egasiga aylanmaydi. Navbat in_progress, yangi sessiya egasi aparatchi#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** sessiya A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-002

[CR-START-002](../operations/01-sessiya.md#cr-start-002) · P0 · NOT_COVERED · admin#1 → rezka_master#1 · [Q38](../open-questions/README.md#q38)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Amaldagi biriktirish, tartib, preflight, material va qolip tekshiruvlari o‘tgan. R uchun Rezka.

**When** rezka_master#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Xarita muallifi sessiya egasiga aylanmaydi. Navbat in_progress, yangi sessiya egasi rezka_master#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** R1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** sessiya R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-003

[CR-START-003](../operations/01-sessiya.md#cr-start-003) · P0 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q38](../open-questions/README.md#q38)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Amaldagi biriktirish, tartib, preflight, material va qolip tekshiruvlari o‘tgan. R uchun Rezka.

**When** aparatchi#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Xarita muallifi sessiya egasiga aylanmaydi. Navbat in_progress, yangi sessiya egasi aparatchi#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** sessiya A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-004

[CR-START-004](../operations/01-sessiya.md#cr-start-004) · P0 · NOT_COVERED · brigader#1 → rezka_master#1 · [Q38](../open-questions/README.md#q38)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Amaldagi biriktirish, tartib, preflight, material va qolip tekshiruvlari o‘tgan. R uchun Rezka.

**When** rezka_master#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Xarita muallifi sessiya egasiga aylanmaydi. Navbat in_progress, yangi sessiya egasi rezka_master#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** R1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** sessiya R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-005

[CR-START-005](../operations/01-sessiya.md#cr-start-005) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** aparatchi#1 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** faol session A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-006

[CR-START-006](../operations/01-sessiya.md#cr-start-006) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** aparatchi#2 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** faol session A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-007

[CR-START-007](../operations/01-sessiya.md#cr-start-007) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** rezka_master#1 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** faol session A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-008

[CR-START-008](../operations/01-sessiya.md#cr-start-008) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** aparatchi#1 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** faol session R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-009

[CR-START-009](../operations/01-sessiya.md#cr-start-009) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** rezka_master#1 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** faol session R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-010

[CR-START-010](../operations/01-sessiya.md#cr-start-010) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Birinchi shaxs shu uskunada ishni allaqachon boshlagan. Ikkinchi Start paytida u hali in_progress.

**When** rezka_master#2 Start yuboradi.

**Then** Band uskunada takroriy Start uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** faol session R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-011

[CR-START-011](../operations/01-sessiya.md#cr-start-011) · P0 · NOT_COVERED · admin#1 → aparatchi#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. A uchun biriktirish olib tashlangan yoki R bosma uskunasini tanlagan.

**When** aparatchi#1 Start yuboradi.

**Then** Canonical doira mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-012

[CR-START-012](../operations/01-sessiya.md#cr-start-012) · P0 · NOT_COVERED · admin#1 → rezka_master#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. A uchun biriktirish olib tashlangan yoki R bosma uskunasini tanlagan.

**When** rezka_master#1 Start yuboradi.

**Then** Canonical doira mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-013

[CR-START-013](../operations/01-sessiya.md#cr-start-013) · P0 · NOT_COVERED · brigader#1 → aparatchi#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. A uchun biriktirish olib tashlangan yoki R bosma uskunasini tanlagan.

**When** aparatchi#1 Start yuboradi.

**Then** Canonical doira mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-014

[CR-START-014](../operations/01-sessiya.md#cr-start-014) · P0 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. A uchun biriktirish olib tashlangan yoki R bosma uskunasini tanlagan.

**When** rezka_master#1 Start yuboradi.

**Then** Canonical doira mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-016

[CR-START-016](../operations/01-sessiya.md#cr-start-016) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Strict sequence. Oldingi tugallanmagan ish pauzada va birinchi. Boshqa ish tanlangan.

**When** aparatchi#1 Start yuboradi.

**Then** Ustuvorlik oldingi ishda. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** band bo‘lsa sessiya A1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-017

[CR-START-017](../operations/01-sessiya.md#cr-start-017) · P0 · NOT_COVERED · aparatchi#1 → brigader#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. G yoki D menyuga kira oladi, ammo tanlangan uskuna assigned ro‘yxatida yo‘q. So‘rov oddiy ijro yo‘lidan yuboriladi.

**When** brigader#1 Start yuboradi.

**Then** Xarita ruxsati validate_queue_action_request dagi doirani kengaytirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** band bo‘lsa sessiya A1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-018

[CR-START-018](../operations/01-sessiya.md#cr-start-018) · P0 · NOT_COVERED · aparatchi#1 → admin#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. G yoki D menyuga kira oladi, ammo tanlangan uskuna assigned ro‘yxatida yo‘q. So‘rov oddiy ijro yo‘lidan yuboriladi.

**When** admin#1 Start yuboradi.

**Then** Xarita ruxsati validate_queue_action_request dagi doirani kengaytirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** band bo‘lsa sessiya A1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-019

[CR-START-019](../operations/01-sessiya.md#cr-start-019) · P0 · NOT_COVERED · rezka_master#1 → brigader#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. G yoki D menyuga kira oladi, ammo tanlangan uskuna assigned ro‘yxatida yo‘q. So‘rov oddiy ijro yo‘lidan yuboriladi.

**When** brigader#1 Start yuboradi.

**Then** Xarita ruxsati validate_queue_action_request dagi doirani kengaytirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** band bo‘lsa sessiya R1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-020

[CR-START-020](../operations/01-sessiya.md#cr-start-020) · P0 · NOT_COVERED · rezka_master#1 → admin#1

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. G yoki D menyuga kira oladi, ammo tanlangan uskuna assigned ro‘yxatida yo‘q. So‘rov oddiy ijro yo‘lidan yuboriladi.

**When** admin#1 Start yuboradi.

**Then** Xarita ruxsati validate_queue_action_request dagi doirani kengaytirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** band bo‘lsa sessiya R1, aks holda yangi ish · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-START-021

[CR-START-021](../operations/01-sessiya.md#cr-start-021) · P0 · NOT_COVERED · admin#1 → brigader#1 · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** brigader#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi brigader#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** G1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya G1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-START-022

[CR-START-022](../operations/01-sessiya.md#cr-start-022) · P0 · NOT_COVERED · admin#1 → admin#1 · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** admin#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi admin#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** D1 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya D1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-START-023

[CR-START-023](../operations/01-sessiya.md#cr-start-023) · P0 · NOT_COVERED · admin#1 → admin#2 · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** admin#2 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi admin#2. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** D2 · **Avval** band bo‘lsa sessiya D1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya D2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-START-024

[CR-START-024](../operations/01-sessiya.md#cr-start-024) · P0 · NOT_COVERED · brigader#1 → brigader#1 · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** brigader#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi brigader#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** G1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya G1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-START-025

[CR-START-025](../operations/01-sessiya.md#cr-start-025) · P0 · NOT_COVERED · brigader#1 → brigader#2 · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** brigader#2 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi brigader#2. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** G2 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya G2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-START-026

[CR-START-026](../operations/01-sessiya.md#cr-start-026) · P0 · NOT_COVERED · brigader#1 → admin#1 · [Q2](../open-questions/README.md#q2)

**Given** Buyurtma va uskuna xaritada. Birinchi shaxs reja yoki oldingi ish bilan bog‘liq. Birinchi Start uchun pending va bo‘sh uskuna talab qilinadi. Maxsus biriktirishda shu canonical ID haqiqatan mavjud bo‘lsa va navbat yaroqli bo‘lsa.

**When** admin#1 Start yuboradi.

**Then** Biznes qarori ochiq (Q2). Tekshiriladigan kod natijasi — Backend capability va doirani tekshiradi. Ishchi ekrani orqali shu profil uchun barcha tugmalar ochiqligi isbotlanmagan. Navbat in_progress, yangi sessiya egasi admin#1. Haqiqiy actor hodisada qoladi. Zarur kirim band qilinadi. Keyingi ijrochi aktiv kartani ko‘radi. Yana Start o‘rniga Pause yoki Finish.

**Amal ijrochisi** D1 · **Avval** band bo‘lsa sessiya G1, aks holda yangi ish · **Keyin** shart bajarilsa sessiya D1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PAUSE-001

[CR-PAUSE-001](../operations/01-sessiya.md#cr-pause-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. R uchun Cut, sog‘lom kadrlar va majburiy diametr berilgan.

**When** aparatchi#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Berilgan shartlarda ruxsat. Core’dagi bevosita Pause va HTTP normalizatsiyasi alohida. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa aparatchi#1 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** hisobot A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PAUSE-002

[CR-PAUSE-002](../operations/01-sessiya.md#cr-pause-002) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. R uchun Cut, sog‘lom kadrlar va majburiy diametr berilgan.

**When** rezka_master#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Berilgan shartlarda ruxsat. Core’dagi bevosita Pause va HTTP normalizatsiyasi alohida. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa rezka_master#1 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** hisobot R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PAUSE-003

[CR-PAUSE-003](../operations/01-sessiya.md#cr-pause-003) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Aynan shu Cut va faol ish. Ikkinchi operator ham biriktirilgan, kadr versiyasi dolzarb.

**When** aparatchi#2 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Oddiy output yaratilganda boshlovchining ref qiymatiga tenglik talab qilinmaydi. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa aparatchi#2 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** hisobot A2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PAUSE-004

[CR-PAUSE-004](../operations/01-sessiya.md#cr-pause-004) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Aynan shu Cut va faol ish. Ikkinchi operator ham biriktirilgan, kadr versiyasi dolzarb.

**When** rezka_master#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Oddiy output yaratilganda boshlovchining ref qiymatiga tenglik talab qilinmaydi. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa rezka_master#1 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** hisobot R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PAUSE-005

[CR-PAUSE-005](../operations/01-sessiya.md#cr-pause-005) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Aynan shu Cut va faol ish. Ikkinchi operator ham biriktirilgan, kadr versiyasi dolzarb.

**When** aparatchi#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Oddiy output yaratilganda boshlovchining ref qiymatiga tenglik talab qilinmaydi. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa aparatchi#1 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** hisobot A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PAUSE-006

[CR-PAUSE-006](../operations/01-sessiya.md#cr-pause-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Aynan shu Cut va faol ish. Ikkinchi operator ham biriktirilgan, kadr versiyasi dolzarb.

**When** rezka_master#2 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Oddiy output yaratilganda boshlovchining ref qiymatiga tenglik talab qilinmaydi. Operator HTTP yo‘lida canonical DetachRoll. Queue paused, sessiya roll_detached, o‘lchangan batch va hodisa rezka_master#2 nomidan. Orderning umumiy in_progress holati saqlanishi mumkin. Yangi batch keyingi bosqichga, pauzadagi ish Resume’ga nomzod.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** hisobot R2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PAUSE-007

[CR-PAUSE-007](../operations/01-sessiya.md#cr-pause-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 boshlagan ish in_progress. Freeze so‘rovi yo‘q. Oddiy rejimda o‘lchov talab qilinadi. Oddiy Pause uchun o‘lchov yo‘q. Temporary marker yuborilmagan.

**When** aparatchi#1 pause yuboradi, worker_handoff va remove_roll_from_apparatus false.

**Then** Bo‘sh hisobot avtomatik Temporary Pause emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SHIFT-001

[CR-SHIFT-001](../operations/01-sessiya.md#cr-shift-001) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Xuddi shu shaxs qaytadi.

**When** aparatchi#1 worker_handoff bilan pause qiladi. aparatchi#1 shu apparatda Resume qiladi.

**Then** Berilgan shartlarda ruxsat. Qolgan rulon qayta bandlanadi. Topshirishda yangi output yo‘q. Input belgisi va session saqlanadi. Qabulda worker aparatchi#1 bo‘ladi, worker_handoff belgisi tozalanadi. Qayta pauza checkpointi o‘rniga odatdagi to‘xtash. Yoki yechib, yaroqli QR bilan qayta olish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** Resume o‘tsa A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SHIFT-002

[CR-SHIFT-002](../operations/01-sessiya.md#cr-shift-002) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Hamkasb keyingi smenada biriktirilgan, ishning ustuvorligi qaytgan.

**When** aparatchi#1 worker_handoff bilan pause qiladi. aparatchi#2 shu apparatda Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Smena vaqtini almashtirish o‘zi huquq bermaydi. Topshirishda yangi output yo‘q. Input belgisi va session saqlanadi. Qabulda worker aparatchi#2 bo‘ladi, worker_handoff belgisi tozalanadi. Qayta pauza checkpointi o‘rniga odatdagi to‘xtash. Yoki yechib, yaroqli QR bilan qayta olish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** Resume o‘tsa A2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SHIFT-003

[CR-SHIFT-003](../operations/01-sessiya.md#cr-shift-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Topshirilgan rulon apparatdan jismonan yechiladi.

**When** aparatchi#1 avval topshiradi, remove_roll_from_apparatus bilan yechadi, keyin o‘sha rulon bilan Resume qiladi.

**Then** Avval rulon apparatda va output yo‘q. Yechilganda Waiting va used_by_apparatus bo‘sh. Qayta skanda o‘sha WIP olinadi, yangi yakuniy batch yo‘q. Qayta pauza checkpointi o‘rniga odatdagi to‘xtash. Yoki yechib, yaroqli QR bilan qayta olish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** Resume o‘tsa A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SHIFT-004

[CR-SHIFT-004](../operations/01-sessiya.md#cr-shift-004) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Ushbu kombinatsiya Cut uskunasida worker_handoff bayrog‘ini majburan yuboradi.

**When** aparatchi#1 Cut sessiyasida worker_handoff so‘raydi. rezka_master#1 qabul qilmoqchi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — build_laminatsiya_worker_transition Cut’ni qabul qilmaydi. Rezka uchun odatiy Resume yoki Temporary yo‘li alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SHIFT-005

[CR-SHIFT-005](../operations/01-sessiya.md#cr-shift-005) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Ushbu kombinatsiya Cut uskunasida worker_handoff bayrog‘ini majburan yuboradi.

**When** rezka_master#1 Cut sessiyasida worker_handoff so‘raydi. aparatchi#1 qabul qilmoqchi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — build_laminatsiya_worker_transition Cut’ni qabul qilmaydi. Rezka uchun odatiy Resume yoki Temporary yo‘li alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SHIFT-006

[CR-SHIFT-006](../operations/01-sessiya.md#cr-shift-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Ushbu kombinatsiya Cut uskunasida worker_handoff bayrog‘ini majburan yuboradi.

**When** rezka_master#1 Cut sessiyasida worker_handoff so‘raydi. rezka_master#1 qabul qilmoqchi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — build_laminatsiya_worker_transition Cut’ni qabul qilmaydi. Rezka uchun odatiy Resume yoki Temporary yo‘li alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SHIFT-007

[CR-SHIFT-007](../operations/01-sessiya.md#cr-shift-007) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. Ushbu kombinatsiya Cut uskunasida worker_handoff bayrog‘ini majburan yuboradi.

**When** rezka_master#1 Cut sessiyasida worker_handoff so‘raydi. rezka_master#2 qabul qilmoqchi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — build_laminatsiya_worker_transition Cut’ni qabul qilmaydi. Rezka uchun odatiy Resume yoki Temporary yo‘li alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SHIFT-008

[CR-SHIFT-008](../operations/01-sessiya.md#cr-shift-008) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. A2 fizik rulonni olib Resume qildi.

**When** aparatchi#1 oldingi identifikator bilan Re-pause qiladi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Explicit handoff uchun oddiy Resume checkpointi yaratilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A2 · **Keyin** handoff bilan Resume qilgan A2 da qoladi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SHIFT-009

[CR-SHIFT-009](../operations/01-sessiya.md#cr-shift-009) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3 · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ga tegishli faol sessiya va mos kirish ruloni. Ishchi topshirishi laminatsiya yoki sovuq yelim uchun mo‘ljallangan. A2 fizik rulonni olib Resume qildi.

**When** aparatchi#3 oldingi identifikator bilan Re-pause qiladi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Explicit handoff uchun oddiy Resume checkpointi yaratilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A3 · **Avval** sessiya A2 · **Keyin** handoff bilan Resume qilgan A2 da qoladi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-002

[CR-RESUME-002](../operations/01-sessiya.md#cr-resume-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Ikkala operator ham aparatchi.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Bosma uchun o‘xshash test bor, Cut alohida. In_progress va active. Shu session_id dagi worker_role va worker_ref aparatchi#1 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-003

[CR-RESUME-003](../operations/01-sessiya.md#cr-resume-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Ikkala operator ham aparatchi.

**When** aparatchi#2 shu order va apparatni QR siz davom ettiradi.

**Then** Bosma uchun o‘xshash test bor, Cut alohida. In_progress va active. Shu session_id dagi worker_role va worker_ref aparatchi#2 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-004

[CR-RESUME-004](../operations/01-sessiya.md#cr-resume-004) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Rezka masteridan ish olinadi.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Ikki rol ham checkpoint shartida aniq sanalgan. Tarixiy patch joriy test emas. In_progress va active. Shu session_id dagi worker_role va worker_ref aparatchi#1 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** sessiya A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-005

[CR-RESUME-005](../operations/01-sessiya.md#cr-resume-005) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Rezka masteridan ish olinadi.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Ikki rol ham checkpoint shartida aniq sanalgan. Tarixiy patch joriy test emas. In_progress va active. Shu session_id dagi worker_role va worker_ref rezka_master#1 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-006

[CR-RESUME-006](../operations/01-sessiya.md#cr-resume-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Rezka masteridan ish olinadi.

**When** rezka_master#2 shu order va apparatni QR siz davom ettiradi.

**Then** Ikki rol ham checkpoint shartida aniq sanalgan. Tarixiy patch joriy test emas. In_progress va active. Shu session_id dagi worker_role va worker_ref rezka_master#2 ga o‘tadi. Eski batch egasi o‘zgarmaydi. PG mos bo‘lsa Resume identifikatorini saqlaydi. Faqat yangi ijrochi yangi checkpoint bilan qayta pauza qila oladi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** sessiya R2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-007

[CR-RESUME-007](../operations/01-sessiya.md#cr-resume-007) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-008

[CR-RESUME-008](../operations/01-sessiya.md#cr-resume-008) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** aparatchi#2 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-009

[CR-RESUME-009](../operations/01-sessiya.md#cr-resume-009) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-010

[CR-RESUME-010](../operations/01-sessiya.md#cr-resume-010) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-011

[CR-RESUME-011](../operations/01-sessiya.md#cr-resume-011) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-012

[CR-RESUME-012](../operations/01-sessiya.md#cr-resume-012) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Operator boshqa, biriktirilmagan uskuna ID sini yuborgan yoki boshqa uskuna sessiyasini tanlagan.

**When** rezka_master#2 shu order va apparatni QR siz davom ettiradi.

**Then** Scope yoki ushbu orderdagi mos sessiya yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-013

[CR-RESUME-013](../operations/01-sessiya.md#cr-resume-013) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-014

[CR-RESUME-014](../operations/01-sessiya.md#cr-resume-014) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** aparatchi#2 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-015

[CR-RESUME-015](../operations/01-sessiya.md#cr-resume-015) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-016

[CR-RESUME-016](../operations/01-sessiya.md#cr-resume-016) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** aparatchi#1 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-017

[CR-RESUME-017](../operations/01-sessiya.md#cr-resume-017) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** rezka_master#1 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RESUME-018

[CR-RESUME-018](../operations/01-sessiya.md#cr-resume-018) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishida oldingi holat paused yoki roll_detached. Bosma alohida ko‘rsatilmaganida Cut. Oddiy yo‘lda yangi kirim, handoff, freeze va requeue yo‘q. Eski ekran paused ko‘rsatadi, lekin serverda Completed.

**When** rezka_master#2 shu order va apparatni QR siz davom ettiradi.

**Then** Resume uchun o‘tish yo‘q. Avval mos Reopen tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-002

[CR-REPAUSE-002](../operations/01-sessiya.md#cr-repause-002) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi aparatchi#1 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, aparatchi#1 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi A1 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** sessiya A1, avvalgi output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-003

[CR-REPAUSE-003](../operations/01-sessiya.md#cr-repause-003) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi aparatchi#2 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, aparatchi#2 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi A2 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** A2 · **Avval** Resume A2, oldingi ish A1 · **Keyin** sessiya A2, avvalgi output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-004

[CR-REPAUSE-004](../operations/01-sessiya.md#cr-repause-004) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi aparatchi#1 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, aparatchi#1 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi A1 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** sessiya A1, avvalgi output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-005

[CR-REPAUSE-005](../operations/01-sessiya.md#cr-repause-005) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi rezka_master#1 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, rezka_master#1 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi R1 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** sessiya R1, avvalgi output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-006

[CR-REPAUSE-006](../operations/01-sessiya.md#cr-repause-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Resume qilgan odamning o‘zi.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Cut uchun mazkur aniq juftlikka joriy regressiya topilmadi. Session avvalgi paused yoki roll_detached holatiga qaytadi. Egasi rezka_master#2 bo‘lib qoladi. Queue paused, rezka_output_revision oshadi, rezka_master#2 nomidan nol miqdorli re_pause. Oldingi WIP va material o‘zgarmaydi. Jurnalda Resume va Re-pause haqiqiy ijrochi R2 bilan ajratilsin. Yangi stock harakati yoki chop yo‘q. Navbat qayta ruxsat bersa yangi Resume. Oldingi tasdiqlangan so‘rov takrori hozirgi holatni qaytarmaydi.

**Amal ijrochisi** R2 · **Avval** Resume R2, oldingi ish R1 · **Keyin** sessiya R2, avvalgi output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-009

[CR-REPAUSE-009](../operations/01-sessiya.md#cr-repause-009) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Oldingi egasi yangi ijrochining ID sini oldi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** aparatchi#1 endi Resume egasi emas. Sessiya aparatchi#2 da active qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Hozirgi operator va mavjud batch QRlari qayta o‘qilsin. Resume egasi A2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-010

[CR-REPAUSE-010](../operations/01-sessiya.md#cr-repause-010) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Oldingi egasi yangi ijrochining ID sini oldi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** aparatchi#1 endi Resume egasi emas. Sessiya rezka_master#1 da active qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Hozirgi operator va mavjud batch QRlari qayta o‘qilsin. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-011

[CR-REPAUSE-011](../operations/01-sessiya.md#cr-repause-011) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Oldingi egasi yangi ijrochining ID sini oldi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** rezka_master#1 endi Resume egasi emas. Sessiya aparatchi#1 da active qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Hozirgi operator va mavjud batch QRlari qayta o‘qilsin. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-012

[CR-REPAUSE-012](../operations/01-sessiya.md#cr-repause-012) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Oldingi egasi yangi ijrochining ID sini oldi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** rezka_master#1 endi Resume egasi emas. Sessiya rezka_master#2 da active qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Hozirgi operator va mavjud batch QRlari qayta o‘qilsin. Resume egasi R2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-013

[CR-REPAUSE-013](../operations/01-sessiya.md#cr-repause-013) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A2 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-014

[CR-REPAUSE-014](../operations/01-sessiya.md#cr-repause-014) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-015

[CR-REPAUSE-015](../operations/01-sessiya.md#cr-repause-015) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#3 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A3 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-016

[CR-REPAUSE-016](../operations/01-sessiya.md#cr-repause-016) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → rezka_master#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R1 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-017

[CR-REPAUSE-017](../operations/01-sessiya.md#cr-repause-017) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A2 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-018

[CR-REPAUSE-018](../operations/01-sessiya.md#cr-repause-018) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → rezka_master#2

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R2 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-019

[CR-REPAUSE-019](../operations/01-sessiya.md#cr-repause-019) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → aparatchi#2

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A2 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-020

[CR-REPAUSE-020](../operations/01-sessiya.md#cr-repause-020) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#2

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi A1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R2 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-021

[CR-REPAUSE-021](../operations/01-sessiya.md#cr-repause-021) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-022

[CR-REPAUSE-022](../operations/01-sessiya.md#cr-repause-022) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R1 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R2 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-023

[CR-REPAUSE-023](../operations/01-sessiya.md#cr-repause-023) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → aparatchi#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** A1 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-024

[CR-REPAUSE-024](../operations/01-sessiya.md#cr-repause-024) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#3

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Uchinchi qadamda ilgari qatnashmagan, shu uskuna doirasidagi operator aralashdi.

**When** rezka_master#3 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Apparatga ruxsat berilgani Resume egaligini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Resume egasi R2 o‘z amaldagi controlini qayta o‘qiydi. Ish o‘zgarmagan bo‘lsa faqat u qayta pauza qila oladi.

**Amal ijrochisi** R3 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-027

[CR-REPAUSE-027](../operations/01-sessiya.md#cr-repause-027) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-028

[CR-REPAUSE-028](../operations/01-sessiya.md#cr-repause-028) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-029

[CR-REPAUSE-029](../operations/01-sessiya.md#cr-repause-029) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-030

[CR-REPAUSE-030](../operations/01-sessiya.md#cr-repause-030) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-031

[CR-REPAUSE-031](../operations/01-sessiya.md#cr-repause-031) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-032

[CR-REPAUSE-032](../operations/01-sessiya.md#cr-repause-032) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. So‘ngra qo‘shimcha ish yoki material yozilgan. Avvalgi checkpoint bekor bo‘lgan.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Re-pause ishni orqaga o‘ramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-033

[CR-REPAUSE-033](../operations/01-sessiya.md#cr-repause-033) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** aparatchi#1 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-034

[CR-REPAUSE-034](../operations/01-sessiya.md#cr-repause-034) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** aparatchi#2 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-035

[CR-REPAUSE-035](../operations/01-sessiya.md#cr-repause-035) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** rezka_master#1 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-036

[CR-REPAUSE-036](../operations/01-sessiya.md#cr-repause-036) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** aparatchi#1 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-037

[CR-REPAUSE-037](../operations/01-sessiya.md#cr-repause-037) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** rezka_master#1 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-038

[CR-REPAUSE-038](../operations/01-sessiya.md#cr-repause-038) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Oldin qo‘llanmagan, hozirgi Resume’ga tegishli bo‘lmagan ID ishlatiladi.

**When** rezka_master#2 ayni order va apparat uchun joriy Resume ga tegishli bo‘lmagan IDni yuboradi.

**Then** Kvitansiya ham, joriy checkpoint ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-039

[CR-REPAUSE-039](../operations/01-sessiya.md#cr-repause-039) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-040

[CR-REPAUSE-040](../operations/01-sessiya.md#cr-repause-040) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** aparatchi#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-041

[CR-REPAUSE-041](../operations/01-sessiya.md#cr-repause-041) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-042

[CR-REPAUSE-042](../operations/01-sessiya.md#cr-repause-042) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** aparatchi#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-043

[CR-REPAUSE-043](../operations/01-sessiya.md#cr-repause-043) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** rezka_master#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-044

[CR-REPAUSE-044](../operations/01-sessiya.md#cr-repause-044) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. Resume ortidan xodim doirasi olib tashlangan yoki mos kelmaydigan apparat ID berilgan.

**When** rezka_master#2 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Avvalgi rol joriy doirani almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-045

[CR-REPAUSE-045](../operations/01-sessiya.md#cr-repause-045) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. aparatchi#1 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** aparatchi#1 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** A1 · **Avval** oldingi receipt A1, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-046

[CR-REPAUSE-046](../operations/01-sessiya.md#cr-repause-046) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#2

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. aparatchi#2 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** aparatchi#2 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** A2 · **Avval** oldingi receipt A2, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-047

[CR-REPAUSE-047](../operations/01-sessiya.md#cr-repause-047) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → rezka_master#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. rezka_master#1 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** rezka_master#1 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** R1 · **Avval** oldingi receipt R1, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-048

[CR-REPAUSE-048](../operations/01-sessiya.md#cr-repause-048) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → aparatchi#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. aparatchi#1 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** aparatchi#1 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** A1 · **Avval** oldingi receipt A1, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-049

[CR-REPAUSE-049](../operations/01-sessiya.md#cr-repause-049) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. rezka_master#1 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** rezka_master#1 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** R1 · **Avval** oldingi receipt R1, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-050

[CR-REPAUSE-050](../operations/01-sessiya.md#cr-repause-050) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#2

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. rezka_master#2 bir marta qayta pauza qildi. Keyin yangi ish boshlandi.

**When** rezka_master#2 ayni eski, muvaffaqiyatli resume_id ni qayta yuboradi.

**Then** Kvitansiya asl actor, order va apparatga mos. Faqat muvaffaqiyat tasdig‘i. Yangi ish active qoladi. Yangi audit yoki output yo‘q. Joriy yangi sessiya o‘z holatida qoladi. Avvalgi natija qayta qo‘llanmaydi.

**Amal ijrochisi** R2 · **Avval** oldingi receipt R2, yangi sessiya alohida · **Keyin** yangi sessiya o‘zgarmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-052

[CR-REPAUSE-052](../operations/01-sessiya.md#cr-repause-052) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 → brigader#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-053

[CR-REPAUSE-053](../operations/01-sessiya.md#cr-repause-053) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 → admin#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume A1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-054

[CR-REPAUSE-054](../operations/01-sessiya.md#cr-repause-054) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → brigader#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-055

[CR-REPAUSE-055](../operations/01-sessiya.md#cr-repause-055) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → admin#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#2 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume A2, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-056

[CR-REPAUSE-056](../operations/01-sessiya.md#cr-repause-056) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → brigader#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-057

[CR-REPAUSE-057](../operations/01-sessiya.md#cr-repause-057) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → admin#1

**Given** aparatchi#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume R1, oldingi ish A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-058

[CR-REPAUSE-058](../operations/01-sessiya.md#cr-repause-058) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → brigader#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-059

[CR-REPAUSE-059](../operations/01-sessiya.md#cr-repause-059) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → admin#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. aparatchi#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya A1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume A1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-060

[CR-REPAUSE-060](../operations/01-sessiya.md#cr-repause-060) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 → brigader#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-061

[CR-REPAUSE-061](../operations/01-sessiya.md#cr-repause-061) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 → admin#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#1 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R1 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume R1, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-062

[CR-REPAUSE-062](../operations/01-sessiya.md#cr-repause-062) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → brigader#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** brigader#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REPAUSE-063

[CR-REPAUSE-063](../operations/01-sessiya.md#cr-repause-063) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → admin#1

**Given** rezka_master#1 ishini to‘xtatgan. Bosma alohida ko‘rsatilmaganida Cut. rezka_master#2 oddiy Resume qildi va yangi checkpoint oldi. G yoki D ishni boshqarishi mumkin, ammo sessiya operatori emas.

**When** admin#1 ayni apparat, order_id va resume_id bilan Re-pause so‘raydi.

**Then** Handler is_apparatus_operator talab qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Sessiya R2 da active qoladi, yangi re_pause hodisasi va yangi sarf yo‘q. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** Resume R2, oldingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-003

[CR-TEMP-003](../operations/01-sessiya.md#cr-temp-003) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** aparatchi#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi aparatchi#1 da, stop hodisasi aparatchi#2 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A1, stop A2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-004

[CR-TEMP-004](../operations/01-sessiya.md#cr-temp-004) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi rezka_master#1 da, stop hodisasi rezka_master#1 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1, stop R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-005

[CR-TEMP-005](../operations/01-sessiya.md#cr-temp-005) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi rezka_master#1 da, stop hodisasi aparatchi#1 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** sessiya R1, stop A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-006

[CR-TEMP-006](../operations/01-sessiya.md#cr-temp-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** rezka_master#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi rezka_master#1 da, stop hodisasi rezka_master#2 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** sessiya R1, stop R2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-007

[CR-TEMP-007](../operations/01-sessiya.md#cr-temp-007) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Cut. To‘xtatuvchi ham faol uskuna doirasida.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Alohida shaxs tekshiruvi yo‘q, apparat doirasi majburiy. Queue va jadval paused. Sessiya egasi aparatchi#1 da, stop hodisasi rezka_master#1 da. InUse kirim, kadrlar, vaqt, material va qolip saqlanadi. Yangi WIP, QR yoki sarf yo‘q. Navbat ruxsat etsa boshqa ish boshlanadi. TEMPRESUME bilan shu siklga qaytiladi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** sessiya A1, stop R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-010

[CR-TEMP-010](../operations/01-sessiya.md#cr-temp-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-011

[CR-TEMP-011](../operations/01-sessiya.md#cr-temp-011) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** aparatchi#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-012

[CR-TEMP-012](../operations/01-sessiya.md#cr-temp-012) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-013

[CR-TEMP-013](../operations/01-sessiya.md#cr-temp-013) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-014

[CR-TEMP-014](../operations/01-sessiya.md#cr-temp-014) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-015

[CR-TEMP-015](../operations/01-sessiya.md#cr-temp-015) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Haqiqiy yangi sessiya mavjud, yuborilgan token unga mos kelmaydi va bu bajarilgan buyruq takrori emas.

**When** rezka_master#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Eskirgan token bilan yangi ish to‘xtamaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-016

[CR-TEMP-016](../operations/01-sessiya.md#cr-temp-016) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Ikkinchi shaxs vaqtincha yechgan. Oldingi egasi xuddi o‘sha tokenni qaytaryapti.

**When** aparatchi#1 hamkasbning bajarilgan stop tokenini takrorlaydi.

**Then** Kvitansiyadagi actor stopni bajargan aparatchi#2. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1, stop A2 · **Keyin** avvalgi pauza saqlanadi, ikkinchi receipt yozilmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-017

[CR-TEMP-017](../operations/01-sessiya.md#cr-temp-017) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Ikkinchi shaxs vaqtincha yechgan. Oldingi egasi xuddi o‘sha tokenni qaytaryapti.

**When** aparatchi#1 hamkasbning bajarilgan stop tokenini takrorlaydi.

**Then** Kvitansiyadagi actor stopni bajargan rezka_master#1. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1, stop R1 · **Keyin** avvalgi pauza saqlanadi, ikkinchi receipt yozilmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-018

[CR-TEMP-018](../operations/01-sessiya.md#cr-temp-018) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Ikkinchi shaxs vaqtincha yechgan. Oldingi egasi xuddi o‘sha tokenni qaytaryapti.

**When** rezka_master#1 hamkasbning bajarilgan stop tokenini takrorlaydi.

**Then** Kvitansiyadagi actor stopni bajargan aparatchi#1. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1, stop A1 · **Keyin** avvalgi pauza saqlanadi, ikkinchi receipt yozilmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-019

[CR-TEMP-019](../operations/01-sessiya.md#cr-temp-019) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#1

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Ikkinchi shaxs vaqtincha yechgan. Oldingi egasi xuddi o‘sha tokenni qaytaryapti.

**When** rezka_master#1 hamkasbning bajarilgan stop tokenini takrorlaydi.

**Then** Kvitansiyadagi actor stopni bajargan rezka_master#2. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1, stop R2 · **Keyin** avvalgi pauza saqlanadi, ikkinchi receipt yozilmaydi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-020

[CR-TEMP-020](../operations/01-sessiya.md#cr-temp-020) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-021

[CR-TEMP-021](../operations/01-sessiya.md#cr-temp-021) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** aparatchi#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-022

[CR-TEMP-022](../operations/01-sessiya.md#cr-temp-022) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-023

[CR-TEMP-023](../operations/01-sessiya.md#cr-temp-023) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** aparatchi#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-024

[CR-TEMP-024](../operations/01-sessiya.md#cr-temp-024) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** rezka_master#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-025

[CR-TEMP-025](../operations/01-sessiya.md#cr-temp-025) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. Buyurtma Frozen yoki yopilgan.

**When** rezka_master#2 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Active holat va yangi control zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMP-026

[CR-TEMP-026](../operations/01-sessiya.md#cr-temp-026) · P0 · PARTIALLY_COVERED · rezka_master#1 → admin#1

**Given** rezka_master#1 ning sessiyasi avval active bo‘lgan. Oddiy yo‘lga session_id va 64 hex token kerak. R1 ning faol Cut sessiyasi. D1 ayni tokenni biladi, lekin operator emas.

**When** admin#1 buyurtmani o‘lchovsiz vaqtincha yechadi.

**Then** Temporary Pause operator uchun. Administratorning Freeze so‘rovi alohida. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-002

[CR-TEMPRESUME-002](../operations/01-sessiya.md#cr-tempresume-002) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** aparatchi#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator aparatchi#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-003

[CR-TEMPRESUME-003](../operations/01-sessiya.md#cr-tempresume-003) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** sessiya R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-004

[CR-TEMPRESUME-004](../operations/01-sessiya.md#cr-tempresume-004) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator aparatchi#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** sessiya A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-005

[CR-TEMPRESUME-005](../operations/01-sessiya.md#cr-tempresume-005) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-006

[CR-TEMPRESUME-006](../operations/01-sessiya.md#cr-tempresume-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Cut va asl materiallar saqlangan.

**When** rezka_master#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Rulonni to‘xtatgan shaxs Resume uchun mutlaq egaga aylanmaydi. Shu session active. Operator rezka_master#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** sessiya R2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-007

[CR-TEMPRESUME-007](../operations/01-sessiya.md#cr-tempresume-007) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#2 shu ishni vaqtincha yechgan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-008

[CR-TEMPRESUME-008](../operations/01-sessiya.md#cr-tempresume-008) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#1 shu ishni vaqtincha yechgan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** sessiya A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-009

[CR-TEMPRESUME-009](../operations/01-sessiya.md#cr-tempresume-009) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#1 shu ishni vaqtincha yechgan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-010

[CR-TEMPRESUME-010](../operations/01-sessiya.md#cr-tempresume-010) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#2 shu ishni vaqtincha yechgan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** sessiya R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-011

[CR-TEMPRESUME-011](../operations/01-sessiya.md#cr-tempresume-011) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#2 shu ishni vaqtincha yechgan.

**When** aparatchi#3 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#3, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A3 · **Avval** sessiya A1 · **Keyin** sessiya A3.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-012

[CR-TEMPRESUME-012](../operations/01-sessiya.md#cr-tempresume-012) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#2 shu ishni vaqtincha yechgan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** sessiya R1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-013

[CR-TEMPRESUME-013](../operations/01-sessiya.md#cr-tempresume-013) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#1 shu ishni vaqtincha yechgan.

**When** aparatchi#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** sessiya A2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-014

[CR-TEMPRESUME-014](../operations/01-sessiya.md#cr-tempresume-014) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → rezka_master#2 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#1 shu ishni vaqtincha yechgan.

**When** rezka_master#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R2 · **Avval** sessiya A1 · **Keyin** sessiya R2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-015

[CR-TEMPRESUME-015](../operations/01-sessiya.md#cr-tempresume-015) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → aparatchi#2 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#1 shu ishni vaqtincha yechgan.

**When** aparatchi#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A2 · **Avval** sessiya R1 · **Keyin** sessiya A2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-016

[CR-TEMPRESUME-016](../operations/01-sessiya.md#cr-tempresume-016) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#2 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda aparatchi#1 shu ishni vaqtincha yechgan.

**When** rezka_master#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi aparatchi#1. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#2, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** sessiya R2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-017

[CR-TEMPRESUME-017](../operations/01-sessiya.md#cr-tempresume-017) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#2 shu ishni vaqtincha yechgan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator aparatchi#1, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** sessiya A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-018

[CR-TEMPRESUME-018](../operations/01-sessiya.md#cr-tempresume-018) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#3 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ikkinchi qadamda rezka_master#2 shu ishni vaqtincha yechgan.

**When** rezka_master#3 progress_batch_id yoki QR siz Resume qiladi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Stop ijrochisi rezka_master#2. Oldingi bandlik tarixi saqlanadi. Yakuniy egalik Resume ijrochisiga o‘tadi. Shu session active. Operator rezka_master#3, interval saqlanadi, temporary va re_pause markerlari yo‘q. Yangi miqdor yaratilmaydi. Uzluksiz siklga faqat keyingi o‘lchov qo‘shiladi.

**Amal ijrochisi** R3 · **Avval** sessiya R1 · **Keyin** sessiya R3.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-019

[CR-TEMPRESUME-019](../operations/01-sessiya.md#cr-tempresume-019) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** aparatchi#1 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-020

[CR-TEMPRESUME-020](../operations/01-sessiya.md#cr-tempresume-020) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** aparatchi#2 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-021

[CR-TEMPRESUME-021](../operations/01-sessiya.md#cr-tempresume-021) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** rezka_master#1 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-022

[CR-TEMPRESUME-022](../operations/01-sessiya.md#cr-tempresume-022) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** aparatchi#1 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-023

[CR-TEMPRESUME-023](../operations/01-sessiya.md#cr-tempresume-023) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** rezka_master#1 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-024

[CR-TEMPRESUME-024](../operations/01-sessiya.md#cr-tempresume-024) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Yangi batch yoki QR ham yuborilgan.

**When** rezka_master#2 yangi QR bilan Resume yuboradi.

**Then** Temporary Resume yangi input bilan qo‘shilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-025

[CR-TEMPRESUME-025](../operations/01-sessiya.md#cr-tempresume-025) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-026

[CR-TEMPRESUME-026](../operations/01-sessiya.md#cr-tempresume-026) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** aparatchi#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-027

[CR-TEMPRESUME-027](../operations/01-sessiya.md#cr-tempresume-027) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-028

[CR-TEMPRESUME-028](../operations/01-sessiya.md#cr-tempresume-028) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** aparatchi#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-029

[CR-TEMPRESUME-029](../operations/01-sessiya.md#cr-tempresume-029) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** rezka_master#1 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-030

[CR-TEMPRESUME-030](../operations/01-sessiya.md#cr-tempresume-030) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. Ustuvorlik boshqa ishda yoki saqlangan rezerv o‘zgargan.

**When** rezka_master#2 progress_batch_id yoki QR siz Resume qiladi.

**Then** Eski ko‘rinish ustuvorlik bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-031

[CR-TEMPRESUME-031](../operations/01-sessiya.md#cr-tempresume-031) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. aparatchi#1 vaqtinchalik pauzadan qaytgan.

**When** aparatchi#1 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-032

[CR-TEMPRESUME-032](../operations/01-sessiya.md#cr-tempresume-032) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#2

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. aparatchi#2 vaqtinchalik pauzadan qaytgan.

**When** aparatchi#2 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A2 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-033

[CR-TEMPRESUME-033](../operations/01-sessiya.md#cr-tempresume-033) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → rezka_master#1

**Given** aparatchi#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. rezka_master#1 vaqtinchalik pauzadan qaytgan.

**When** rezka_master#1 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-034

[CR-TEMPRESUME-034](../operations/01-sessiya.md#cr-tempresume-034) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → aparatchi#1

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. aparatchi#1 vaqtinchalik pauzadan qaytgan.

**When** aparatchi#1 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-035

[CR-TEMPRESUME-035](../operations/01-sessiya.md#cr-tempresume-035) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. rezka_master#1 vaqtinchalik pauzadan qaytgan.

**When** rezka_master#1 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-TEMPRESUME-036

[CR-TEMPRESUME-036](../operations/01-sessiya.md#cr-tempresume-036) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#2

**Given** rezka_master#1 ning vaqtincha yechilgan ruloni va saqlangan rezervi bor. Navbat kelgan. rezka_master#2 vaqtinchalik pauzadan qaytgan.

**When** rezka_master#2 eski checkpoint bilan Re-pause qiladi.

**Then** Bunday Resume oddiy Re-pause tokenini chiqarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R2 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-CANCEL-003

[CR-CANCEL-003](../operations/01-sessiya.md#cr-cancel-003) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Qaytaruvchi boshqa egadir.

**When** rezka_master#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshqa ref muallif emas. R boshlaganida qo‘shimcha ravishda checkpoint yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-CANCEL-004

[CR-CANCEL-004](../operations/01-sessiya.md#cr-cancel-004) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Qaytaruvchi boshqa egadir.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshqa ref muallif emas. R boshlaganida qo‘shimcha ravishda checkpoint yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-CANCEL-005

[CR-CANCEL-005](../operations/01-sessiya.md#cr-cancel-005) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Qaytaruvchi boshqa egadir.

**When** rezka_master#2 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshqa ref muallif emas. R boshlaganida qo‘shimcha ravishda checkpoint yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-CANCEL-006

[CR-CANCEL-006](../operations/01-sessiya.md#cr-cancel-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [F1](../inconsistencies/README.md#f1) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Master o‘zining ishlatilmagan kirimini qaytaradi.

**When** rezka_master#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Biznes qarori ochiq (Q3). Tekshiriladigan kod natijasi — before_start_tx session.worker_role != aparatchi bo‘lsa None qaytaradi. V2 control ololmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-CANCEL-010

[CR-CANCEL-010](../operations/01-sessiya.md#cr-cancel-010) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Ikkinchi shaxs shu ishni davom ettirib progress yozgan.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshlovchi qaytgan bo‘lsa ham eski checkpoint endi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Start A1, keyingi ish A2 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-CANCEL-011

[CR-CANCEL-011](../operations/01-sessiya.md#cr-cancel-011) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1

**Given** aparatchi#1 yangi WIP bilan Cut Start qildi. Boshlang‘ich nusxa keyingi ish, sarf, qo‘shimcha kirim va marshrut bilan solishtiriladi. Ikkinchi shaxs shu ishni davom ettirib progress yozgan.

**When** aparatchi#1 uzoq bosib Cancel Start tanlaydi yoki session_id va token bilan bevosita so‘rov yuboradi.

**Then** Boshlovchi qaytgan bo‘lsa ham eski checkpoint endi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** Start A1, keyingi ish R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SCANHISTORY-002

[CR-SCANHISTORY-002](../operations/01-sessiya.md#cr-scanhistory-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Shu buyurtma, apparat va bosqich.

**When** aparatchi#2 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Berilgan shartlarda ruxsat. Hamkasb ko‘rishi mumkin, lekin begona claim uchun token berilmaydi. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** claim A1 agar saqlangan bo‘lsa.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SCANHISTORY-003

[CR-SCANHISTORY-003](../operations/01-sessiya.md#cr-scanhistory-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Shu buyurtma, apparat va bosqich.

**When** rezka_master#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Berilgan shartlarda ruxsat. Hamkasb ko‘rishi mumkin, lekin begona claim uchun token berilmaydi. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** claim A1 agar saqlangan bo‘lsa.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SCANHISTORY-004

[CR-SCANHISTORY-004](../operations/01-sessiya.md#cr-scanhistory-004) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Master olgan yangi input.

**When** aparatchi#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Talab ALLOWED. Kodda CONDITIONAL. GET ochiq, ammo before_claim_tx None. Link saqlansa legacy satr chiqishi mumkin. Asl before_json yoki oldingi joyni tiklash kafolati yo‘q. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa claim R1 agar saqlangan bo‘lsa.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SCANHISTORY-005

[CR-SCANHISTORY-005](../operations/01-sessiya.md#cr-scanhistory-005) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Master olgan yangi input.

**When** rezka_master#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Talab ALLOWED. Kodda CONDITIONAL. GET ochiq, ammo before_claim_tx None. Link saqlansa legacy satr chiqishi mumkin. Asl before_json yoki oldingi joyni tiklash kafolati yo‘q. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** shart bajarilsa claim R1 agar saqlangan bo‘lsa.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SCANHISTORY-006

[CR-SCANHISTORY-006](../operations/01-sessiya.md#cr-scanhistory-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Master olgan yangi input.

**When** rezka_master#2 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** Talab ALLOWED. Kodda CONDITIONAL. GET ochiq, ammo before_claim_tx None. Link saqlansa legacy satr chiqishi mumkin. Asl before_json yoki oldingi joyni tiklash kafolati yo‘q. GET sessiya bog‘lanishi va kvitansiyalarni ko‘rsatadi. Jismoniy sarf holati va qaytarish vakolati alohida. GET hech narsani qaytarmaydi. Token bo‘lsagina bitta kirimni qaytarish mumkin.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** shart bajarilsa claim R1 agar saqlangan bo‘lsa.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SCANHISTORY-007

[CR-SCANHISTORY-007](../operations/01-sessiya.md#cr-scanhistory-007) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** aparatchi#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SCANHISTORY-008

[CR-SCANHISTORY-008](../operations/01-sessiya.md#cr-scanhistory-008) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** aparatchi#2 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SCANHISTORY-009

[CR-SCANHISTORY-009](../operations/01-sessiya.md#cr-scanhistory-009) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** rezka_master#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SCANHISTORY-010

[CR-SCANHISTORY-010](../operations/01-sessiya.md#cr-scanhistory-010) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** aparatchi#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SCANHISTORY-011

[CR-SCANHISTORY-011](../operations/01-sessiya.md#cr-scanhistory-011) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** rezka_master#1 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-SCANHISTORY-012

[CR-SCANHISTORY-012](../operations/01-sessiya.md#cr-scanhistory-012) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 Cut Start, Merge yoki yangi kirimli Resume orqali Waiting rulonni olgan. Target apparat doiradan tashqarida.

**When** rezka_master#2 kartadagi skan ro‘yxatini yangidan ochadi.

**Then** History uchun scope qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-006

[CR-RETURN-006](../operations/01-sessiya.md#cr-return-006) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Actor ref boshqa.

**When** rezka_master#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Session yoki claim egasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-007

[CR-RETURN-007](../operations/01-sessiya.md#cr-return-007) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Actor ref boshqa.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Session yoki claim egasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-008

[CR-RETURN-008](../operations/01-sessiya.md#cr-return-008) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Actor ref boshqa.

**When** rezka_master#2 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Session yoki claim egasi mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-009

[CR-RETURN-009](../operations/01-sessiya.md#cr-return-009) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [F2](../inconsistencies/README.md#f2) · [Q3](../open-questions/README.md#q3)

**Given** rezka_master#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Master yangi claimni o‘zi qaytarmoqchi. Legacy ishonchli checkpoint ham mavjud emas.

**When** rezka_master#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q3). Tekshiriladigan kod natijasi — Kvitansiya va Start checkpointi ikkalasi ham yaratilmaydi. Return uchun qayta tiklanadigan nusxa yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-010

[CR-RETURN-010](../operations/01-sessiya.md#cr-return-010) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Birinchi claim A1 da. aparatchi#2 vaqtinchalik pauzadan Resume qildi, endi sessiya aparatchi#2 da.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-011

[CR-RETURN-011](../operations/01-sessiya.md#cr-return-011) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Birinchi claim A1 da. rezka_master#1 vaqtinchalik pauzadan Resume qildi, endi sessiya rezka_master#1 da.

**When** aparatchi#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-012

[CR-RETURN-012](../operations/01-sessiya.md#cr-return-012) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#2 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Birinchi claim A1 da. aparatchi#2 vaqtinchalik pauzadan Resume qildi, endi sessiya aparatchi#2 da.

**When** aparatchi#2 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-013

[CR-RETURN-013](../operations/01-sessiya.md#cr-return-013) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → rezka_master#1 · [Q4](../open-questions/README.md#q4)

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. Birinchi claim A1 da. rezka_master#1 vaqtinchalik pauzadan Resume qildi, endi sessiya rezka_master#1 da.

**When** rezka_master#1 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Biznes qarori ochiq (Q4). Tekshiriladigan kod natijasi — Hech biri bir vaqtning o‘zida session va saqlangan claim egasi emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-014

[CR-RETURN-014](../operations/01-sessiya.md#cr-return-014) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. aparatchi#2 Merge qo‘shgan. aparatchi#3 hech bir claim egasi emas.

**When** aparatchi#3 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Begona xodimga ishlatilmagan rulon ham berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A3 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RETURN-015

[CR-RETURN-015](../operations/01-sessiya.md#cr-return-015) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2

**Given** aparatchi#1 Start yoki Merge qilgan. Ish faol. Qaytarish uchun haqiqiy sarf bo‘lmasligi kerak. rezka_master#1 Merge qo‘shgan. aparatchi#2 hech bir claim egasi emas.

**When** aparatchi#2 aniq stage, batch, session_id va token bilan return qiladi.

**Then** Begona xodimga ishlatilmagan rulon ham berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REOPEN-005

[CR-REOPEN-005](../operations/01-sessiya.md#cr-reopen-005) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut, mos biriktirish.

**When** aparatchi#1 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** prepare manba rolini qabul qiladi. Token yangidan so‘ragan shaxsga bog‘langan. Bog‘langan yangi paused sessiya aparatchi#1 nomidan. Tarixiy session, report va output rezka_master#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** A1 · **Avval** tarixiy yakun R1 · **Keyin** eski yakun R1, yangi continuation A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REOPEN-006

[CR-REOPEN-006](../operations/01-sessiya.md#cr-reopen-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut, mos biriktirish.

**When** rezka_master#2 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** prepare manba rolini qabul qiladi. Token yangidan so‘ragan shaxsga bog‘langan. Bog‘langan yangi paused sessiya rezka_master#2 nomidan. Tarixiy session, report va output rezka_master#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** R2 · **Avval** tarixiy yakun R1 · **Keyin** eski yakun R1, yangi continuation R2.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REOPEN-007

[CR-REOPEN-007](../operations/01-sessiya.md#cr-reopen-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Birinchi xodim preview olgan. Ikkinchisi o‘z preview’ini olmaydi.

**When** aparatchi#2 birinchi xodim tokenini ishlatadi.

**Then** Auth actor fingerprintga kiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** tarixiy yakun A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REOPEN-008

[CR-REOPEN-008](../operations/01-sessiya.md#cr-reopen-008) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Birinchi xodim preview olgan. Ikkinchisi o‘z preview’ini olmaydi.

**When** rezka_master#1 birinchi xodim tokenini ishlatadi.

**Then** Auth actor fingerprintga kiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** tarixiy yakun A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REOPEN-009

[CR-REOPEN-009](../operations/01-sessiya.md#cr-reopen-009) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Birinchi xodim preview olgan. Ikkinchisi o‘z preview’ini olmaydi.

**When** aparatchi#1 birinchi xodim tokenini ishlatadi.

**Then** Auth actor fingerprintga kiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** tarixiy yakun R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REOPEN-010

[CR-REOPEN-010](../operations/01-sessiya.md#cr-reopen-010) · P0 · PARTIALLY_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Cut. Birinchi xodim preview olgan. Ikkinchisi o‘z preview’ini olmaydi.

**When** rezka_master#2 birinchi xodim tokenini ishlatadi.

**Then** Auth actor fingerprintga kiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** tarixiy yakun R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-REOPEN-013

[CR-REOPEN-013](../operations/01-sessiya.md#cr-reopen-013) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1

**Given** aparatchi#1 tomonidan Complete. Bosma uchun order, laminatsiya yoki Cut uchun oxirgi chegaradagi aniq batch tanlanadi. Laminatsiya outputi allaqachon A2 tomonidan pastki bosqichga olingan.

**When** aparatchi#1 preview oladi va aynan o‘ziga berilgan target bilan Reopen qiladi.

**Then** Berilgan shartlarda ruxsat. Mavjud downstream ish tortib olinmaydi. Faqat source input bo‘yicha davom. Bog‘langan yangi paused sessiya aparatchi#1 nomidan. Tarixiy session, report va output aparatchi#1 da. O‘ziga tegishli manbalar shartli qayta bandlanadi, zarur bo‘lsa consumption_reversed yoziladi. Qaytgan ishni alohida Resume yoki boshlashdan ilgari Reclose.

**Amal ijrochisi** A1 · **Avval** tarixiy yakun A1, downstream A2 · **Keyin** eski yakun A1, yangi continuation A1.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-004

[CR-RECLOSE-004](../operations/01-sessiya.md#cr-reclose-004) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. Xodim o‘zgargan.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Reclose role va ref bo‘yicha yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-005

[CR-RECLOSE-005](../operations/01-sessiya.md#cr-reclose-005) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. Xodim o‘zgargan.

**When** rezka_master#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Reclose role va ref bo‘yicha yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-006

[CR-RECLOSE-006](../operations/01-sessiya.md#cr-reclose-006) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. Xodim o‘zgargan.

**When** rezka_master#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Reclose role va ref bo‘yicha yopiq. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-009

[CR-RECLOSE-009](../operations/01-sessiya.md#cr-reclose-009) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. aparatchi#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-010

[CR-RECLOSE-010](../operations/01-sessiya.md#cr-reclose-010) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. rezka_master#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-011

[CR-RECLOSE-011](../operations/01-sessiya.md#cr-reclose-011) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. aparatchi#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-012

[CR-RECLOSE-012](../operations/01-sessiya.md#cr-reclose-012) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#1

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. rezka_master#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R2, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-013

[CR-RECLOSE-013](../operations/01-sessiya.md#cr-reclose-013) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. aparatchi#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#3 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A3 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-014

[CR-RECLOSE-014](../operations/01-sessiya.md#cr-reclose-014) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → rezka_master#1

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. aparatchi#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A2, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-015

[CR-RECLOSE-015](../operations/01-sessiya.md#cr-reclose-015) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. rezka_master#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-016

[CR-RECLOSE-016](../operations/01-sessiya.md#cr-reclose-016) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → rezka_master#2

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u aparatchi#1. rezka_master#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1, tarix A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-017

[CR-RECLOSE-017](../operations/01-sessiya.md#cr-reclose-017) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → aparatchi#2

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. aparatchi#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-018

[CR-RECLOSE-018](../operations/01-sessiya.md#cr-reclose-018) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#2

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. aparatchi#1 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#2 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya A1, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-019

[CR-RECLOSE-019](../operations/01-sessiya.md#cr-reclose-019) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → aparatchi#1

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. rezka_master#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** aparatchi#1 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R2, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-RECLOSE-020

[CR-RECLOSE-020](../operations/01-sessiya.md#cr-reclose-020) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#3

**Given** Qayta ochilgan davom dastlab paused. Qayta ochgan shaxs yangi sessiya egasi. Agar alohida ko‘rsatilmasa u rezka_master#1. rezka_master#2 ishni davom ettirdi. Keyin qayta to‘xtatildi.

**When** rezka_master#3 shu session, bosqich va token bilan qayta yopadi.

**Then** Eski token ishlamaydi. Avvalgi egaga qaytish ham ish boshlanganini bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R3 · **Avval** sessiya R2, tarix R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-004

[CR-FINISH-004](../operations/01-sessiya.md#cr-finish-004) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#2 Resume qilmasdan boshqa ishchining ochiq ishini yakunlamoqda.

**When** aparatchi#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Yangi natija ijrochi bilan tuziladi. Oddiy output yo‘lida teng ref sharti topilmadi. Mahalliy sessiya, batchlar va progress aparatchi#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** yangi ijro A2, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-005

[CR-FINISH-005](../operations/01-sessiya.md#cr-finish-005) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#1 Resume qilmasdan boshqa ishchining ochiq ishini yakunlamoqda.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Yangi natija ijrochi bilan tuziladi. Oddiy output yo‘lida teng ref sharti topilmadi. Mahalliy sessiya, batchlar va progress rezka_master#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** yangi ijro R1, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-006

[CR-FINISH-006](../operations/01-sessiya.md#cr-finish-006) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#1 Resume qilmasdan boshqa ishchining ochiq ishini yakunlamoqda.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Yangi natija ijrochi bilan tuziladi. Oddiy output yo‘lida teng ref sharti topilmadi. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-007

[CR-FINISH-007](../operations/01-sessiya.md#cr-finish-007) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#2 Resume qilmasdan boshqa ishchining ochiq ishini yakunlamoqda.

**When** rezka_master#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Yangi natija ijrochi bilan tuziladi. Oddiy output yo‘lida teng ref sharti topilmadi. Mahalliy sessiya, batchlar va progress rezka_master#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** yangi ijro R2, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-008

[CR-FINISH-008](../operations/01-sessiya.md#cr-finish-008) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#2 oddiy Resume qilib olgan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#2, yakunlashni aparatchi#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya A2, tarix A1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-009

[CR-FINISH-009](../operations/01-sessiya.md#cr-finish-009) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#1 oddiy Resume qilib olgan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#1, yakunlashni aparatchi#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya R1, tarix A1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-010

[CR-FINISH-010](../operations/01-sessiya.md#cr-finish-010) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#1 oddiy Resume qilib olgan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#1, yakunlashni rezka_master#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R1 · **Avval** sessiya A1, tarix R1 · **Keyin** yangi ijro R1, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-011

[CR-FINISH-011](../operations/01-sessiya.md#cr-finish-011) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#2 oddiy Resume qilib olgan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#2, yakunlashni rezka_master#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R1 · **Avval** sessiya R2, tarix R1 · **Keyin** yangi ijro R1, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-012

[CR-FINISH-012](../operations/01-sessiya.md#cr-finish-012) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#3 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#2 oddiy Resume qilib olgan.

**When** aparatchi#3 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#2, yakunlashni aparatchi#3 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#3 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A3 · **Avval** sessiya A2, tarix A1 · **Keyin** yangi ijro A3, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-013

[CR-FINISH-013](../operations/01-sessiya.md#cr-finish-013) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#2 oddiy Resume qilib olgan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#2, yakunlashni rezka_master#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R1 · **Avval** sessiya A2, tarix A1 · **Keyin** yangi ijro R1, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-014

[CR-FINISH-014](../operations/01-sessiya.md#cr-finish-014) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#2 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#1 oddiy Resume qilib olgan.

**When** aparatchi#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#1, yakunlashni aparatchi#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A2 · **Avval** sessiya R1, tarix A1 · **Keyin** yangi ijro A2, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-015

[CR-FINISH-015](../operations/01-sessiya.md#cr-finish-015) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → rezka_master#2 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#1 oddiy Resume qilib olgan.

**When** rezka_master#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#1, yakunlashni rezka_master#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R2 · **Avval** sessiya R1, tarix A1 · **Keyin** yangi ijro R2, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-016

[CR-FINISH-016](../operations/01-sessiya.md#cr-finish-016) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → aparatchi#2 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#1 oddiy Resume qilib olgan.

**When** aparatchi#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#1, yakunlashni aparatchi#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A2 · **Avval** sessiya A1, tarix R1 · **Keyin** yangi ijro A2, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-017

[CR-FINISH-017](../operations/01-sessiya.md#cr-finish-017) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#2 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. aparatchi#1 oddiy Resume qilib olgan.

**When** rezka_master#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator aparatchi#1, yakunlashni rezka_master#2 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#2 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R2 · **Avval** sessiya A1, tarix R1 · **Keyin** yangi ijro R2, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-018

[CR-FINISH-018](../operations/01-sessiya.md#cr-finish-018) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#2 oddiy Resume qilib olgan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#2, yakunlashni aparatchi#1 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress aparatchi#1 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** A1 · **Avval** sessiya R2, tarix R1 · **Keyin** yangi ijro A1, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-019

[CR-FINISH-019](../operations/01-sessiya.md#cr-finish-019) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#3 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Cut. rezka_master#2 oddiy Resume qilib olgan.

**When** rezka_master#3 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Hozirgi operator rezka_master#2, yakunlashni rezka_master#3 bajarmoqda. Oldingi WIP tarixini almashtirmaslik muhim. Mahalliy sessiya, batchlar va progress rezka_master#3 ijrosi bilan qayd qilinadi. Kirim sarfi va qoldiqlar bog‘lanadi. Umumiy yakun qolgan WIP, parallel uskuna va oldingi bosqich holatiga bog‘liq. Keyingi bosqich Waiting WIPni oladi. Yakuniy mahsulot qabulga yoki mos Reopen tekshiruviga o‘tadi.

**Amal ijrochisi** R3 · **Avval** sessiya R2, tarix R1 · **Keyin** yangi ijro R3, eski output saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-020

[CR-FINISH-020](../operations/01-sessiya.md#cr-finish-020) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#1 · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-021

[CR-FINISH-021](../operations/01-sessiya.md#cr-finish-021) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** aparatchi#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-022

[CR-FINISH-022](../operations/01-sessiya.md#cr-finish-022) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q38](../open-questions/README.md#q38)

**Given** aparatchi#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-023

[CR-FINISH-023](../operations/01-sessiya.md#cr-finish-023) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** aparatchi#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-024

[CR-FINISH-024](../operations/01-sessiya.md#cr-finish-024) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** rezka_master#1 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-FINISH-025

[CR-FINISH-025](../operations/01-sessiya.md#cr-finish-025) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q38](../open-questions/README.md#q38)

**Given** rezka_master#1 ning faol ishida majburiy metrikalar, mos WIP, chiqindi va bosqich ma’lum. Ish allaqachon completed, yangi sessiya ochilmagan.

**When** rezka_master#2 Complete va to‘liq normal hisobot yuboradi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Yana Complete uchun o‘tish yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** sessiya R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-002

[CR-PREFLIGHT-002](../operations/01-sessiya.md#cr-preflight-002) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** aparatchi#2 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-003

[CR-PREFLIGHT-003](../operations/01-sessiya.md#cr-preflight-003) · P1 · NOT_COVERED · aparatchi#1 → brigader#1 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** brigader#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-004

[CR-PREFLIGHT-004](../operations/01-sessiya.md#cr-preflight-004) · P1 · NOT_COVERED · aparatchi#1 → admin#1 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** admin#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-005

[CR-PREFLIGHT-005](../operations/01-sessiya.md#cr-preflight-005) · P1 · NOT_COVERED · brigader#1 → aparatchi#1 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** aparatchi#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-006

[CR-PREFLIGHT-006](../operations/01-sessiya.md#cr-preflight-006) · P1 · NOT_COVERED · admin#1 → aparatchi#1 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** aparatchi#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-007

[CR-PREFLIGHT-007](../operations/01-sessiya.md#cr-preflight-007) · P1 · NOT_COVERED · brigader#1 → admin#1 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** admin#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-008

[CR-PREFLIGHT-008](../operations/01-sessiya.md#cr-preflight-008) · P1 · NOT_COVERED · admin#1 → brigader#1 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** brigader#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-009

[CR-PREFLIGHT-009](../operations/01-sessiya.md#cr-preflight-009) · P1 · NOT_COVERED · brigader#1 → brigader#1 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** brigader#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-010

[CR-PREFLIGHT-010](../operations/01-sessiya.md#cr-preflight-010) · P1 · NOT_COVERED · brigader#1 → brigader#2 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** brigader#2 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-011

[CR-PREFLIGHT-011](../operations/01-sessiya.md#cr-preflight-011) · P1 · NOT_COVERED · admin#1 → admin#1 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** admin#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-012

[CR-PREFLIGHT-012](../operations/01-sessiya.md#cr-preflight-012) · P1 · NOT_COVERED · admin#1 → admin#2 · [Q5](../open-questions/README.md#q5)

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Joriy actor endpoint uchun vakolatli.

**When** admin#2 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q5). Tekshiriladigan kod natijasi — Saqlangan hold.actor va so‘rovchi tengligi talab qilinmaydi. UI’dagi ishchi menyusi alohida. Hold Passed → Running, revision oshadi va yangi actor yoziladi. Navbat joyi va fizik material saqlanadi. Ish sessiyasi hali yo‘q. Passed bo‘lgach Start yoki Running bo‘lganda failed/cancel.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-013

[CR-PREFLIGHT-013](../operations/01-sessiya.md#cr-preflight-013) · P1 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q38](../open-questions/README.md#q38)

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. R sinovga aralashadi.

**When** rezka_master#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** Biznes qarori ochiq (Q38). Tekshiriladigan kod natijasi — Rol yo‘li va bosma apparat mos kelmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-015

[CR-PREFLIGHT-015](../operations/01-sessiya.md#cr-preflight-015) · P1 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1

**Given** Bosma buyurtmasini aparatchi#1 sinovga olgan. Hold Running, order faol. A2 Passed → Running → Passed siklini tugatgan.

**When** A1 dastlabki revision bilan reopen so‘raydi.

**Then** Revision bir sikl eskirgan, yangi qaror yozilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-016

[CR-PREFLIGHT-016](../operations/01-sessiya.md#cr-preflight-016) · P1 · NOT_COVERED · admin#1 → rezka_master#1

**Given** Bosma buyurtmasini admin#1 sinovga olgan. Hold Running, order faol. Bosma sinovini rahbar ochgan.

**When** rezka_master#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** R uchun Cut doirasi Bosma sinoviga o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.

### CR-PREFLIGHT-017

[CR-PREFLIGHT-017](../operations/01-sessiya.md#cr-preflight-017) · P1 · NOT_COVERED · brigader#1 → rezka_master#1

**Given** Bosma buyurtmasini brigader#1 sinovga olgan. Hold Running, order faol. Bosma sinovini rahbar ochgan.

**When** rezka_master#1 hold_id va revision bilan passed qiladi, so‘ng yaroqli revision bilan reopen so‘raydi.

**Then** R uchun Cut doirasi Bosma sinoviga o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · session_id, stage_node_id, canonical apparatus, worker_role/ref, revision, status, progress va material.
