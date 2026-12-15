# Material topshirish bo‘yicha yetishmagan sinovlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

Har bir ID uchun manba, funksiya va yaqin assert tegishli operatsiya kartasida. Bir xil boshlang‘ich yozuvni alohida profillar bilan tiklang. Rad etilgan qadamdan oldingi va keyingi snapshotni solishtiring. Muvaffaqiyatda qayta o‘qing va boshqa profil ko‘rinishini tekshiring.

### CR-LINK-005

[CR-LINK-005](../operations/08-material-topshirish.md#cr-link-005) · P0 · PARTIALLY_COVERED · admin#1 → admin#2

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** admin#2 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-006

[CR-LINK-006](../operations/08-material-topshirish.md#cr-link-006) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** material_taminotchi#2 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-007

[CR-LINK-007](../operations/08-material-topshirish.md#cr-link-007) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** tayyorlov_masteri#2 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-008

[CR-LINK-008](../operations/08-material-topshirish.md#cr-link-008) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#2

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** brigader#2 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-009

[CR-LINK-009](../operations/08-material-topshirish.md#cr-link-009) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-010

[CR-LINK-010](../operations/08-material-topshirish.md#cr-link-010) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-011

[CR-LINK-011](../operations/08-material-topshirish.md#cr-link-011) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-012

[CR-LINK-012](../operations/08-material-topshirish.md#cr-link-012) · P0 · PARTIALLY_COVERED · admin#1 → material_taminotchi#1

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-013

[CR-LINK-013](../operations/08-material-topshirish.md#cr-link-013) · P0 · PARTIALLY_COVERED · brigader#1 → material_taminotchi#1

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-014

[CR-LINK-014](../operations/08-material-topshirish.md#cr-link-014) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Ikkala profil vakolatli, birinchisi shu barcode ni allaqachon bog‘lagan.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Bitta jismoniy manba ikki marta berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-015

[CR-LINK-015](../operations/08-material-topshirish.md#cr-link-015) · P0 · PARTIALLY_COVERED · admin#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-016

[CR-LINK-016](../operations/08-material-topshirish.md#cr-link-016) · P0 · PARTIALLY_COVERED · admin#1 → tayyorlov_masteri#1 · [Q45](../open-questions/README.md#q45)

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-017

[CR-LINK-017](../operations/08-material-topshirish.md#cr-link-017) · P0 · PARTIALLY_COVERED · admin#1 → werka#1 · [Q45](../open-questions/README.md#q45)

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** werka#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-018

[CR-LINK-018](../operations/08-material-topshirish.md#cr-link-018) · P0 · PARTIALLY_COVERED · brigader#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-019

[CR-LINK-019](../operations/08-material-topshirish.md#cr-link-019) · P0 · PARTIALLY_COVERED · brigader#1 → tayyorlov_masteri#1 · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-020

[CR-LINK-020](../operations/08-material-topshirish.md#cr-link-020) · P0 · PARTIALLY_COVERED · brigader#1 → werka#1 · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** werka#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-021

[CR-LINK-021](../operations/08-material-topshirish.md#cr-link-021) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → admin#1 · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-022

[CR-LINK-022](../operations/08-material-topshirish.md#cr-link-022) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1 · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-023

[CR-LINK-023](../operations/08-material-topshirish.md#cr-link-023) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → admin#1 · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-024

[CR-LINK-024](../operations/08-material-topshirish.md#cr-link-024) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → brigader#1 · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-025

[CR-LINK-025](../operations/08-material-topshirish.md#cr-link-025) · P0 · PARTIALLY_COVERED · werka#1 → admin#1 · [Q45](../open-questions/README.md#q45)

**Given** werka#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-026

[CR-LINK-026](../operations/08-material-topshirish.md#cr-link-026) · P0 · PARTIALLY_COVERED · werka#1 → brigader#1 · [Q45](../open-questions/README.md#q45)

**Given** werka#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-027

[CR-LINK-027](../operations/08-material-topshirish.md#cr-link-027) · P0 · PARTIALLY_COVERED · brigader#1 → brigader#1

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-028

[CR-LINK-028](../operations/08-material-topshirish.md#cr-link-028) · P0 · PARTIALLY_COVERED · admin#1 → brigader#1 · [Q45](../open-questions/README.md#q45)

**Given** admin#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** brigader#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-029

[CR-LINK-029](../operations/08-material-topshirish.md#cr-link-029) · P0 · PARTIALLY_COVERED · brigader#1 → admin#1 · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** admin#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-030

[CR-LINK-030](../operations/08-material-topshirish.md#cr-link-030) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-031

[CR-LINK-031](../operations/08-material-topshirish.md#cr-link-031) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Birinchi xodim order yoki bo‘sh lot tayyorladi. Bog‘lanish hali yo‘q.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi profil o‘z doirasida qayta tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-032

[CR-LINK-032](../operations/08-material-topshirish.md#cr-link-032) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Keng rulon, mas’uliyat va ombor mos.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biriktirishda en istisnosi bor, lekin needs_cutting bo‘lsa Start oldidan kesish kerak. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-033

[CR-LINK-033](../operations/08-material-topshirish.md#cr-link-033) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Laminatsiya uchun testdagi ruxsat etilgan en chegarasidan tashqari.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Hisoblangan chegarani va real enni tekshirish. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-034

[CR-LINK-034](../operations/08-material-topshirish.md#cr-link-034) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Standart bevosita POST, maxsus worker-material-use yo‘li chaqirilmaydi.

**When** aparatchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Operatorga assignment POST ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-035

[CR-LINK-035](../operations/08-material-topshirish.md#cr-link-035) · P0 · NOT_COVERED · material_taminotchi#1 → aparatchi#1

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Standart bevosita POST, maxsus worker-material-use yo‘li chaqirilmaydi.

**When** aparatchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Operatorga assignment POST ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-036

[CR-LINK-036](../operations/08-material-topshirish.md#cr-link-036) · P0 · NOT_COVERED · material_taminotchi#1 → rezka_master#1

**Given** material_taminotchi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Standart bevosita POST, maxsus worker-material-use yo‘li chaqirilmaydi.

**When** rezka_master#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Operatorga assignment POST ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-037

[CR-LINK-037](../operations/08-material-topshirish.md#cr-link-037) · P0 · NOT_COVERED · tayyorlov_masteri#1 → rezka_master#1

**Given** tayyorlov_masteri#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Standart bevosita POST, maxsus worker-material-use yo‘li chaqirilmaydi.

**When** rezka_master#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Operatorga assignment POST ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LINK-038

[CR-LINK-038](../operations/08-material-topshirish.md#cr-link-038) · P0 · PARTIALLY_COVERED · homashyo_rezkachi#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** homashyo_rezkachi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Oxirgi bosqichda olingan eligible bola yoki qayta ishlangan rulon.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Asl keng manba bilan almashtirilmaydi. Yangi barcode ning status va eni tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-039

[CR-LINK-039](../operations/08-material-topshirish.md#cr-link-039) · P0 · PARTIALLY_COVERED · tayyorlov_ishchisi#1 → tayyorlov_masteri#1 · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_ishchisi#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Oxirgi bosqichda olingan eligible bola yoki qayta ishlangan rulon.

**When** tayyorlov_masteri#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Asl keng manba bilan almashtirilmaydi. Yangi barcode ning status va eni tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LINK-040

[CR-LINK-040](../operations/08-material-topshirish.md#cr-link-040) · P0 · PARTIALLY_COVERED · metalayzer#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** metalayzer#1 dan o‘tgan order yoki available stock va bittadan barcode tayyor. Oxirgi bosqichda olingan eligible bola yoki qayta ishlangan rulon.

**When** material_taminotchi#1 POST bilan order-apparat bog‘lanishini yaratadi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Asl keng manba bilan almashtirilmaydi. Yangi barcode ning status va eni tekshiriladi. Stock lock va yagona barcode, assigned_by_role/ref, event. Hali iste’mol yo‘q. A/R start requirements yoki intake nomzodlarini tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-001

[CR-UNLINK-001](../operations/08-material-topshirish.md#cr-unlink-001) · P0 · NOT_COVERED · material_taminotchi#1 → material_taminotchi#1 · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-002

[CR-UNLINK-002](../operations/08-material-topshirish.md#cr-unlink-002) · P0 · NOT_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-003

[CR-UNLINK-003](../operations/08-material-topshirish.md#cr-unlink-003) · P0 · NOT_COVERED · material_taminotchi#1 → admin#1 · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-004

[CR-UNLINK-004](../operations/08-material-topshirish.md#cr-unlink-004) · P0 · NOT_COVERED · material_taminotchi#1 → brigader#1 · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-005

[CR-UNLINK-005](../operations/08-material-topshirish.md#cr-unlink-005) · P0 · NOT_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-006

[CR-UNLINK-006](../operations/08-material-topshirish.md#cr-unlink-006) · P0 · NOT_COVERED · admin#1 → material_taminotchi#1 · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-007

[CR-UNLINK-007](../operations/08-material-topshirish.md#cr-unlink-007) · P0 · NOT_COVERED · admin#1 → admin#1 · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-008

[CR-UNLINK-008](../operations/08-material-topshirish.md#cr-unlink-008) · P0 · NOT_COVERED · admin#1 → admin#2 · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-009

[CR-UNLINK-009](../operations/08-material-topshirish.md#cr-unlink-009) · P0 · NOT_COVERED · admin#1 → brigader#1 · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-010

[CR-UNLINK-010](../operations/08-material-topshirish.md#cr-unlink-010) · P0 · NOT_COVERED · admin#1 → tayyorlov_masteri#1 · [Q19](../open-questions/README.md#q19)

**Given** admin#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-011

[CR-UNLINK-011](../operations/08-material-topshirish.md#cr-unlink-011) · P0 · NOT_COVERED · brigader#1 → material_taminotchi#1 · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-012

[CR-UNLINK-012](../operations/08-material-topshirish.md#cr-unlink-012) · P0 · NOT_COVERED · brigader#1 → admin#1 · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-013

[CR-UNLINK-013](../operations/08-material-topshirish.md#cr-unlink-013) · P0 · NOT_COVERED · brigader#1 → brigader#1 · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-014

[CR-UNLINK-014](../operations/08-material-topshirish.md#cr-unlink-014) · P0 · NOT_COVERED · brigader#1 → brigader#2 · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-015

[CR-UNLINK-015](../operations/08-material-topshirish.md#cr-unlink-015) · P0 · NOT_COVERED · brigader#1 → tayyorlov_masteri#1 · [Q19](../open-questions/README.md#q19)

**Given** brigader#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-016

[CR-UNLINK-016](../operations/08-material-topshirish.md#cr-unlink-016) · P0 · NOT_COVERED · tayyorlov_masteri#1 → material_taminotchi#1 · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-017

[CR-UNLINK-017](../operations/08-material-topshirish.md#cr-unlink-017) · P0 · NOT_COVERED · tayyorlov_masteri#1 → admin#1 · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** admin#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-018

[CR-UNLINK-018](../operations/08-material-topshirish.md#cr-unlink-018) · P0 · NOT_COVERED · tayyorlov_masteri#1 → brigader#1 · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-019

[CR-UNLINK-019](../operations/08-material-topshirish.md#cr-unlink-019) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#1 · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-020

[CR-UNLINK-020](../operations/08-material-topshirish.md#cr-unlink-020) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. Ulash egasi va so‘rovchini majburiy tenglashtiruvchi predicate yo‘q. Stock available.

**When** tayyorlov_masteri#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Scope va status mosligi muhim. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-021

[CR-UNLINK-021](../operations/08-material-topshirish.md#cr-unlink-021) · P0 · NOT_COVERED · tayyorlov_masteri#1 → tayyorlov_masteri#2 · [F5](../inconsistencies/README.md#f5) · [Q19](../open-questions/README.md#q19)

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. T2 yoki joriy T shu orderga mas’ul, ammo ulash ombori unga berilmagan.

**When** tayyorlov_masteri#2 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — DELETE guard T uchun omborni qayta talab qilmaydi. POST da ombor tekshiriladi. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-022

[CR-UNLINK-022](../operations/08-material-topshirish.md#cr-unlink-022) · P0 · NOT_COVERED · material_taminotchi#1 → tayyorlov_masteri#1 · [F5](../inconsistencies/README.md#f5) · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. T2 yoki joriy T shu orderga mas’ul, ammo ulash ombori unga berilmagan.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — DELETE guard T uchun omborni qayta talab qilmaydi. POST da ombor tekshiriladi. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-023

[CR-UNLINK-023](../operations/08-material-topshirish.md#cr-unlink-023) · P0 · NOT_COVERED · werka#1 → material_taminotchi#1 · [Q19](../open-questions/README.md#q19)

**Given** werka#1 barcode ni orderga bog‘lagan. Bevosita ishlab chiqarish orderi. Ombor chegarasidagi amaldagi huquq va bo‘sh stock.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Yechishdan so‘ng ishchining eski QR to‘plami yaroqsiz bo‘lishi mumkin. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-024

[CR-UNLINK-024](../operations/08-material-topshirish.md#cr-unlink-024) · P0 · NOT_COVERED · werka#1 → tayyorlov_masteri#1 · [Q19](../open-questions/README.md#q19)

**Given** werka#1 barcode ni orderga bog‘lagan. Bevosita ishlab chiqarish orderi. Ombor chegarasidagi amaldagi huquq va bo‘sh stock.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Yechishdan so‘ng ishchining eski QR to‘plami yaroqsiz bo‘lishi mumkin. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-025

[CR-UNLINK-025](../operations/08-material-topshirish.md#cr-unlink-025) · P0 · NOT_COVERED · material_taminotchi#1 → werka#1 · [Q19](../open-questions/README.md#q19)

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Bevosita ishlab chiqarish orderi. Ombor chegarasidagi amaldagi huquq va bo‘sh stock.

**When** werka#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Biznes qarori ochiq (Q19). Tekshiriladigan kod natijasi — Yechishdan so‘ng ishchining eski QR to‘plami yaroqsiz bo‘lishi mumkin. available yoki on_paddon bo‘lsa assignment o‘chadi. HTTP keyin alohida audit hodisalarini yozishga urinadi. In_use qaytarish bu yo‘lga kirmaydi. A qayta requirements oladi. Bo‘sh lot boshqa orderga berilishi mumkin.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-UNLINK-026

[CR-UNLINK-026](../operations/08-material-topshirish.md#cr-unlink-026) · P0 · NOT_COVERED · material_taminotchi#1 → aparatchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-UNLINK-027

[CR-UNLINK-027](../operations/08-material-topshirish.md#cr-unlink-027) · P0 · NOT_COVERED · material_taminotchi#1 → rezka_master#1 → material_taminotchi#1

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-UNLINK-028

[CR-UNLINK-028](../operations/08-material-topshirish.md#cr-unlink-028) · P0 · NOT_COVERED · tayyorlov_masteri#1 → aparatchi#1 → tayyorlov_masteri#1

**Given** tayyorlov_masteri#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** tayyorlov_masteri#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-UNLINK-029

[CR-UNLINK-029](../operations/08-material-topshirish.md#cr-unlink-029) · P0 · NOT_COVERED · admin#1 → aparatchi#1 → brigader#1

**Given** admin#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** brigader#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-UNLINK-030

[CR-UNLINK-030](../operations/08-material-topshirish.md#cr-unlink-030) · P0 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1

**Given** aparatchi#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-UNLINK-031

[CR-UNLINK-031](../operations/08-material-topshirish.md#cr-unlink-031) · P0 · PARTIALLY_COVERED · rezka_master#1 → material_taminotchi#1

**Given** rezka_master#1 barcode ni orderga bog‘lagan. A yoki R materialni ishlab chiqarishga qabul qilgan. Stock in_use.

**When** material_taminotchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Avvalgi assignment va sarf saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-UNLINK-032

[CR-UNLINK-032](../operations/08-material-topshirish.md#cr-unlink-032) · P0 · NOT_COVERED · material_taminotchi#1 → aparatchi#1

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Operator original bog‘lanishni DELETE orqali olib tashlayapti.

**When** aparatchi#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Standart vakolat mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-UNLINK-033

[CR-UNLINK-033](../operations/08-material-topshirish.md#cr-unlink-033) · P0 · NOT_COVERED · material_taminotchi#1 → rezka_master#1

**Given** material_taminotchi#1 barcode ni orderga bog‘lagan. Operator original bog‘lanishni DELETE orqali olib tashlayapti.

**When** rezka_master#1 xuddi shu order va barcode ni DELETE qiladi.

**Then** Standart vakolat mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-DELIVERY-003

[CR-DELIVERY-003](../operations/08-material-topshirish.md#cr-delivery-003) · P0 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#1

**Given** qolipchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. A boshqa apparatga biriktirilgan yoki barcode orderga mos emas.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-DELIVERY-004

[CR-DELIVERY-004](../operations/08-material-topshirish.md#cr-delivery-004) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q20](../open-questions/README.md#q20)

**Given** material_taminotchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DELIVERY-005

[CR-DELIVERY-005](../operations/08-material-topshirish.md#cr-delivery-005) · P0 · PARTIALLY_COVERED · werka#1 → aparatchi#1 · [Q20](../open-questions/README.md#q20)

**Given** werka#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DELIVERY-006

[CR-DELIVERY-006](../operations/08-material-topshirish.md#cr-delivery-006) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q20](../open-questions/README.md#q20)

**Given** tayyorlov_masteri#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DELIVERY-007

[CR-DELIVERY-007](../operations/08-material-topshirish.md#cr-delivery-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1 · [Q20](../open-questions/README.md#q20)

**Given** aparatchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DELIVERY-008

[CR-DELIVERY-008](../operations/08-material-topshirish.md#cr-delivery-008) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q20](../open-questions/README.md#q20)

**Given** aparatchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi nomzodlar ro‘yxatida bo‘lishi kerak.

**When** aparatchi#2 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Rol kodi o‘zi yetarli emas. O‘zini yetkazuvchi sifatida tanlash alohida siyosati tekshiriladi. Asset tegishli apparat manziliga ko‘chadi. Auditda brought_by ma’nosidagi delivered_by va received_by, placement_version. Bu bosqich alohida sarf yozmaydi. A Start skani yoki faol intake ni bajaradi.

**Amal ijrochisi** A2 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-DELIVERY-009

[CR-DELIVERY-009](../operations/08-material-topshirish.md#cr-delivery-009) · P0 · NOT_COVERED · material_taminotchi#1 → rezka_master#1 · [Q20](../open-questions/README.md#q20)

**Given** material_taminotchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. R Cut ga kira oladi, lekin start-receipt yopiq.

**When** R1 apparatga hali o‘tkazilmagan barcode uchun start-receipt GET yoki POST yuboradi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Routerda requirements va intake bor, ushbu marshrut yo‘q. Cutga aynan shunday barcode biriktirilishi real konfiguratsiyada tasdiqlanmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-DELIVERY-010

[CR-DELIVERY-010](../operations/08-material-topshirish.md#cr-delivery-010) · P0 · NOT_COVERED · tayyorlov_masteri#1 → rezka_master#1 · [Q20](../open-questions/README.md#q20)

**Given** tayyorlov_masteri#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. R Cut ga kira oladi, lekin start-receipt yopiq.

**When** R1 apparatga hali o‘tkazilmagan barcode uchun start-receipt GET yoki POST yuboradi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Routerda requirements va intake bor, ushbu marshrut yo‘q. Cutga aynan shunday barcode biriktirilishi real konfiguratsiyada tasdiqlanmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-DELIVERY-011

[CR-DELIVERY-011](../operations/08-material-topshirish.md#cr-delivery-011) · P0 · NOT_COVERED · qolipchi#1 → rezka_master#1 · [Q20](../open-questions/README.md#q20)

**Given** qolipchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. R Cut ga kira oladi, lekin start-receipt yopiq.

**When** R1 apparatga hali o‘tkazilmagan barcode uchun start-receipt GET yoki POST yuboradi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Routerda requirements va intake bor, ushbu marshrut yo‘q. Cutga aynan shunday barcode biriktirilishi real konfiguratsiyada tasdiqlanmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-DELIVERY-012

[CR-DELIVERY-012](../operations/08-material-topshirish.md#cr-delivery-012) · P0 · NOT_COVERED · werka#1 → rezka_master#1 · [Q20](../open-questions/README.md#q20)

**Given** werka#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. R Cut ga kira oladi, lekin start-receipt yopiq.

**When** R1 apparatga hali o‘tkazilmagan barcode uchun start-receipt GET yoki POST yuboradi.

**Then** Biznes qarori ochiq (Q20). Tekshiriladigan kod natijasi — Routerda requirements va intake bor, ushbu marshrut yo‘q. Cutga aynan shunday barcode biriktirilishi real konfiguratsiyada tasdiqlanmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-DELIVERY-013

[CR-DELIVERY-013](../operations/08-material-topshirish.md#cr-delivery-013) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → brigader#1 → aparatchi#1

**Given** material_taminotchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. G yoki D receipt preview dan keyin orderni muzlatgan.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Joy almashmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-DELIVERY-014

[CR-DELIVERY-014](../operations/08-material-topshirish.md#cr-delivery-014) · P0 · PARTIALLY_COVERED · qolipchi#1 → admin#1 → aparatchi#1

**Given** qolipchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. G yoki D receipt preview dan keyin orderni muzlatgan.

**When** aparatchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** Joy almashmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-DELIVERY-015

[CR-DELIVERY-015](../operations/08-material-topshirish.md#cr-delivery-015) · P0 · NOT_COVERED · aparatchi#1 → material_taminotchi#1

**Given** aparatchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi operator o‘rniga qabulni tasdiqlamoqchi.

**When** material_taminotchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** queue.manage va apparat vakolati kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-DELIVERY-016

[CR-DELIVERY-016](../operations/08-material-topshirish.md#cr-delivery-016) · P0 · NOT_COVERED · aparatchi#1 → qolipchi#1

**Given** aparatchi#1 yetkazuvchi sifatida ko‘rsatilgan, orderga ulangan barcode hozirgi omborda. Yetkazuvchi operator o‘rniga qabulni tasdiqlamoqchi.

**When** qolipchi#1 deliverer role/ref va idempotency_key bilan qabul qiladi.

**Then** queue.manage va apparat vakolati kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-INTAKE-007

[CR-INTAKE-007](../operations/08-material-topshirish.md#cr-intake-007) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-008

[CR-INTAKE-008](../operations/08-material-topshirish.md#cr-intake-008) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → rezka_master#1 · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-009

[CR-INTAKE-009](../operations/08-material-topshirish.md#cr-intake-009) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-010

[CR-INTAKE-010](../operations/08-material-topshirish.md#cr-intake-010) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → rezka_master#1 · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-011

[CR-INTAKE-011](../operations/08-material-topshirish.md#cr-intake-011) · P0 · PARTIALLY_COVERED · werka#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** werka#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-012

[CR-INTAKE-012](../operations/08-material-topshirish.md#cr-intake-012) · P0 · PARTIALLY_COVERED · brigader#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-013

[CR-INTAKE-013](../operations/08-material-topshirish.md#cr-intake-013) · P0 · PARTIALLY_COVERED · admin#1 → rezka_master#1 · [Q45](../open-questions/README.md#q45)

**Given** admin#1 tayyorlagan order va bog‘langan rulon bor. Tanlangan uskuna va orderda qabul oynasi ochiq bo‘lishi kerak.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bog‘lagan shaxs qabul qiluvchiga teng bo‘lishi shart emas. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-014

[CR-INTAKE-014](../operations/08-material-topshirish.md#cr-intake-014) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** aparatchi#2 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-015

[CR-INTAKE-015](../operations/08-material-topshirish.md#cr-intake-015) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-016

[CR-INTAKE-016](../operations/08-material-topshirish.md#cr-intake-016) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-017

[CR-INTAKE-017](../operations/08-material-topshirish.md#cr-intake-017) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** rezka_master#2 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-018

[CR-INTAKE-018](../operations/08-material-topshirish.md#cr-intake-018) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-019

[CR-INTAKE-019](../operations/08-material-topshirish.md#cr-intake-019) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1 → aparatchi#1 · [Q1](../open-questions/README.md#q1)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-020

[CR-INTAKE-020](../operations/08-material-topshirish.md#cr-intake-020) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-021

[CR-INTAKE-021](../operations/08-material-topshirish.md#cr-intake-021) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2 → rezka_master#1 · [Q1](../open-questions/README.md#q1)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Bitta Cut ga ikkalasi biriktirilgan. Birinchisi ishni ochgan. Hozirgi qabul qiluvchi boshqa faol profildan ishlayapti.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q1). Tekshiriladigan kod natijasi — Ushbu yo‘lda run.worker_ref emas, queue holati va uskunaga biriktirish ishlatiladi. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-INTAKE-022

[CR-INTAKE-022](../operations/08-material-topshirish.md#cr-intake-022) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Nazoratchi freeze_requested yoki frozen qildi.

**When** aparatchi#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-INTAKE-023

[CR-INTAKE-023](../operations/08-material-topshirish.md#cr-intake-023) · P0 · NOT_COVERED · rezka_master#1 → admin#1 → rezka_master#1 · [Q45](../open-questions/README.md#q45)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Nazoratchi freeze_requested yoki frozen qildi.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-INTAKE-025

[CR-INTAKE-025](../operations/08-material-topshirish.md#cr-intake-025) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 tayyorlagan order va bog‘langan rulon bor. Navbat commitidan oldin saqlash xatosi.

**When** aparatchi#1 skan bilan Start qiladi.

**Then** Rezerv ham yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-INTAKE-026

[CR-INTAKE-026](../operations/08-material-topshirish.md#cr-intake-026) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1 · [Q45](../open-questions/README.md#q45)

**Given** rezka_master#1 tayyorlagan order va bog‘langan rulon bor. Cut operatori master. Qo‘shimcha barcode mos va apparatga oldindan yetkazilgan.

**When** rezka_master#1 hozirgi ishga qo‘shimcha intake yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Routerda intake mavjud. Start-receipt alohida yo‘l. Faol order, yaroqli material va qabul rejimi shart. Postgres transaction navbat va assignmentni tekshiradi. Stock in_use, rezerv tegishli orderga, actor bilan event. Xotira store alohida stock bosqichiga ega. A/R nomzodlarni yangilaydi. In_use barcode yana olinmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-001

[CR-REQUEST-001](../operations/08-material-topshirish.md#cr-request-001) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. P1 State ga olib kelgan, A tanlagan barcode lar mos.

**When** aparatchi#1 create yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — So‘rov mover_ref bo‘yicha guruhlanadi. Har mover uchun pending va 1800 soniya muddat. Hali assignment emas. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** A1 · **Avval** requester va mover alohida · **Keyin** requester o‘sha, qaror yoki harakat A1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-REQUEST-002

[CR-REQUEST-002](../operations/08-material-topshirish.md#cr-request-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. A ning so‘rovida ayni P1 mover.

**When** material_taminotchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Tanlov, eligibility va status yana tekshiriladi. Pending va dolzarb bo‘lsa faqat tanlangan assignmentlar, approved, event_sequence hamda umumiy kartalar yangilanadi. Raddagi reject qarori cancelled yozadi. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** P1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat P1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-005

[CR-REQUEST-005](../operations/08-material-topshirish.md#cr-request-005) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. G vakolatli, nomzodlar hali amalda.

**When** brigader#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Brigader actor bilan saqlanadi. Pending va dolzarb bo‘lsa faqat tanlangan assignmentlar, approved, event_sequence hamda umumiy kartalar yangilanadi. Raddagi reject qarori cancelled yozadi. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** G1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat G1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-006

[CR-REQUEST-006](../operations/08-material-topshirish.md#cr-request-006) · P0 · PARTIALLY_COVERED · aparatchi#1 → tayyorlov_masteri#1

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Yuqori huquq yoki aynan mover emas.

**When** tayyorlov_masteri#1 tanlangan barcode larni tasdiqlaydi.

**Then** Yaratish qaror huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-REQUEST-007

[CR-REQUEST-007](../operations/08-material-topshirish.md#cr-request-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Yuqori huquq yoki aynan mover emas.

**When** rezka_master#1 tanlangan barcode larni tasdiqlaydi.

**Then** Yaratish qaror huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-REQUEST-008

[CR-REQUEST-008](../operations/08-material-topshirish.md#cr-request-008) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Yuqori huquq yoki aynan mover emas.

**When** aparatchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Yaratish qaror huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-REQUEST-009

[CR-REQUEST-009](../operations/08-material-topshirish.md#cr-request-009) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Yuqori huquq yoki aynan mover emas.

**When** aparatchi#2 tanlangan barcode larni tasdiqlaydi.

**Then** Yaratish qaror huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-REQUEST-010

[CR-REQUEST-010](../operations/08-material-topshirish.md#cr-request-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Bir apparat, boshqa requester.

**When** aparatchi#2 Cancel yuboradi.

**Then** Bekor qila olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** requester va mover alohida · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-REQUEST-012

[CR-REQUEST-012](../operations/08-material-topshirish.md#cr-request-012) · P0 · NOT_COVERED · aparatchi#1 → material_taminotchi#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. P1 qaror qabul qilgan, A1 eski kartani ochdi.

**When** aparatchi#1 id bilan o‘qiydi, so‘ng Cancel ni takrorlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Terminal holat ko‘rinadi. Cancel allaqachon qabul qilingan qarorni qaytarmasin. Terminal status saqlanadi. Assignment dublikat emas. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** A1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat A1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-014

[CR-REQUEST-014](../operations/08-material-topshirish.md#cr-request-014) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** material_taminotchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** P1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat P1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-015

[CR-REQUEST-015](../operations/08-material-topshirish.md#cr-request-015) · P0 · NOT_COVERED · aparatchi#1 → material_taminotchi#1 → brigader#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** brigader#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** G1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat G1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-016

[CR-REQUEST-016](../operations/08-material-topshirish.md#cr-request-016) · P0 · NOT_COVERED · aparatchi#1 → material_taminotchi#1 → admin#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** admin#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** D1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat D1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-017

[CR-REQUEST-017](../operations/08-material-topshirish.md#cr-request-017) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → admin#2 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** admin#2 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** D2 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat D2.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-018

[CR-REQUEST-018](../operations/08-material-topshirish.md#cr-request-018) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → brigader#2 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Vakolatli ikki qaror ketma-ket kelgan.

**When** brigader#2 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ikkinchi qaror terminal holatni qaytaradi. Birinchi terminal qaror saqlanadi. Ikkinchi allocation yo‘q. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** G2 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat G2.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-019

[CR-REQUEST-019](../operations/08-material-topshirish.md#cr-request-019) · P0 · NOT_COVERED · aparatchi#1 → material_taminotchi#1 → admin#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Rulon boshqa manzilga ko‘chgan yoki boshqa orderga bog‘langan.

**When** admin#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — So‘rov stale bo‘lib saqlanishi mumkin. Bu ruxsat radidan farqli terminal o‘zgarish. Yangi assignment yaratilmaydi, karta yangi statusni oladi. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** D1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat D1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-020

[CR-REQUEST-020](../operations/08-material-topshirish.md#cr-request-020) · P0 · NOT_COVERED · aparatchi#1 → material_taminotchi#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. Rulon boshqa manzilga ko‘chgan yoki boshqa orderga bog‘langan.

**When** material_taminotchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — So‘rov stale bo‘lib saqlanishi mumkin. Bu ruxsat radidan farqli terminal o‘zgarish. Yangi assignment yaratilmaydi, karta yangi statusni oladi. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** P1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat P1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-REQUEST-022

[CR-REQUEST-022](../operations/08-material-topshirish.md#cr-request-022) · P0 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 so‘ragan yoki ko‘chirgan rulonlar uchun so‘rov mavjud. 1800 soniya o‘tgan.

**When** material_taminotchi#1 tanlangan barcode larni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Muddati tekshiriladi. Expired so‘rov tasdiqlanmaydi. Yangisini ochish kerak. A holatni qayta ochadi, mos rollarni skanerlaydi. Ko‘chgan, yopilgan yoki muddati o‘tgan so‘rov o‘rniga yangisi kerak.

**Amal ijrochisi** P1 · **Avval** requester va mover alohida · **Keyin** shart bajarilsa requester o‘sha, qaror yoki harakat P1.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SELFUSE-002

[CR-SELFUSE-002](../operations/08-material-topshirish.md#cr-selfuse-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. Hali pending.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** In_use hali qo‘yilmaydi. Assignment saqlanadi. Start alohida. A nomzodlarni qayta o‘qiydi. Oldingi actor retry si yangi use event bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-003

[CR-SELFUSE-003](../operations/08-material-topshirish.md#cr-selfuse-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. A1 ayni barcode ni ulagan. Order va apparat mos, actor boshqacha.

**When** aparatchi#2 worker-material-use POST qiladi.

**Then** Boshqa actor uchun retry emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-004

[CR-SELFUSE-004](../operations/08-material-topshirish.md#cr-selfuse-004) · P0 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 ishlayotgan order yoki State da mos rulon bor. State dagi rulon boshqa profiling ko‘chirishidan keyin tanlanadi.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ayni placement_version va dolzarb stock talab etiladi. Pending yoki preflight da bog‘lanadi. Intake mumkin bo‘lsa bitta transactionda in_use ham yoziladi. A nomzodlarni qayta o‘qiydi. Oldingi actor retry si yangi use event bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SELFUSE-005

[CR-SELFUSE-005](../operations/08-material-topshirish.md#cr-selfuse-005) · P0 · PARTIALLY_COVERED · tayyorlov_masteri#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** tayyorlov_masteri#1 ishlayotgan order yoki State da mos rulon bor. State dagi rulon boshqa profiling ko‘chirishidan keyin tanlanadi.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Ayni placement_version va dolzarb stock talab etiladi. Pending yoki preflight da bog‘lanadi. Intake mumkin bo‘lsa bitta transactionda in_use ham yoziladi. A nomzodlarni qayta o‘qiydi. Oldingi actor retry si yangi use event bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-SELFUSE-006

[CR-SELFUSE-006](../operations/08-material-topshirish.md#cr-selfuse-006) · P0 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 → aparatchi#1

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. P1 tanlovdan keyin joyni o‘zgartirdi.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Eski placement bekor. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-007

[CR-SELFUSE-007](../operations/08-material-topshirish.md#cr-selfuse-007) · P0 · PARTIALLY_COVERED · aparatchi#1 → admin#1 → aparatchi#1

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. Runtime flag yoki revision almashgan.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Stale ruxsat o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-008

[CR-SELFUSE-008](../operations/08-material-topshirish.md#cr-selfuse-008) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 → aparatchi#1

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. Runtime flag yoki revision almashgan.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Stale ruxsat o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-009

[CR-SELFUSE-009](../operations/08-material-topshirish.md#cr-selfuse-009) · P0 · NOT_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** rezka_master#1 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-010

[CR-SELFUSE-010](../operations/08-material-topshirish.md#cr-selfuse-010) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#1

**Given** rezka_master#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** rezka_master#1 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-011

[CR-SELFUSE-011](../operations/08-material-topshirish.md#cr-selfuse-011) · P0 · NOT_COVERED · rezka_master#1 → rezka_master#2

**Given** rezka_master#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** rezka_master#2 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-012

[CR-SELFUSE-012](../operations/08-material-topshirish.md#cr-selfuse-012) · P0 · NOT_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** brigader#1 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-013

[CR-SELFUSE-013](../operations/08-material-topshirish.md#cr-selfuse-013) · P0 · NOT_COVERED · aparatchi#1 → admin#1

**Given** aparatchi#1 ishlayotgan order yoki State da mos rulon bor. A worker_scope kerak.

**When** admin#1 worker-material-use POST qiladi.

**Then** R Cut operatori bo‘lsa ham shu yo‘l ochilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-SELFUSE-014

[CR-SELFUSE-014](../operations/08-material-topshirish.md#cr-selfuse-014) · P0 · NOT_COVERED · rezka_master#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** rezka_master#1 ishlayotgan order yoki State da mos rulon bor. Master Cut kartasini ko‘rgan. A1 shu uskunaga haqiqatan biriktirilgan.

**When** aparatchi#1 worker-material-use POST qiladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — A1 uchun joriy material rejimi va joylashuv tekshiriladi. R1 ko‘rgani ruxsat bermaydi. Pending yoki preflight da bog‘lanadi. Intake mumkin bo‘lsa bitta transactionda in_use ham yoziladi. A nomzodlarni qayta o‘qiydi. Oldingi actor retry si yangi use event bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAYER-002

[CR-LAYER-002](../operations/08-material-topshirish.md#cr-layer-002) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Ochiq rulon, bir xil apparatga biriktirilgan almashtiruvchi.

**When** aparatchi#2 oxirgi qiymat bilan barcode=null yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Kod izohida almashtiruvchi yakuniy hisobni kirita oladi. Yangi revision va actor_ref yoziladi. Mount yoki switch uchun barcode, yopishda null. Sarflangan metr hisoblagich farqidan. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LAYER-003

[CR-LAYER-003](../operations/08-material-topshirish.md#cr-layer-003) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. A1 aktiv egasi. A2 o‘rnatish yoki switch yuboradi.

**When** aparatchi#2 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** can_mount=false. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LAYER-004

[CR-LAYER-004](../operations/08-material-topshirish.md#cr-layer-004) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#2

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Ayni revision, barcode va qiymat, ammo actor_ref boshqa.

**When** aparatchi#2 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Retry tan olinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LAYER-005

[CR-LAYER-005](../operations/08-material-topshirish.md#cr-layer-005) · P0 · NOT_COVERED · aparatchi#1 → aparatchi#2 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. A2 yakuniy hisobni yozgan. A1 eski observation ni aynan takrorlaydi.

**When** aparatchi#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Avvalgi revision dagi barcode, counter va actor_ref bir xil bo‘lsa faqat o‘qish. Tarix o‘zgarmaydi. Mos kelmasa stale. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-LAYER-006

[CR-LAYER-006](../operations/08-material-topshirish.md#cr-layer-006) · P0 · NOT_COVERED · aparatchi#1 → brigader#1 → aparatchi#2 · [Q21](../open-questions/README.md#q21)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Run frozen, oldindan ochiq rulon. A2 ham biriktirilgan.

**When** aparatchi#2 null barcode bilan yopadi.

**Then** Biznes qarori ochiq (Q21). Tekshiriladigan kod natijasi — can_close da frozen taqiqlanmagan. Yangi revision va actor_ref yoziladi. Mount yoki switch uchun barcode, yopishda null. Sarflangan metr hisoblagich farqidan. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LAYER-007

[CR-LAYER-007](../operations/08-material-topshirish.md#cr-layer-007) · P0 · NOT_COVERED · aparatchi#1 → admin#1 → aparatchi#2 · [Q21](../open-questions/README.md#q21)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Run frozen, oldindan ochiq rulon. A2 ham biriktirilgan.

**When** aparatchi#2 null barcode bilan yopadi.

**Then** Biznes qarori ochiq (Q21). Tekshiriladigan kod natijasi — can_close da frozen taqiqlanmagan. Yangi revision va actor_ref yoziladi. Mount yoki switch uchun barcode, yopishda null. Sarflangan metr hisoblagich farqidan. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LAYER-009

[CR-LAYER-009](../operations/08-material-topshirish.md#cr-layer-009) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. G/R yozuvchi emas yoki A tegishli apparatga biriktirilmagan.

**When** brigader#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Uskuna va rol to‘siqlari. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LAYER-010

[CR-LAYER-010](../operations/08-material-topshirish.md#cr-layer-010) · P0 · PARTIALLY_COVERED · aparatchi#1 → rezka_master#1

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. G/R yozuvchi emas yoki A tegishli apparatga biriktirilmagan.

**When** rezka_master#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Uskuna va rol to‘siqlari. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LAYER-011

[CR-LAYER-011](../operations/08-material-topshirish.md#cr-layer-011) · P0 · PARTIALLY_COVERED · rezka_master#1 → aparatchi#1

**Given** rezka_master#1 hisoblagichli run da qatlamga rulon o‘rnatgan. G/R yozuvchi emas yoki A tegishli apparatga biriktirilmagan.

**When** aparatchi#1 session, layer, expected_revision va counter_mm ni yuboradi.

**Then** Uskuna va rol to‘siqlari. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LAYER-013

[CR-LAYER-013](../operations/08-material-topshirish.md#cr-layer-013) · P0 · PARTIALLY_COVERED · aparatchi#1 → brigader#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. History rejimi.

**When** brigader#1 tarixni o‘qiydi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — G uchun GET ruxsatli. Read-only. Ochiq qatlam qolsa tugatish cheklovini tekshirish. D/G history dan o‘qiydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-LAYER-014

[CR-LAYER-014](../operations/08-material-topshirish.md#cr-layer-014) · P0 · PARTIALLY_COVERED · aparatchi#1 → aparatchi#1

**Given** aparatchi#1 hisoblagichli run da qatlamga rulon o‘rnatgan. Rulon ochiq, session ni tugatish.

**When** aparatchi#1 hisoblagichni yopmasdan run ni yakunlaydi.

**Then** mini_layer_roll_counter_open DB cheklovi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-TASKS-003

[CR-TASKS-003](../operations/08-material-topshirish.md#cr-tasks-003) · P1 · PARTIALLY_COVERED · brigader#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 xarita yoki ta’minot kesimini ochgan. Order joriy navbatda.

**When** material_taminotchi#1 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — P guruhi va Q omborlari alohida. Q faqat tooling bilan Print. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TASKS-004

[CR-TASKS-004](../operations/08-material-topshirish.md#cr-tasks-004) · P1 · PARTIALLY_COVERED · admin#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** admin#1 xarita yoki ta’minot kesimini ochgan. Order joriy navbatda.

**When** material_taminotchi#1 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — P guruhi va Q omborlari alohida. Q faqat tooling bilan Print. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TASKS-005

[CR-TASKS-005](../operations/08-material-topshirish.md#cr-tasks-005) · P1 · PARTIALLY_COVERED · brigader#1 → qolipchi#1 · [Q45](../open-questions/README.md#q45)

**Given** brigader#1 xarita yoki ta’minot kesimini ochgan. Order joriy navbatda.

**When** qolipchi#1 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — P guruhi va Q omborlari alohida. Q faqat tooling bilan Print. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TASKS-006

[CR-TASKS-006](../operations/08-material-topshirish.md#cr-tasks-006) · P1 · PARTIALLY_COVERED · admin#1 → qolipchi#1 · [Q45](../open-questions/README.md#q45)

**Given** admin#1 xarita yoki ta’minot kesimini ochgan. Order joriy navbatda.

**When** qolipchi#1 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — P guruhi va Q omborlari alohida. Q faqat tooling bilan Print. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TASKS-007

[CR-TASKS-007](../operations/08-material-topshirish.md#cr-tasks-007) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#1

**Given** material_taminotchi#1 xarita yoki ta’minot kesimini ochgan. Amaldagi scope, tegishli kind.

**When** material_taminotchi#1 vazifalar oynasini oladi.

**Then** O‘z profilining oynasi. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-TASKS-008

[CR-TASKS-008](../operations/08-material-topshirish.md#cr-tasks-008) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#1

**Given** qolipchi#1 xarita yoki ta’minot kesimini ochgan. Amaldagi scope, tegishli kind.

**When** qolipchi#1 vazifalar oynasini oladi.

**Then** O‘z profilining oynasi. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-TASKS-009

[CR-TASKS-009](../operations/08-material-topshirish.md#cr-tasks-009) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 xarita yoki ta’minot kesimini ochgan. Profil almashgan, scope boshqacha.

**When** material_taminotchi#2 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Eski actor cache i qaytmasin. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TASKS-010

[CR-TASKS-010](../operations/08-material-topshirish.md#cr-tasks-010) · P1 · PARTIALLY_COVERED · qolipchi#1 → qolipchi#2 · [Q45](../open-questions/README.md#q45)

**Given** qolipchi#1 xarita yoki ta’minot kesimini ochgan. Profil almashgan, scope boshqacha.

**When** qolipchi#2 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Eski actor cache i qaytmasin. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** Q2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-TASKS-011

[CR-TASKS-011](../operations/08-material-topshirish.md#cr-tasks-011) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → material_taminotchi#2 · [Q45](../open-questions/README.md#q45)

**Given** material_taminotchi#1 xarita yoki ta’minot kesimini ochgan. P2 da guruh yo‘q.

**When** material_taminotchi#2 vazifalar oynasini oladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Bo‘sh material kesimi. So‘rov profil doirasidagi vazifalar, tayyorlik va navbat tartibini qaytaradi. O‘zgarish cache kalitini yangilaydi. P materialni, Q bosma uchun vositani tekshiradi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-ALERT-003

[CR-ALERT-003](../operations/08-material-topshirish.md#cr-alert-003) · P1 · PARTIALLY_COVERED · rezka_master#1 → material_taminotchi#1 · [Q45](../open-questions/README.md#q45)

**Given** rezka_master#1 apparatdagi order bo‘yicha yordam so‘raydi. Faol Cut order.

**When** rezka_master#1 signal yuboradi, material_taminotchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — R uchun ham operator va order node tekshiriladi. Material P ga, qolip Q ga. Ichki xabar va sozlangan bo‘lsa Telegram navbati hisoblanadi. Order yoki zaxira o‘zgarmaydi. Adresat vazifani o‘z vakolati bilan ochadi. Signal material yoki qolipni avtomatik bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ALERT-004

[CR-ALERT-004](../operations/08-material-topshirish.md#cr-alert-004) · P1 · NOT_COVERED · rezka_master#1 → qolipchi#1 · [Q18](../open-questions/README.md#q18)

**Given** rezka_master#1 apparatdagi order bo‘yicha yordam so‘raydi. Cut da qolip signali.

**When** rezka_master#1 signal yuboradi, qolipchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Biznes qarori ochiq (Q18). Tekshiriladigan kod natijasi — Handler kind ni qabul qiladi, UI tegishli kartani ko‘rsatishiga bog‘liq. Material P ga, qolip Q ga. Ichki xabar va sozlangan bo‘lsa Telegram navbati hisoblanadi. Order yoki zaxira o‘zgarmaydi. Adresat vazifani o‘z vakolati bilan ochadi. Signal material yoki qolipni avtomatik bermaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi. Shart bajarilmagan nusxada oxirgi qadamni rad eting. Yozuvlar, miqdor va oldin saqlangan egalik o‘zgarmasin.

### CR-ALERT-005

[CR-ALERT-005](../operations/08-material-topshirish.md#cr-alert-005) · P1 · PARTIALLY_COVERED · aparatchi#1 → material_taminotchi#1 → aparatchi#1 · [Q45](../open-questions/README.md#q45)

**Given** aparatchi#1 apparatdagi order bo‘yicha yordam so‘raydi. Xabarlar qisman yetkazilgan. Retry ayni so‘rov id bilan.

**When** aparatchi#1 shu request_id bilan qayta yuboradi.

**Then** Biznes qarori ochiq (Q45). Tekshiriladigan kod natijasi — Birinchi urinishda yozilgan xabarlar qolishi mumkin, qayta urinish nusxa yaratmaydi. Material P ga, qolip Q ga. Ichki xabar va sozlangan bo‘lsa Telegram navbati hisoblanadi. Order yoki zaxira o‘zgarmaydi. Adresat vazifani o‘z vakolati bilan ochadi. Signal material yoki qolipni avtomatik bermaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-ALERT-007

[CR-ALERT-007](../operations/08-material-topshirish.md#cr-alert-007) · P1 · PARTIALLY_COVERED · material_taminotchi#1 → aparatchi#1

**Given** material_taminotchi#1 apparatdagi order bo‘yicha yordam so‘raydi. Teskari signal original operator endpointi orqali.

**When** material_taminotchi#1 signal yuboradi, aparatchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Qabul qiluvchining operator vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-ALERT-008

[CR-ALERT-008](../operations/08-material-topshirish.md#cr-alert-008) · P1 · PARTIALLY_COVERED · qolipchi#1 → aparatchi#1

**Given** qolipchi#1 apparatdagi order bo‘yicha yordam so‘raydi. Teskari signal original operator endpointi orqali.

**When** qolipchi#1 signal yuboradi, aparatchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Qabul qiluvchining operator vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-ALERT-009

[CR-ALERT-009](../operations/08-material-topshirish.md#cr-alert-009) · P1 · PARTIALLY_COVERED · admin#1 → aparatchi#1

**Given** admin#1 apparatdagi order bo‘yicha yordam so‘raydi. Teskari signal original operator endpointi orqali.

**When** admin#1 signal yuboradi, aparatchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Qabul qiluvchining operator vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.

### CR-ALERT-010

[CR-ALERT-010](../operations/08-material-topshirish.md#cr-alert-010) · P1 · PARTIALLY_COVERED · brigader#1 → aparatchi#1

**Given** brigader#1 apparatdagi order bo‘yicha yordam so‘raydi. Teskari signal original operator endpointi orqali.

**When** brigader#1 signal yuboradi, aparatchi#1 uchun yetkazish natijasi tekshiriladi.

**Then** Qabul qiluvchining operator vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**Qayta o‘qish** · assignment, ombor, barcode, placement, so‘rov, sarf va qaror tarixi.
