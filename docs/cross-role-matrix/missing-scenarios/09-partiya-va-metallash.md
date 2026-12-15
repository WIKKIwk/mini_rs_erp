# Partiya va metallash bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-BATCH-006

[CR-BATCH-006](../operations/09-partiya-va-metallash.md#cr-batch-006) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Egasining active batch i mavjud.

**When** material_taminotchi#1 o‘z profilida batch ochadi.

**Then** BatchAlreadyActive. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-007

[CR-BATCH-007](../operations/09-partiya-va-metallash.md#cr-batch-007) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Egasining active batch i mavjud.

**When** tayyorlov_masteri#1 o‘z profilida batch ochadi.

**Then** BatchAlreadyActive. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-008

[CR-BATCH-008](../operations/09-partiya-va-metallash.md#cr-batch-008) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Egasining active batch i mavjud.

**When** brigader#1 o‘z profilida batch ochadi.

**Then** BatchAlreadyActive. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-009

[CR-BATCH-009](../operations/09-partiya-va-metallash.md#cr-batch-009) · P0 · PARTIALLY_COVERED · admin#1 → admin#1

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Egasining active batch i mavjud.

**When** admin#1 o‘z profilida batch ochadi.

**Then** BatchAlreadyActive. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-010

[CR-BATCH-010](../operations/09-partiya-va-metallash.md#cr-batch-010) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, material_taminotchi#2 da mos cycle yo‘q.

**When** material_taminotchi#2 material_taminotchi#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-011

[CR-BATCH-011](../operations/09-partiya-va-metallash.md#cr-batch-011) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, tayyorlov_masteri#1 da mos cycle yo‘q.

**When** tayyorlov_masteri#1 material_taminotchi#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-012

[CR-BATCH-012](../operations/09-partiya-va-metallash.md#cr-batch-012) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, admin#1 da mos cycle yo‘q.

**When** admin#1 material_taminotchi#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-013

[CR-BATCH-013](../operations/09-partiya-va-metallash.md#cr-batch-013) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, brigader#1 da mos cycle yo‘q.

**When** brigader#1 material_taminotchi#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-014

[CR-BATCH-014](../operations/09-partiya-va-metallash.md#cr-batch-014) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, material_taminotchi#1 da mos cycle yo‘q.

**When** material_taminotchi#1 tayyorlov_masteri#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-015

[CR-BATCH-015](../operations/09-partiya-va-metallash.md#cr-batch-015) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, tayyorlov_masteri#2 da mos cycle yo‘q.

**When** tayyorlov_masteri#2 tayyorlov_masteri#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-016

[CR-BATCH-016](../operations/09-partiya-va-metallash.md#cr-batch-016) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → admin#1

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, admin#1 da mos cycle yo‘q.

**When** admin#1 tayyorlov_masteri#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-017

[CR-BATCH-017](../operations/09-partiya-va-metallash.md#cr-batch-017) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → brigader#1

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, brigader#1 da mos cycle yo‘q.

**When** brigader#1 tayyorlov_masteri#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-018

[CR-BATCH-018](../operations/09-partiya-va-metallash.md#cr-batch-018) · P0 · PARTIALLY_COVERED · admin#1 → material_taminotchi#1

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, material_taminotchi#1 da mos cycle yo‘q.

**When** material_taminotchi#1 admin#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-019

[CR-BATCH-019](../operations/09-partiya-va-metallash.md#cr-batch-019) · P0 · PARTIALLY_COVERED · admin#1 → tayyorlov_masteri#1

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, tayyorlov_masteri#1 da mos cycle yo‘q.

**When** tayyorlov_masteri#1 admin#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-020

[CR-BATCH-020](../operations/09-partiya-va-metallash.md#cr-batch-020) · P0 · PARTIALLY_COVERED · admin#1 → admin#2

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, admin#2 da mos cycle yo‘q.

**When** admin#2 admin#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-021

[CR-BATCH-021](../operations/09-partiya-va-metallash.md#cr-batch-021) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1

**Given** admin#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, brigader#1 da mos cycle yo‘q.

**When** brigader#1 admin#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-022

[CR-BATCH-022](../operations/09-partiya-va-metallash.md#cr-batch-022) · P0 · PARTIALLY_COVERED · brigader#1 → material_taminotchi#1

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, material_taminotchi#1 da mos cycle yo‘q.

**When** material_taminotchi#1 brigader#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-023

[CR-BATCH-023](../operations/09-partiya-va-metallash.md#cr-batch-023) · P0 · PARTIALLY_COVERED · brigader#1 → tayyorlov_masteri#1

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, tayyorlov_masteri#1 da mos cycle yo‘q.

**When** tayyorlov_masteri#1 brigader#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-024

[CR-BATCH-024](../operations/09-partiya-va-metallash.md#cr-batch-024) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, admin#1 da mos cycle yo‘q.

**When** admin#1 brigader#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-025

[CR-BATCH-025](../operations/09-partiya-va-metallash.md#cr-batch-025) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#2

**Given** brigader#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Boshqa actorning faol batch_id si, brigader#2 da mos cycle yo‘q.

**When** brigader#2 brigader#1 ning batch_id si bilan update qiladi.

**Then** Boshqa owner state ni o‘z profilidan davom ettirib bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-026

[CR-BATCH-026](../operations/09-partiya-va-metallash.md#cr-batch-026) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. O‘z katalogi va manziliga ruxsat, boshqa ref da active yo‘q.

**When** material_taminotchi#2 o‘z profilida batch ochadi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Oldingi owner ning sikli to‘siq emas. Faol cycle yoziladi. Tare, item, o‘lchov va order_assignment shu egaga bog‘liq. Ustidan ikkinchi start o‘tmaydi. O‘z state ini qayta olib print yoki versiyali update yuborish.

**Amal ijrochisi** P2 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal P2.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-027

[CR-BATCH-027](../operations/09-partiya-va-metallash.md#cr-batch-027) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. O‘z katalogi va manziliga ruxsat, boshqa ref da active yo‘q.

**When** tayyorlov_masteri#2 o‘z profilida batch ochadi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Oldingi owner ning sikli to‘siq emas. Faol cycle yoziladi. Tare, item, o‘lchov va order_assignment shu egaga bog‘liq. Ustidan ikkinchi start o‘tmaydi. O‘z state ini qayta olib print yoki versiyali update yuborish.

**Amal ijrochisi** T2 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal T2.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-028

[CR-BATCH-028](../operations/09-partiya-va-metallash.md#cr-batch-028) · P0 · NOT_COVERED · material_taminotchi#1 → aparatchi#1

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Oddiy operator yoki ishchi, alohida batch vakolati yo‘q.

**When** aparatchi#1 o‘z profilida batch ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-029

[CR-BATCH-029](../operations/09-partiya-va-metallash.md#cr-batch-029) · P0 · NOT_COVERED · material_taminotchi#1 → rezka_master#1

**Given** material_taminotchi#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Oddiy operator yoki ishchi, alohida batch vakolati yo‘q.

**When** rezka_master#1 o‘z profilida batch ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-BATCH-030

[CR-BATCH-030](../operations/09-partiya-va-metallash.md#cr-batch-030) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_masteri#1 ga aloqador kirim uchun item, uzunlik, ombor va partiya konteksti bor. Oddiy operator yoki ishchi, alohida batch vakolati yo‘q.

**When** tayyorlov_ishchisi#1 o‘z profilida batch ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-002

[CR-PRINT-002](../operations/09-partiya-va-metallash.md#cr-print-002) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** material_taminotchi#2 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-003

[CR-PRINT-003](../operations/09-partiya-va-metallash.md#cr-print-003) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-004

[CR-PRINT-004](../operations/09-partiya-va-metallash.md#cr-print-004) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** admin#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-005

[CR-PRINT-005](../operations/09-partiya-va-metallash.md#cr-print-005) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** brigader#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-006

[CR-PRINT-006](../operations/09-partiya-va-metallash.md#cr-print-006) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-007

[CR-PRINT-007](../operations/09-partiya-va-metallash.md#cr-print-007) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** tayyorlov_masteri#2 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-008

[CR-PRINT-008](../operations/09-partiya-va-metallash.md#cr-print-008) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → admin#1

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** admin#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-009

[CR-PRINT-009](../operations/09-partiya-va-metallash.md#cr-print-009) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → brigader#1

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** brigader#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-010

[CR-PRINT-010](../operations/09-partiya-va-metallash.md#cr-print-010) · P0 · PARTIALLY_COVERED · admin#1 → material_taminotchi#1

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-011

[CR-PRINT-011](../operations/09-partiya-va-metallash.md#cr-print-011) · P0 · PARTIALLY_COVERED · admin#1 → tayyorlov_masteri#1

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-012

[CR-PRINT-012](../operations/09-partiya-va-metallash.md#cr-print-012) · P0 · PARTIALLY_COVERED · admin#1 → admin#2

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** admin#2 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-013

[CR-PRINT-013](../operations/09-partiya-va-metallash.md#cr-print-013) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** brigader#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-014

[CR-PRINT-014](../operations/09-partiya-va-metallash.md#cr-print-014) · P0 · PARTIALLY_COVERED · brigader#1 → material_taminotchi#1

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-015

[CR-PRINT-015](../operations/09-partiya-va-metallash.md#cr-print-015) · P0 · PARTIALLY_COVERED · brigader#1 → tayyorlov_masteri#1

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-016

[CR-PRINT-016](../operations/09-partiya-va-metallash.md#cr-print-016) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** admin#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-017

[CR-PRINT-017](../operations/09-partiya-va-metallash.md#cr-print-017) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#2

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Birinchi profil prepare olgan, boshqa profilning mos faol batch i yo‘q.

**When** brigader#2 chop yoki client-print tasdig‘ini yuboradi.

**Then** Material receipt joriy owner dan yechiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-018

[CR-PRINT-018](../operations/09-partiya-va-metallash.md#cr-print-018) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Item, revision yoki warehouse avvalgidek emas.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Chop boshlanmasidan oldin conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-019

[CR-PRINT-019](../operations/09-partiya-va-metallash.md#cr-print-019) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Item, revision yoki warehouse avvalgidek emas.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Chop boshlanmasidan oldin conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-PRINT-020

[CR-PRINT-020](../operations/09-partiya-va-metallash.md#cr-print-020) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Prepare dan so‘ng joriy owner o‘zgarmadi.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Tasdiq qayta kontekstni tekshiradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-021

[CR-PRINT-021](../operations/09-partiya-va-metallash.md#cr-print-021) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Prepare dan so‘ng joriy owner o‘zgarmadi.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Tasdiq qayta kontekstni tekshiradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-022

[CR-PRINT-022](../operations/09-partiya-va-metallash.md#cr-print-022) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Chop davomida ayni egadan stop keldi.

**When** material_taminotchi#1 aynan shu batchni to‘xtatadi.

**Then** Avval chop tugaydi, keyin mos partiya yopiladi. active=false va history. Stale kontekst yangi batchni yopmasin. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-023

[CR-PRINT-023](../operations/09-partiya-va-metallash.md#cr-print-023) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Chop davomida ayni egadan stop keldi.

**When** tayyorlov_masteri#1 aynan shu batchni to‘xtatadi.

**Then** Avval chop tugaydi, keyin mos partiya yopiladi. active=false va history. Stale kontekst yangi batchni yopmasin. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-024

[CR-PRINT-024](../operations/09-partiya-va-metallash.md#cr-print-024) · P0 · NOT_COVERED · material_taminotchi#1 → material_taminotchi#2 → material_taminotchi#1 · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Ikkinchi xodim o‘z siklini ochdi. Dastlabki actor asl cycle ga qaytdi.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-025

[CR-PRINT-025](../operations/09-partiya-va-metallash.md#cr-print-025) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 → tayyorlov_masteri#1 · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Ikkinchi xodim o‘z siklini ochdi. Dastlabki actor asl cycle ga qaytdi.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-026

[CR-PRINT-026](../operations/09-partiya-va-metallash.md#cr-print-026) · P0 · NOT_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 → material_taminotchi#1 · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Ikkinchi xodim o‘z siklini ochdi. Dastlabki actor asl cycle ga qaytdi.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-027

[CR-PRINT-027](../operations/09-partiya-va-metallash.md#cr-print-027) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1 · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Ikkinchi xodim o‘z siklini ochdi. Dastlabki actor asl cycle ga qaytdi.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Owner va context o‘zgarmasa eski profil o‘z ishini bajaradi. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-028

[CR-PRINT-028](../operations/09-partiya-va-metallash.md#cr-print-028) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 siklida bir nechta EPC li material kirimi rejalangan. Printer yoki receipt submit xatosi.

**When** material_taminotchi#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Xatoga qarab fail_batch va late error yo‘li. Bosilgan qog‘ozni DB rollback qaytara olmaydi. Xato qaytarilishi, aynan tegishli batch holati va qisman chop etilgan EPC lar yarashtirilsin. Ko‘r-ko‘rona qayta kirim qilinmasin. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal P1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-029

[CR-PRINT-029](../operations/09-partiya-va-metallash.md#cr-print-029) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 siklida bir nechta EPC li material kirimi rejalangan. Printer yoki receipt submit xatosi.

**When** tayyorlov_masteri#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Xatoga qarab fail_batch va late error yo‘li. Bosilgan qog‘ozni DB rollback qaytara olmaydi. Xato qaytarilishi, aynan tegishli batch holati va qisman chop etilgan EPC lar yarashtirilsin. Ko‘r-ko‘rona qayta kirim qilinmasin. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-030

[CR-PRINT-030](../operations/09-partiya-va-metallash.md#cr-print-030) · P0 · NOT_COVERED · admin#1 → admin#1 · [Q46](../open-questions/README.md#q46)

**Given** admin#1 siklida bir nechta EPC li material kirimi rejalangan. Admin yoki brigaderning o‘z profiliga ruxsatli faol batch mavjud bo‘lgan holat.

**When** admin#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Role/ref va batch revision birga tekshiriladi. Ruxsat yetmasa printerga topshiriq bormasligi kerak. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-PRINT-031

[CR-PRINT-031](../operations/09-partiya-va-metallash.md#cr-print-031) · P0 · NOT_COVERED · brigader#1 → brigader#1 · [Q46](../open-questions/README.md#q46)

**Given** brigader#1 siklida bir nechta EPC li material kirimi rejalangan. Admin yoki brigaderning o‘z profiliga ruxsatli faol batch mavjud bo‘lgan holat.

**When** brigader#1 chop yoki client-print tasdig‘ini yuboradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Role/ref va batch revision birga tekshiriladi. Ruxsat yetmasa printerga topshiriq bormasligi kerak. EPC bilan receipt va batch.prints qayd etiladi. Bir batchdagi qayd etilgan EPC ikkinchi marta tarixga qo‘shilmaydi. Aktiv holatni yangilash, tasdiqlangan barcode larni sanash va mos kontekst bilan Stop.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-QRIN-005

[CR-QRIN-005](../operations/09-partiya-va-metallash.md#cr-qrin-005) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. P yangi QR ni ishlab chiqarishga bog‘lashni boshlaydi. P1 ga kirim ombori, mos guruh va apparat berilgan. Holat available.

**When** material_taminotchi#1 barcode ni nomzodlarda qidiradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Ruxsatli omborda, berilgan guruh va order texnologiyasiga mos bo‘lsa barcode nomzod sifatida ko‘rinadi. Bu o‘qish assignment yaratmaydi. Dastlabki T kvitansiyasi qoladi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-QRIN-006

[CR-QRIN-006](../operations/09-partiya-va-metallash.md#cr-qrin-006) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#2 · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. P yangi QR ni ishlab chiqarishga bog‘lashni boshlaydi. P2 ayni guruh va apparatga ega, ammo T1 kirim qilgan ombor P2 doirasida yo‘q.

**When** material_taminotchi#2 barcode ni nomzodlarda qidiradi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — P2 nomzodlarida aynan shu barcode ko‘rinmaydi. GET bo‘sh ro‘yxat bilan tugashi mumkin. Yangi assignment va stock harakati yo‘q. P1 mos doirada shu barcode va original receiptni qayta tekshiradi.

**Amal ijrochisi** P2 · **Avval** kirim T1, ombor P2 doirasidan tashqari · **Keyin** asl kirim va ombor saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-QRIN-007

[CR-QRIN-007](../operations/09-partiya-va-metallash.md#cr-qrin-007) · P1 · NOT_COVERED · material_taminotchi#1 → aparatchi#1

**Given** material_taminotchi#1 bilan bog‘liq warehouse va yangi material tayyor. Direct GScale chop huquqi yo‘q. I job label uchun boshqa endpoint bor.

**When** aparatchi#1 partiyasiz kirimni chop qiladi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-QRIN-008

[CR-QRIN-008](../operations/09-partiya-va-metallash.md#cr-qrin-008) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_ishchisi#1

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. Direct GScale chop huquqi yo‘q. I job label uchun boshqa endpoint bor.

**When** tayyorlov_ishchisi#1 partiyasiz kirimni chop qiladi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-QRIN-009

[CR-QRIN-009](../operations/09-partiya-va-metallash.md#cr-qrin-009) · P1 · NOT_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 bilan bog‘liq warehouse va yangi material tayyor. P1 materialni ombor doirasida tayyorlagan. P2 o‘z hujjati bilan partiyasiz qabul qilmoqchi.

**When** material_taminotchi#2 partiyasiz kirimni chop qiladi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — P2 ning haqiqiy warehouse, katalog va chop ruxsati tekshiriladi. P1 nomiga yozilmaydi. Driver-first yo‘lida chop, keyin draft va submit. Hisobdagi actor va net miqdor tariхda saqlanadi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-QRIN-010

[CR-QRIN-010](../operations/09-partiya-va-metallash.md#cr-qrin-010) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1 · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. Qabul qiluvchi tayyorlov ombori va QR printer yo‘li tanlangan.

**When** tayyorlov_masteri#1 partiyasiz kirimni chop qiladi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Batchsiz kirimda ham yangi actor va mavjud manzil tekshiriladi. Bir master ikkinchisining fizik tasdig‘ini meros olmaydi. Driver-first yo‘lida chop, keyin draft va submit. Hisobdagi actor va net miqdor tariхda saqlanadi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-QRIN-011

[CR-QRIN-011](../operations/09-partiya-va-metallash.md#cr-qrin-011) · P1 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq warehouse va yangi material tayyor. Qabul qiluvchi tayyorlov ombori va QR printer yo‘li tanlangan.

**When** tayyorlov_masteri#2 partiyasiz kirimni chop qiladi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Batchsiz kirimda ham yangi actor va mavjud manzil tekshiriladi. Bir master ikkinchisining fizik tasdig‘ini meros olmaydi. Driver-first yo‘lida chop, keyin draft va submit. Hisobdagi actor va net miqdor tariхda saqlanadi. Qabul tomoni stock va EPC ni qayta o‘qiydi. Fizik printer holatini servis testi isbotlamaydi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METAL-002

[CR-METAL-002](../operations/09-partiya-va-metallash.md#cr-metal-002) · P1 · NOT_COVERED · metalayzer#1 → metalayzer#2 · [Q22](../open-questions/README.md#q22)

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Ikkala M ham biriktirilgan. Birinchisi belgiladi.

**When** metalayzer#2 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q22). Tekshiriladigan kod natijasi — Ikkinchi actor uchun owner predicate yo‘q, avvalgi flag bilan success. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M2 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal M2.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-METAL-003

[CR-METAL-003](../operations/09-partiya-va-metallash.md#cr-metal-003) · P1 · PARTIALLY_COVERED · metalayzer#1 → metalayzer#2

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. M2 boshqa omborda.

**When** metalayzer#2 skan qilib metallashni tasdiqlaydi.

**Then** Ombor to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M2 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-METAL-004

[CR-METAL-004](../operations/09-partiya-va-metallash.md#cr-metal-004) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → metalayzer#1 · [Q46](../open-questions/README.md#q46)

**Given** material_taminotchi#1 bilan bog‘liq barcode mavjud. Yangi barcode shu M omborida.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Stock musbat, consumed va deleted emas. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METAL-005

[CR-METAL-005](../operations/09-partiya-va-metallash.md#cr-metal-005) · P1 · PARTIALLY_COVERED · tayyorlov_masteri#1 → metalayzer#1 · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_masteri#1 bilan bog‘liq barcode mavjud. Yangi barcode shu M omborida.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Stock musbat, consumed va deleted emas. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METAL-006

[CR-METAL-006](../operations/09-partiya-va-metallash.md#cr-metal-006) · P1 · PARTIALLY_COVERED · homashyo_rezkachi#1 → metalayzer#1 · [Q46](../open-questions/README.md#q46)

**Given** homashyo_rezkachi#1 bilan bog‘liq barcode mavjud. Yangi barcode shu M omborida.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Stock musbat, consumed va deleted emas. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt H1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METAL-007

[CR-METAL-007](../operations/09-partiya-va-metallash.md#cr-metal-007) · P1 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → metalayzer#1 · [Q46](../open-questions/README.md#q46)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq barcode mavjud. Yangi barcode shu M omborida.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q46). Tekshiriladigan kod natijasi — Stock musbat, consumed va deleted emas. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt I1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METAL-008

[CR-METAL-008](../operations/09-partiya-va-metallash.md#cr-metal-008) · P1 · NOT_COVERED · aparatchi#1 → metalayzer#1 · [Q22](../open-questions/README.md#q22)

**Given** aparatchi#1 bilan bog‘liq barcode mavjud. Operator ishlatayotgan in_use, musbat kg.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q22). Tekshiriladigan kod natijasi — DB status ro‘yxati in_use ni alohida bloklamaydi. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METAL-009

[CR-METAL-009](../operations/09-partiya-va-metallash.md#cr-metal-009) · P1 · NOT_COVERED · rezka_master#1 → metalayzer#1 · [Q22](../open-questions/README.md#q22)

**Given** rezka_master#1 bilan bog‘liq barcode mavjud. Operator ishlatayotgan in_use, musbat kg.

**When** metalayzer#1 skan qilib metallashni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q22). Tekshiriladigan kod natijasi — DB status ro‘yxati in_use ni alohida bloklamaydi. Faqat is_metalayzer=true va birinchi o‘zgarish vaqti. QR, status, rezerv, kg va o‘lchov saqlanadi. Qayta skan flagni, tarix mos omborlarni ko‘rsatadi. P ishlatishdan avval stockni qayta o‘qiydi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-METAL-013

[CR-METAL-013](../operations/09-partiya-va-metallash.md#cr-metal-013) · P1 · PARTIALLY_COVERED · metalayzer#1 → material_taminotchi#1

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Boshqa rol flagni qo‘ymoqchi.

**When** material_taminotchi#1 skan qilib metallashni tasdiqlaydi.

**Then** Scan va complete M ga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-METAL-014

[CR-METAL-014](../operations/09-partiya-va-metallash.md#cr-metal-014) · P1 · PARTIALLY_COVERED · metalayzer#1 → aparatchi#1

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Boshqa rol flagni qo‘ymoqchi.

**When** aparatchi#1 skan qilib metallashni tasdiqlaydi.

**Then** Scan va complete M ga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.

### CR-METAL-015

[CR-METAL-015](../operations/09-partiya-va-metallash.md#cr-metal-015) · P1 · PARTIALLY_COVERED · metalayzer#1 → rezka_master#1

**Given** metalayzer#1 bilan bog‘liq barcode mavjud. Boshqa rol flagni qo‘ymoqchi.

**When** rezka_master#1 skan qilib metallashni tasdiqlaydi.

**Then** Scan va complete M ga tegishli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · actor, batch, revision, EPC, metallash va kirim qaydi.
